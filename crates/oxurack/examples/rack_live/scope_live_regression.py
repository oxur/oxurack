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

from pty_regression import ANSI, PATCH, PtyRun, assert_midi_only, base_env, require

HOOK = "OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE"
POST_REAP_HOOK = "OXURACK_RACK_LIVE_TEST_POST_REAP_MS"
CC_HOOK = "OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE"
HOOK_NAMES = (HOOK, POST_REAP_HOOK, CC_HOOK)
SELECTORS = 'scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]'
PANEL = re.compile(
    rb"scope mode=(live|frozen) revision=(\d+) image_id=(\d+)\r?\n"
    rb"sample=(\d+) captured_epoch=(\d+)\r?\n"
    rb"epoch=(\d+) cut=(\d+) why=(initial|select|reset|play|load|restart|unload|remove) stale=(true|false)\r?\n"
    rb"(?P<body>Scope .*?)\r?\n"
    rb"(?P<limits>limits: mixed FIFO may start mid-sample/note; resets may be undetected)\r?\n"
    rb"(?P<overwritten>overwritten counts records; clear/reselect drops prior history)(?=\r?\n|$)",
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
    return match, data[match.start():match.end()]


def validate_panel_geometry(panel: bytes) -> None:
    require(panel.endswith(b"overwritten counts records; clear/reselect drops prior history"),
            "Scope artifact omitted the final overwrite/history limit")
    lines = panel.splitlines()
    require(len(lines) <= 83, f"Scope pane has {len(lines)} lines, over 83")
    require(len(panel) <= 12_800, f"Scope pane has {len(panel)} bytes, over 12800")
    require(all(line.isascii() and len(line) <= 80 for line in lines),
            "Scope pane contains a non-ASCII or over-80-column line")


def verify_extractor_contract() -> None:
    header = (
        b"scope mode=live revision=9 image_id=7\n"
        b"sample=1200 captured_epoch=1\n"
        b"epoch=2 cut=18446744073709551615 why=restart stale=true\n"
    )
    body = b"Scope fixture\ncompleted_samples=1200\naxis=1..1200 window<=1024\n"
    limits = b"limits: mixed FIFO may start mid-sample/note; resets may be undetected"
    overwritten = b"overwritten counts records; clear/reselect drops prior history"
    fixture = header + body + limits + b"\n" + overwritten

    # The old parser stopped before the first footer and latest_panel appended
    # only that first marker; this literal populated-pane fixture reproduced it.
    first = min(fixture.index(limits), fixture.index(overwritten))
    old_frame = fixture[: first + len(limits)]
    require(not old_frame.endswith(overwritten), "old first-footer extractor unexpectedly kept the final trailer")

    match = PANEL.search(fixture)
    require(match is not None, "complete populated fixture did not match the new extractor")
    extracted = fixture[match.start():match.end()]
    validate_panel_geometry(extracted)
    require(extracted.endswith(overwritten), "new extractor omitted the final populated-pane trailer")
    for empty in (
        b"Scope patch\nempty capture; no sample axis\n",
        b"Scope patch\nempty view since known UI boundary; no sample axis\n",
        b"Scope unavailable; no sample axis\n",
    ):
        candidate = header + empty + limits + b"\n" + overwritten
        parsed = PANEL.search(candidate)
        require(parsed is not None, f"complete empty/unavailable pane was not extracted: {empty!r}")
        validate_panel_geometry(candidate[parsed.start():parsed.end()])


def wait_for_panel(
    run: PtyRun,
    minimum_sample: int,
    *,
    mode: bytes,
    minimum_image_id: int = 0,
    minimum_revision: int = 0,
    require_axis: bool = True,
    body_marker: bytes | None = None,
    timeout: float = 20.0,
) -> tuple[re.Match[bytes], bytes]:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        run.pump(0.025)
        found = latest_panel(run, mode)
        if found is not None:
            match, frame = found
            revision = int(match.group(2))
            image_id = int(match.group(3))
            captured = int(match.group(4))
            visible_axis = b"axis=" in frame if require_axis else b"no sample axis" in frame
            if (
                revision >= minimum_revision
                and image_id >= minimum_image_id
                and captured >= minimum_sample
                and visible_axis
                and (body_marker is None or body_marker in frame)
            ):
                return match, frame
    tail = visible(bytes(run.terminal[-4000:]))
    raise AssertionError(
        f"no {mode.decode()} Scope panel image>={minimum_image_id} sample>={minimum_sample}: {tail!r}"
    )


def scope_status(run: PtyRun, commands: list[str]) -> dict[str, int | str | bool | None]:
    output = command(run, "scope status", b"captured_sample=", commands)
    match = re.search(
        rb"scope mode=(off|live|frozen) running=(true|false) revision=(\d+) "
        rb"current_epoch=(\d+) captured_epoch=(none|\d+) image=(none|\d+) "
        rb"captured_sample=(none|\d+) current_sample=(\d+) cut=(\d+) "
        rb"why=(initial|select|reset|play|load|restart|unload|remove)",
        output,
    )
    require(match is not None, f"scope status omitted private state: {output[-1000:]!r}")
    number = lambda value: None if value == b"none" else int(value)
    return {
        "mode": match.group(1).decode("ascii"),
        "running": match.group(2) == b"true",
        "revision": int(match.group(3)),
        "current_epoch": int(match.group(4)),
        "captured_epoch": number(match.group(5)),
        "image": number(match.group(6)),
        "captured_sample": number(match.group(7)),
        "current_sample": int(match.group(8)),
        "cut": int(match.group(9)),
        "boundary_reason": match.group(10).decode("ascii"),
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
    validate_panel_geometry(panel)
    path.write_bytes(panel if panel.endswith(b"\n") else panel + b"\n")
    return {
        "mode": match.group(1).decode("ascii"),
        "revision": int(match.group(2)),
        "image": int(match.group(3)),
        "captured_sample": int(match.group(4)),
        "captured_epoch": int(match.group(5)),
        "current_epoch": int(match.group(6)),
        "current_cut": int(match.group(7)),
        "boundary_reason": match.group(8).decode("ascii"),
        "stale": match.group(9).decode("ascii"),
    }


def assert_manual_recipe_equivalence(commands: list[str]) -> list[str]:
    start = commands.index(SELECTORS)
    actual = []
    for line in commands[start:]:
        if line in ("status", "scope status"):
            continue  # These are dynamic readiness/purity barriers in the README.
        if line.startswith("scope-save "):
            actual.append("scope-save <CSV>")
        elif line.startswith("load "):
            actual.append("load <FIXTURE>")
        else:
            actual.append(line)
    expected = [
        SELECTORS,
        "set lfo_main frequency_hz 1",
        "scope",
        "scope text",
        "watch on",
        "scope live",
        "play",
        "scope freeze",
        "scope-save <CSV>",
        "scope-save <CSV>",
        "scope freeze",
        "scope resume",
        "scope off",
        "scope live",
        "pause",
        "scope freeze",
        "scope-save <CSV>",
        "scope-save <CSV>",
        "scope-save <CSV>",
        "scope text",
        "reset",
        "scope resume",
        "scope-save <CSV>",
        'scope-select [("missing_module","bad")]',
        SELECTORS,
        "load <FIXTURE>",
        "scope-save <CSV>",
        "quit",
    ]
    require(actual == expected, f"hook-free PTY command order diverged from README recipe: {actual!r}")
    return actual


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
        "later": root / "later-live-frame.txt",
        "reset_empty": root / "reset-empty-view.txt",
        "reselect_empty": root / "reselect-empty-capture.txt",
        "load_empty": root / "load-empty-capture.txt",
        "off_window": root / "off-pane-window.raw",
        "status_csv_before": root / "status-purity-before.csv",
        "status_csv_after": root / "status-purity-after.csv",
    }
    for path in paths.values():
        require(not path.exists(), f"refusing to overwrite existing artifact {path}")

    for hook_name in HOOK_NAMES:
        os.environ.pop(hook_name, None)
    child_env = base_env()
    child_hooks_absent = {name: name not in child_env for name in HOOK_NAMES}
    require(all(child_hooks_absent.values()), f"public child env retained a test hook: {child_hooks_absent}")
    commands: list[str] = []
    run = PtyRun()
    set_pty_size(run)
    try:
        run.wait_prompt()
        initial_status = scope_status(run, commands)
        require(
            initial_status["mode"] == "off"
            and initial_status["running"] is False
            and initial_status["image"] is None
            and initial_status["captured_epoch"] is None
            and initial_status["captured_sample"] is None,
            f"Off/no-image status was ambiguous: {initial_status}",
        )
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
        playing_frozen_status = scope_status(run, commands)
        require(playing_frozen_status["running"] is True, f"playing frozen status lost Rack running state: {playing_frozen_status}")
        require(playing_frozen_status["current_sample"] > playing_frozen_status["captured_sample"],
                f"playing frozen status did not distinguish current/captured samples: {playing_frozen_status}")
        require(playing_frozen_status["captured_epoch"] == playing_frozen_status["current_epoch"],
                f"unbounded frozen status unexpectedly stale: {playing_frozen_status}")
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
        later_match, later_panel = wait_for_panel(
            run,
            int(resumed_fields["captured_sample"]) + 1,
            mode=b"live",
            minimum_image_id=int(resumed_fields["image"]) + 1,
            minimum_revision=int(resumed_fields["revision"]) + 1,
        )
        later_fields = store_panel(paths["later"], later_panel)
        require(later_fields["revision"] > resumed_fields["revision"], "later resumed frame did not advance revision")
        require(later_fields["image"] > resumed_fields["image"], "later resumed frame did not advance image identity")
        require(later_fields["captured_sample"] > resumed_fields["captured_sample"], "later resumed frame did not advance captured sample")

        command(run, "scope off", b"Scope off", commands)
        off_result_end = len(run.terminal)  # fresh protected Off result has reached the child
        off_status = scope_status(run, commands)
        require(off_status["mode"] == "off" and off_status["image"] is None, f"Off retained display state: {off_status}")
        off_sample = wait_for_sample(run, int(off_status["current_sample"]) + 100, commands)
        off_window_raw = bytes(run.terminal[off_result_end:])
        paths["off_window"].write_bytes(off_window_raw)
        off_window = visible(off_window_raw)
        require(
            re.search(rb"scope mode=(?:live|frozen) revision=\d+ image_id=", off_window) is None,
            f"child pane resurrected after protected Off while sample advanced to {off_sample}: {off_window[-2400:]!r}",
        )
        off_after = scope_status(run, commands)
        require(off_after["mode"] == "off" and off_after["image"] is None, "Off status changed before next explicit Live")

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
        paused_rows_before = save_csv(run, paths["status_csv_before"], commands)
        midi_before_status = bytes(run.trace)
        pure_status_a = scope_status(run, commands)
        pure_status_b = scope_status(run, commands)
        midi_after_status = bytes(run.trace)
        paused_rows_after = save_csv(run, paths["status_csv_after"], commands)
        require(pure_status_a == pure_status_b, f"repeated paused Scope status changed: {pure_status_a} != {pure_status_b}")
        require(midi_before_status == midi_after_status, "read-only paused Scope status changed the MIDI stream")
        require(paused_rows_before == paused_rows_after, "read-only paused Scope status changed current capture rows")
        paused_rows = save_csv(run, paths["paused_csv"], commands)
        command(run, "scope text", b'module="lfo_main" port="bipolar_out"', commands)
        paused_axis = re.search(rb"axis=(\d+)\.\.(\d+)", paused_panel)
        paused_retained = re.search(rb"capacity=(\d+) retained=(\d+)", paused_panel)
        require(paused_axis is not None and paused_retained is not None, "paused frame lacks capture identity")
        require(len(paused_rows) == int(paused_retained.group(2)), "paused frozen frame and CSV retained counts differ")
        csv_samples = [int(row["sample"]) for row in paused_rows]
        require(csv_samples and max(csv_samples) == int(paused_axis.group(2)), "paused frozen axis and current CSV differ")

        before_boundary = scope_status(run, commands)
        command(run, "reset", b"rack-live: reset at sample", commands)
        stale_status = scope_status(run, commands)
        require(stale_status["current_epoch"] == before_boundary["current_epoch"] + 1, "reset did not advance context epoch")
        require(stale_status["running"] is False, f"paused reset status did not report stopped Rack: {stale_status}")
        require(stale_status["captured_epoch"] == paused_status["captured_epoch"], "reset changed frozen image captured epoch")
        require(stale_status["captured_epoch"] < stale_status["current_epoch"], "status did not expose frozen/current epoch distinction")
        require(stale_status["boundary_reason"] == "reset", f"reset boundary reason was lost: {stale_status}")
        stale_match, stale_panel = wait_for_panel(
            run, paused_sample, mode=b"frozen", minimum_image_id=int(paused_status["image"]),
        )
        stale_fields = store_panel(root / "reset-stale-frozen.txt", stale_panel)
        require(stale_fields["stale"] == "true", "frozen frame did not report context staleness")
        command(run, "scope resume", b"Scope live", commands)
        resume_after_reset = scope_status(run, commands)
        _, reset_empty_panel = wait_for_panel(
            run,
            0,
            mode=b"live",
            minimum_image_id=int(resume_after_reset["image"] or 0),
            minimum_revision=int(resume_after_reset["revision"]),
            require_axis=False,
            body_marker=b"empty view since known UI boundary; no sample axis",
        )
        reset_empty_fields = store_panel(paths["reset_empty"], reset_empty_panel)
        require(b"empty view since known UI boundary; no sample axis" in reset_empty_panel,
                f"reset with retained records was mislabeled: {reset_empty_panel!r}")
        require(reset_empty_fields["boundary_reason"] == "reset", f"reset pane omitted boundary reason: {reset_empty_fields}")
        require(reset_empty_fields["revision"] == resume_after_reset["revision"], "reset pane revision disagreed with fresh status")
        require(reset_empty_fields["image"] == resume_after_reset["image"], "reset pane image disagreed with fresh status")
        require(reset_empty_fields["current_epoch"] == stale_status["current_epoch"], "reset pane epoch disagreed with status")
        require(reset_empty_fields["current_cut"] == stale_status["cut"], "reset pane current cutoff disagreed with status")
        reset_rows = save_csv(run, root / "reset-retained-current.csv", commands)
        require(bool(reset_rows), "reset boundary discarded raw retained capture/CSV")
        live_after_reset = scope_status(run, commands)
        require(live_after_reset["mode"] == "live", "Resume after reset failed")

        epoch_before_bad_selector = int(live_after_reset["current_epoch"])
        command(run, 'scope-select [("missing_module","bad")]', b"Scope selection failed", commands)
        unchanged = scope_status(run, commands)
        require(
            all(unchanged[key] == live_after_reset[key] for key in (
                "mode", "revision", "current_epoch", "captured_epoch", "image",
                "captured_sample", "cut", "boundary_reason",
            )),
            f"failed selector changed Scope boundary/image state: {live_after_reset} -> {unchanged}",
        )
        command(run, SELECTORS, b"Scope selectors updated", commands)
        selector_status = scope_status(run, commands)
        _, reselect_panel = wait_for_panel(
            run,
            0,
            mode=b"live",
            minimum_image_id=int(selector_status["image"] or 0),
            minimum_revision=int(selector_status["revision"]),
            require_axis=False,
            body_marker=b"empty capture; no sample axis",
        )
        reselected_empty_fields = store_panel(paths["reselect_empty"], reselect_panel)
        require(b"empty capture; no sample axis" in reselect_panel, "successful same selector did not clear old capture")
        reselected = scope_status(run, commands)
        require(reselected["current_epoch"] == epoch_before_bad_selector + 1, "same selector did not create a new context")
        require(reselected_empty_fields["revision"] == selector_status["revision"], "reselect pane revision disagreed with fresh status")
        require(reselected_empty_fields["image"] == selector_status["image"], "reselect pane image disagreed with fresh status")
        require(reselected["cut"] == 0 and reselected["boundary_reason"] == "select",
                f"same selector pane did not show zero cutoff/select reason: {reselected_empty_fields}")

        epoch_before_load = int(reselected["current_epoch"])
        command(run, f"load {PATCH}", b"loaded", commands)
        load_status = scope_status(run, commands)
        _, load_panel = wait_for_panel(
            run,
            0,
            mode=b"live",
            minimum_image_id=int(load_status["image"] or 0),
            minimum_revision=int(load_status["revision"]),
            require_axis=False,
            body_marker=b"empty capture; no sample axis",
        )
        load_fields = store_panel(paths["load_empty"], load_panel)
        require(b"empty capture; no sample axis" in load_panel, "empty new lifetime was not labeled as empty capture")
        loaded = scope_status(run, commands)
        require(loaded["current_epoch"] == epoch_before_load + 1, "successful load did not advance context")
        require(load_fields["revision"] == load_status["revision"], "load pane revision disagreed with fresh status")
        require(load_fields["image"] == load_status["image"], "load pane image disagreed with fresh status")
        require(load_fields["boundary_reason"] == "load", f"load pane omitted load boundary reason: {load_fields}")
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
        manual_recipe = assert_manual_recipe_equivalence(commands)
        env_record = {
            "public_hook_absent_before_spawn": all(child_hooks_absent.values()),
            "child_hook_environment_absent": child_hooks_absent,
            "hook_names": list(HOOK_NAMES),
            "pty_rows_columns": [100, 100],
            "TERM": "xterm-256color",
            "status_sample_barrier": 1200,
            "status_sample_observed": sample_1200,
            "freeze_current_sample": frozen_status["captured_sample"],
            "frozen_capture_csv_rows_before": len(before_rows),
            "frozen_capture_csv_rows_after": len(after_rows),
            "paused_sample": paused_sample,
            "paused_csv_rows": len(paused_rows),
            "reset_epoch": stale_status["current_epoch"],
            "reselected_epoch": reselected["current_epoch"],
            "off_result_terminal_offset": off_result_end,
            "off_window_current_sample": off_sample,
            "off_window_live_or_frozen_headers": 0,
            "status_pure": True,
            "manual_readme_commands_match": True,
            "manual_readme_normalized_commands": manual_recipe,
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
            "later_live_frame": later_fields,
            "paused_frame": paused_fields,
            "reset_empty_frame": reset_empty_fields,
            "reselect_empty_frame": reselected_empty_fields,
            "load_empty_frame": load_fields,
            "resume_live_frame": resumed_fields,
            "reset_stale_frame": stale_fields,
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
    verify_extractor_contract()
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
