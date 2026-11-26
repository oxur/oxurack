#!/usr/bin/env python3
"""Live graphical Scope TTY regression; public and hooked receipts stay separate."""

from __future__ import annotations

import argparse
import csv
import fcntl
import json
import os
import pathlib
import re
import struct
import sys
import termios
import time

sys.dont_write_bytecode = True

from pty_regression import ANSI, PATCH, PtyRun, assert_midi_only, require

HOOK = "OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE"
SELECTORS = 'scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]'
PANEL = re.compile(
    rb"scope mode=(live|frozen) revision=(\d+) image_id=(\d+)\r?\n"
    rb"sample=(\d+) captured_epoch=(\d+)\r?\n"
    rb"current_epoch=(\d+) first_record=(\d+) stale=(true|false)\r?\n"
    rb"(Scope .*?)(?=overwritten counts records; clear/reselect drops prior history|limits: mixed FIFO may start mid-sample/note; resets may be undetected)",
    re.S,
)


def visible(data: bytes) -> bytes:
    return ANSI.sub(b"", data).replace(b"\x1b7", b"").replace(b"\x1b8", b"")


def command(run: PtyRun, line: str, expected: bytes, commands: list[str]) -> bytes:
    commands.append(line)
    start = len(run.terminal)
    run.send(line.encode("utf-8") + b"\r")
    run.wait_for(expected, start=start)
    run.wait_prompt()
    return visible(bytes(run.terminal[start:]))


def wait_for_sample(run: PtyRun, minimum: int, commands: list[str]) -> int:
    deadline = time.monotonic() + 35.0
    while time.monotonic() < deadline:
        output = command(run, "status", b"patch=", commands)
        match = re.search(rb"sample=(\d+) running=true", output)
        require(match is not None, f"status omitted running sample: {output[-1000:]!r}")
        sample = int(match.group(1))
        if sample >= minimum:
            return sample
    raise AssertionError(f"status polling did not reach sample {minimum} before watchdog")


def latest_panel(run: PtyRun, mode: bytes | None = None) -> tuple[re.Match[bytes], bytes] | None:
    data = visible(bytes(run.terminal))
    matches = list(PANEL.finditer(data))
    if mode is not None:
        matches = [match for match in matches if match.group(1) == mode]
    if not matches:
        return None
    match = matches[-1]
    end = match.end()
    for marker in (
        b"overwritten counts records; clear/reselect drops prior history",
        b"limits: mixed FIFO may start mid-sample/note; resets may be undetected",
    ):
        if data.startswith(marker, end):
            end += len(marker)
            break
    return match, data[match.start():end]


def wait_for_panel(
    run: PtyRun,
    minimum_sample: int,
    *,
    mode: bytes,
    minimum_image_id: int = 0,
    timeout: float = 20.0,
) -> tuple[re.Match[bytes], bytes]:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        run.pump(0.025)
        found = latest_panel(run, mode)
        if found is not None:
            match, frame = found
            image_id = int(match.group(3))
            captured = int(match.group(4))
            if image_id >= minimum_image_id and captured >= minimum_sample and b"axis=" in frame:
                return match, frame
    tail = visible(bytes(run.terminal[-4000:]))
    raise AssertionError(
        f"no {mode.decode()} Scope panel image>={minimum_image_id} sample>={minimum_sample}: {tail!r}"
    )


def scope_status(run: PtyRun, commands: list[str]) -> dict[str, int | str]:
    output = command(run, "scope status", b"captured_sample=", commands)
    match = re.search(
        rb"scope mode=(off|live|frozen) revision=(\d+) epoch=(\d+) image=(\d+) "
        rb"captured_sample=(\d+) current_sample=(\d+)",
        output,
    )
    require(match is not None, f"scope status omitted private state: {output[-1000:]!r}")
    return {
        "mode": match.group(1).decode("ascii"),
        "revision": int(match.group(2)),
        "epoch": int(match.group(3)),
        "image": int(match.group(4)),
        "captured_sample": int(match.group(5)),
        "current_sample": int(match.group(6)),
    }


def save_csv(run: PtyRun, path: pathlib.Path, commands: list[str]) -> list[dict[str, str]]:
    command(run, f"scope-save {path}", b"saved Scope CSV", commands)
    require(path.is_file(), f"scope-save did not create {path}")
    raw = path.read_bytes()
    require(
        raw.startswith(b"sample,record,module,port,value_kind,value,status,data1,data2\n"),
        f"scope-save changed CSV schema: {raw[:160]!r}",
    )
    return list(csv.DictReader(raw.decode("utf-8").splitlines()))


def store_panel(path: pathlib.Path, panel: bytes) -> dict[str, int | str]:
    require(not path.exists(), f"refusing to overwrite {path}")
    match = PANEL.search(panel)
    require(match is not None, f"no complete readable Scope panel in {panel[-800:]!r}")
    path.write_bytes(panel.rstrip(b"\r\n") + b"\n")
    return {
        "mode": match.group(1).decode("ascii"),
        "revision": int(match.group(2)),
        "image": int(match.group(3)),
        "captured_sample": int(match.group(4)),
        "captured_epoch": int(match.group(5)),
        "current_epoch": int(match.group(6)),
        "first_record": int(match.group(7)),
        "stale": match.group(8).decode("ascii"),
    }


def set_pty_size(run: PtyRun) -> None:
    fcntl.ioctl(run.master, termios.TIOCSWINSZ, struct.pack("HHHH", 100, 100, 0, 0))


def run_public(root: pathlib.Path) -> dict[str, object]:
    root.mkdir(parents=True, exist_ok=True)
    paths = {
        "raw": root / "pty.raw",
        "live": root / "live-frame.txt",
        "frozen": root / "frozen-frame.txt",
        "resumed": root / "resumed-frame.txt",
        "paused": root / "paused-frame.txt",
        "midi": root / "midi.stdout",
        "before_csv": root / "frozen-before.csv",
        "after_csv": root / "frozen-after.csv",
        "paused_csv": root / "paused-current.csv",
        "empty_csv": root / "loaded-without-play.csv",
        "commands": root / "commands.txt",
        "env": root / "env.json",
        "receipt": root / "receipt.json",
    }
    for path in paths.values():
        require(not path.exists(), f"refusing to overwrite existing artifact {path}")

    os.environ.pop(HOOK, None)
    hook_absent = HOOK not in os.environ
    require(hook_absent, "public hook-free PTY inherited the sample hook")
    commands: list[str] = []
    run = PtyRun()
    set_pty_size(run)
    try:
        run.wait_prompt()
        command(run, "scope status", b"scope mode=off", commands)
        command(run, "scope freeze", b"requires Scope live or frozen", commands)
        command(run, "scope scroll", b"usage: scope", commands)
        command(run, SELECTORS, b"Scope selectors updated", commands)
        command(run, "set lfo_main frequency_hz 1", b"lfo_main.frequency_hz=1", commands)
        command(run, "scope", b"Scope ", commands)  # legacy one-shot graph stays available
        command(run, "scope text", b'module="lfo_main" port="bipolar_out"', commands)
        command(run, "watch on", b"observation watch on", commands)
        command(run, "scope live", b"Scope live", commands)
        command(run, "play", b"playing from sample", commands)
        sample_1200 = wait_for_sample(run, 1200, commands)
        live_match, live_panel = wait_for_panel(run, 1200, mode=b"live")
        live_fields = store_panel(paths["live"], live_panel)
        body_sample = re.search(rb"completed_samples=(\d+)", live_panel)
        require(body_sample is not None and int(body_sample.group(1)) >= 1200, "live panel body did not reach the visible sample barrier")
        axis = re.search(rb"axis=(\d+)\.\.(\d+)", live_panel)
        require(axis is not None and int(axis.group(1)) > 0, f"live axis did not roll past zero: {live_panel[:1000]!r}")
        for lane in (b"lfo_main.bipolar_out", b"clock_main.pulse", b"tm_main.note", b"tm_main.note_valid"):
            require(lane in live_panel, f"live Scope omitted lane {lane!r}")

        command(run, "scope freeze", b"Scope frozen", commands)
        frozen_status = scope_status(run, commands)
        require(frozen_status["mode"] == "frozen", f"Freeze did not set frozen state: {frozen_status}")
        frozen_match, frozen_panel = wait_for_panel(
            run, int(frozen_status["captured_sample"]), mode=b"frozen",
            minimum_image_id=int(frozen_status["image"]),
        )
        frozen_fields = store_panel(paths["frozen"], frozen_panel)
        require(frozen_fields["image"] == frozen_status["image"], "status and frozen pane image IDs differ")
        require(frozen_fields["captured_sample"] == frozen_status["captured_sample"], "Freeze was not command-time")

        before_rows = save_csv(run, paths["before_csv"], commands)
        later_sample = wait_for_sample(run, int(frozen_status["captured_sample"]) + 200, commands)
        after_rows = save_csv(run, paths["after_csv"], commands)
        require(len(after_rows) > len(before_rows), "raw capture/CSV did not grow while Scope was frozen")
        command(run, "scope freeze", b"Scope frozen (unchanged)", commands)
        stable_status = scope_status(run, commands)
        require(stable_status["image"] == frozen_status["image"], "repeated Freeze replaced image identity")
        require(stable_status["captured_sample"] == frozen_status["captured_sample"], "repeated Freeze changed capture sample")
        stable_match, stable_panel = wait_for_panel(
            run, int(frozen_status["captured_sample"]), mode=b"frozen",
            minimum_image_id=int(frozen_status["image"]),
        )
        require(stable_panel == frozen_panel, "frozen panel body/metadata changed while capture grew")
        require(stable_match.group(2) == frozen_match.group(2), "repeated Freeze changed Scope revision")

        command(run, "scope resume", b"Scope live", commands)
        resumed_match, resumed_panel = wait_for_panel(
            run, later_sample, mode=b"live", minimum_image_id=int(frozen_status["image"]) + 1,
        )
        resumed_fields = store_panel(paths["resumed"], resumed_panel)
        require(resumed_fields["captured_sample"] >= later_sample, "Resume did not render the current capture")

        command(run, "scope off", b"Scope off", commands)
        off_status = scope_status(run, commands)
        require(off_status["mode"] == "off" and off_status["image"] == 0, f"Off retained display state: {off_status}")
        run.pump(0.25)
        off_after = scope_status(run, commands)
        require(off_after["mode"] == "off", "a stale live update resurrected Scope after Off")

        command(run, "scope live", b"Scope live", commands)
        pause_output = command(run, "pause", b"paused at sample", commands)
        paused_sample_match = re.search(rb"paused at sample (\d+)", pause_output)
        require(paused_sample_match is not None, "pause omitted its sample boundary")
        paused_sample = int(paused_sample_match.group(1))
        command(run, "scope freeze", b"Scope frozen", commands)
        paused_status = scope_status(run, commands)
        require(paused_status["mode"] == "frozen", "paused Freeze did not retain an image")
        require(paused_status["current_sample"] == paused_sample, "Scope Freeze changed the paused sample")
        _, paused_panel = wait_for_panel(
            run, paused_sample, mode=b"frozen", minimum_image_id=int(paused_status["image"]),
        )
        paused_fields = store_panel(paths["paused"], paused_panel)
        paused_rows = save_csv(run, paths["paused_csv"], commands)
        paused_axis = re.search(rb"axis=(\d+)\.\.(\d+)", paused_panel)
        paused_retained = re.search(rb"capacity=(\d+) retained=(\d+)", paused_panel)
        require(paused_axis is not None and paused_retained is not None, "paused frame lacks capture identity")
        require(len(paused_rows) == int(paused_retained.group(2)), "paused frozen frame and CSV retained counts differ")
        csv_samples = [int(row["sample"]) for row in paused_rows]
        require(csv_samples and max(csv_samples) == int(paused_axis.group(2)), "paused frozen axis and current CSV differ")

        before_boundary = scope_status(run, commands)
        command(run, "reset", b"rack-live: reset at sample", commands)
        stale_status = scope_status(run, commands)
        require(stale_status["epoch"] == before_boundary["epoch"] + 1, "reset did not advance context epoch")
        stale_match, stale_panel = wait_for_panel(
            run, paused_sample, mode=b"frozen", minimum_image_id=int(paused_status["image"]),
        )
        stale_fields = store_panel(root / "reset-stale-frozen.txt", stale_panel)
        require(stale_fields["stale"] == "true", "frozen frame did not report context staleness")
        command(run, "scope resume", b"Scope live", commands)
        resumed_at = len(run.terminal)
        run.wait_for(b"empty capture; no sample axis", timeout=8, start=resumed_at)
        live_after_reset = scope_status(run, commands)
        require(live_after_reset["mode"] == "live", "Resume after reset failed")

        epoch_before_bad_selector = live_after_reset["epoch"]
        command(run, 'scope-select [("missing_module","bad")]', b"Scope selection failed", commands)
        unchanged = scope_status(run, commands)
        require(unchanged["epoch"] == epoch_before_bad_selector, "failed selector changed context epoch")
        selector_start = len(run.terminal)
        command(run, SELECTORS, b"Scope selectors updated", commands)
        run.wait_for(b"empty capture; no sample axis", timeout=8, start=selector_start)
        reselected = scope_status(run, commands)
        require(reselected["epoch"] == epoch_before_bad_selector + 1, "same selector did not create a new context")
        run.wait_for(b"empty capture; no sample axis", timeout=8, start=len(run.terminal) - 4000)

        epoch_before_load = reselected["epoch"]
        load_start = len(run.terminal)
        command(run, f"load {PATCH}", b"loaded", commands)
        run.wait_for(b"empty capture; no sample axis", timeout=8, start=load_start)
        loaded = scope_status(run, commands)
        require(loaded["epoch"] == epoch_before_load + 1, "successful load did not advance context")
        require(loaded["current_sample"] == 0, f"new patch lifetime did not start at sample zero: {loaded}")
        empty_rows = save_csv(run, paths["empty_csv"], commands)
        require(empty_rows == [], f"final CSV without play was not header-only: {empty_rows[:3]!r}")

        run.send(b"quit\r")
        commands.append("quit")
        code, terminal, trace = run.finish()
        require(code == 0, f"public Scope PTY exited {code}: {terminal[-1800:]!r}")
        require(b"rack-live: command completed" in terminal, "quit result did not reach TTY")
        require(termios.tcgetattr(run.master) == run.baseline, "PTY termios did not return to its full baseline")
        midi_rows = assert_midi_only(trace, nonempty=True)
        require(run.process.poll() == 0, "PTY parent was not reaped successfully")
        paths["raw"].write_bytes(terminal)
        paths["midi"].write_bytes(trace)
        paths["commands"].write_text("\n".join(commands) + "\n")
        env_record = {
            "public_hook_absent_before_spawn": hook_absent,
            "hook_name": HOOK,
            "pty_rows_columns": [100, 100],
            "TERM": "xterm-256color",
            "status_sample_barrier": 1200,
            "status_sample_observed": sample_1200,
            "freeze_current_sample": frozen_status["captured_sample"],
            "frozen_capture_csv_rows_before": len(before_rows),
            "frozen_capture_csv_rows_after": len(after_rows),
            "paused_sample": paused_sample,
            "paused_csv_rows": len(paused_rows),
            "reset_epoch": stale_status["epoch"],
            "reselected_epoch": reselected["epoch"],
            "loaded_without_play_csv_rows": len(empty_rows),
            "midi_rows": midi_rows,
            "process_exit": code,
            "pty_termios_restored": True,
        }
        paths["env"].write_text(json.dumps(env_record, indent=2) + "\n")
        receipt = {
            "script": "scope_live_regression.py hook-free public case",
            "live_frame": live_fields,
            "frozen_frame": frozen_fields,
            "resumed_frame": resumed_fields,
            "paused_frame": paused_fields,
            "reset_stale_frame": stale_fields,
            "resume_live_frame": {"revision": int(resumed_match.group(2)), "image": int(resumed_match.group(3))},
            "later_live_frame": {"revision": int(resumed_match.group(2)), "image": int(resumed_match.group(3))},
            **env_record,
        }
        paths["receipt"].write_text(json.dumps(receipt, indent=2) + "\n")
        print(
            f"public live Scope: hook-free; sample={sample_1200}; rolling axis start={axis.group(1).decode()}; "
            f"frozen image={frozen_status['image']} stayed stable while CSV grew {len(before_rows)}->{len(after_rows)}; "
            f"paused frame/CSV rows={len(paused_rows)} agree; reset/reselect/load boundaries verified; "
            f"strict MIDI rows={midi_rows}; termios restored; exit=0"
        )
        print("public artifacts: " + ", ".join(str(path) for path in paths.values()))
        return receipt
    except BaseException as error:
        (root / "failure.txt").write_text(f"{type(error).__name__}: {error}\n")
        (root / "failure-terminal.raw").write_bytes(bytes(run.terminal))
        (root / "failure-midi.stdout").write_bytes(bytes(run.trace))
        raise
    finally:
        run.close()


def run_hooked(root: pathlib.Path) -> dict[str, object]:
    root.mkdir(parents=True, exist_ok=True)
    raw_path = root / "pty.raw"
    midi_path = root / "midi.stdout"
    frame_path = root / "hooked-frame.txt"
    commands_path = root / "commands.txt"
    env_path = root / "env.json"
    receipt_path = root / "receipt.json"
    for path in (raw_path, midi_path, frame_path, commands_path, env_path, receipt_path):
        require(not path.exists(), f"refusing to overwrite existing artifact {path}")

    commands: list[str] = []
    run = PtyRun(**{HOOK: "300"})
    set_pty_size(run)
    try:
        run.wait_prompt()
        command(run, SELECTORS, b"Scope selectors updated", commands)
        command(run, "set lfo_main frequency_hz 1", b"lfo_main.frequency_hz=1", commands)
        command(run, "watch on", b"observation watch on", commands)
        command(run, "scope live", b"Scope live", commands)
        command(run, "play", b"playing from sample", commands)
        wait_for_sample(run, 150, commands)
        live_before = wait_for_panel(run, 150, mode=b"live")
        baseline_revision = int(live_before[0].group(2))
        baseline_image_id = int(live_before[0].group(3))

        partial_start = len(run.terminal)
        commands.append("[partial input] sta")
        run.send(b"sta")
        run.wait_for(b"sample=300", start=partial_start)
        run.wait_for(b"change=Core(ParameterChanged", start=partial_start)
        watch_end = run.terminal.find(b"change=Core(ParameterChanged", partial_start)
        watch_end = run.terminal.find(b"\r\n", watch_end)
        require(watch_end >= 0, "hooked watch mutation had no line ending")
        redraw_start = watch_end + 2
        run.wait_for(b"> sta", start=redraw_start)
        held_frame = wait_for_panel(run, 420, mode=b"live", minimum_image_id=baseline_image_id + 2)
        require(
            int(held_frame[0].group(2)) >= baseline_revision + 2,
            "held partial input did not survive two newer Scope revisions through the sample barrier",
        )
        deadline = time.monotonic() + 8.0
        observed_revision = baseline_revision
        while time.monotonic() < deadline:
            run.pump(0.025)
            found = latest_panel(run, b"live")
            if found is not None:
                observed_revision = int(found[0].group(2))
                if observed_revision >= baseline_revision + 2:
                    break
        require(observed_revision >= baseline_revision + 2, "partial input did not survive at least two live Scope revisions")
        partial_visible = visible(bytes(run.terminal[redraw_start:]))
        require(b"sta" in partial_visible, "watch refresh lost held partial input")

        commands.append("[partial completion] tus + Enter -> fresh status patch line")
        completion_start = len(run.terminal)
        run.send(b"tus\r")
        run.wait_for(b"patch=", start=completion_start)
        completed_status = visible(bytes(run.terminal[completion_start:]))
        completed_match = re.search(rb"sample=(\d+) running=true", completed_status)
        require(completed_match is not None, f"completed partial status lacked running sample: {completed_status[-1200:]!r}")
        require(int(completed_match.group(1)) >= 420, f"completed partial status preceded sample barrier: {completed_match.group(1)}")
        run.wait_prompt()
        wait_for_sample(run, 420, commands)

        completion_start = len(run.terminal)
        commands.append("[Tab completion] scope fr<Tab><Enter><Enter>")
        run.send(b"scope fr\t")
        run.wait_for(b"FREEZE", start=completion_start)
        run.send(b"\r")  # accept the unique full-buffer completion
        run.send(b"\r")  # submit the now-complete command
        run.wait_for(b"Scope frozen", start=completion_start)
        run.wait_prompt()
        frozen = scope_status(run, commands)
        require(frozen["mode"] == "frozen", f"Tab did not submit scope freeze: {frozen}")
        require(frozen["captured_sample"] >= 420, "hooked freeze preceded visible sample barrier")
        command(run, "scope resume", b"Scope live", commands)
        command(run, "scope off", b"Scope off", commands)
        off = scope_status(run, commands)
        require(off["mode"] == "off", "hooked Off transition failed")
        run.send(b"quit\r")
        commands.append("quit")
        code, terminal, trace = run.finish()
        require(code == 0, f"hooked Scope PTY exited {code}: {terminal[-1800:]!r}")
        require(termios.tcgetattr(run.master) == run.baseline, "hooked PTY termios was not restored")
        midi_rows = assert_midi_only(trace, nonempty=True)
        require(run.process.poll() == 0, "hooked child/process group did not exit cleanly")
        latest = latest_panel(run, b"frozen")
        require(latest is not None, "hooked frozen frame was not retained in terminal evidence")
        fields = store_panel(frame_path, latest[1])
        raw_path.write_bytes(terminal)
        midi_path.write_bytes(trace)
        commands_path.write_text("\n".join(commands) + "\n")
        env_record = {
            "hooked": True,
            "hook_name": HOOK,
            "hook_value": "300",
            "q_value": 0.5,
            "public_hook_free": False,
            "pty_rows_columns": [100, 100],
            "partial_input": "sta held over actual sample-300 ParameterChanged watch page",
            "live_revision_before": baseline_revision,
            "live_revision_after": observed_revision,
            "live_revisions_crossed": observed_revision - baseline_revision,
            "completion": "scope fr<Tab> accepted freeze, then submitted",
            "status_barrier_minimum": 420,
            "frozen_sample": frozen["captured_sample"],
            "midi_rows": midi_rows,
            "process_exit": code,
            "pty_termios_restored": True,
        }
        env_path.write_text(json.dumps(env_record, indent=2) + "\n")
        receipt = {"script": "scope_live_regression.py separate hooked case", "frozen_frame": fields, **env_record}
        receipt_path.write_text(json.dumps(receipt, indent=2) + "\n")
        print(
            f"hooked Scope: held sta across watch and {observed_revision - baseline_revision} live revisions; "
            f"completed tus; Tab accepted freeze; q=.5 hook@300; strict MIDI rows={midi_rows}; termios restored; exit=0"
        )
        print("hooked artifacts: " + ", ".join(map(str, (raw_path, frame_path, midi_path, commands_path, env_path, receipt_path))))
        return receipt
    except BaseException as error:
        (root / "failure.txt").write_text(f"{type(error).__name__}: {error}\n")
        (root / "failure-terminal.raw").write_bytes(bytes(run.terminal))
        (root / "failure-midi.stdout").write_bytes(bytes(run.trace))
        raise
    finally:
        run.close()


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--artifact-dir", type=pathlib.Path, required=True)
    args = parser.parse_args()
    binary = pathlib.Path(__file__).resolve().parents[4] / "target/debug/examples/rack-live"
    require(binary.is_file(), "build default rack-live immediately before this regression")
    public = run_public(args.artifact_dir / "public")
    hooked = run_hooked(args.artifact_dir / "hooked")
    receipt = {"public": public, "hooked": hooked}
    summary = args.artifact_dir / "summary.json"
    require(not summary.exists(), f"refusing to overwrite existing artifact {summary}")
    summary.write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
