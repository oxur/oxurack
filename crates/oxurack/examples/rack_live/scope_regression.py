#!/usr/bin/env python3
"""Real-TTY regression for frozen Scope plotting and held-input redraw."""

from __future__ import annotations

import argparse
import csv
import json
import os
import pathlib
import re
import sys
import time

sys.dont_write_bytecode = True

from pty_regression import ANSI, PtyRun, assert_midi_only, require


def command(run: PtyRun, line: str, expected: bytes) -> None:
    start = len(run.terminal)
    run.send(line.encode("utf-8") + b"\r")
    run.wait_for(expected, start=start)
    run.wait_prompt()


def wait_for_sample(run: PtyRun, minimum: int) -> int:
    deadline = time.monotonic() + 30.0
    for _ in range(512):
        if time.monotonic() >= deadline:
            break
        start = len(run.terminal)
        command(run, "status", b"running=true")
        status = ANSI.sub(b"", bytes(run.terminal[start:]))
        match = re.search(rb"sample=(\d+) running=true", status)
        require(match is not None, f"status omitted its visible running sample: {status[-1200:]!r}")
        sample = int(match.group(1))
        if sample >= minimum:
            return sample
    raise AssertionError(f"status polling never reached sample {minimum} before its 30-second watchdog")


def run(artifact_dir: pathlib.Path) -> None:
    artifact_dir.mkdir(parents=True, exist_ok=True)
    raw_path = artifact_dir / "scope-pty.raw"
    frame_path = artifact_dir / "scope-frame.txt"
    trace_path = artifact_dir / "scope-midi.stdout"
    csv_path = artifact_dir / "scope-capture.csv"
    for path in (raw_path, frame_path, trace_path, csv_path):
        require(not path.exists(), f"refusing to overwrite existing artifact {path}")

    session = PtyRun(OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE="300")
    try:
        session.wait_prompt()
        command(
            session,
            'scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]',
            b"Scope selectors updated",
        )
        command(session, "set lfo_main frequency_hz 1", b"lfo_main.frequency_hz=1")
        command(session, "watch on", b"observation watch on")
        command(session, "play", b"playing from sample")

        partial_start = len(session.terminal)
        session.send(b"sta")
        session.wait_for(b"sample=300", start=partial_start)
        session.wait_for(b"change=Core(ParameterChanged", start=partial_start)
        journal_end = session.terminal.find(b"change=Core(ParameterChanged", partial_start)
        journal_end = session.terminal.find(b"\r\n", journal_end)
        require(journal_end >= 0, "watch mutation record had no line ending")
        session.wait_for(b"> sta", start=journal_end + 2)
        command(session, "tus", b"running=true")
        midi_sample = wait_for_sample(session, 420)

        playing_frame_start = len(session.terminal)
        session.send(b"scope\r")
        session.wait_for(b"axis=", start=playing_frame_start)
        session.wait_prompt()
        require(b"lfo_main.bipolar_out" in ANSI.sub(b"", bytes(session.terminal[playing_frame_start:])), "playing Scope omitted the selected LFO")

        command(session, "pause", b"paused at sample")
        paused_frame_start = len(session.terminal)
        command(session, "scope", b"axis=")
        frame_terminal = ANSI.sub(b"", bytes(session.terminal[paused_frame_start:]))
        frame_start = frame_terminal.find(b"Scope ")
        frame_end = frame_terminal.find(b"[ready]> ", frame_start)
        require(frame_start >= 0 and frame_end > frame_start, f"could not isolate rendered frozen frame: {frame_terminal[-1200:]!r}")
        rendered = frame_terminal[frame_start:frame_end]
        frame_lines = []
        for raw_line in rendered.split(b"\n"):
            parts = raw_line.split(b"\r")
            if len(parts) >= 2:
                frame_lines.append(parts[-2].rstrip())
        frame = b"\n".join(frame_lines)
        require(frame.isascii(), "graphical Scope frame was not ASCII")
        require(all(len(line) <= 80 for line in frame.splitlines()), "Scope frame line exceeded 80 bytes")
        for label in (b"lfo_main.bipolar_out", b"clock_main.pulse", b"tm_main.note", b"tm_main.note_valid"):
            require(label in frame, f"Scope frame omitted selected lane {label!r}")
        command(session, f"scope-save {csv_path}", b"saved Scope CSV")
        require(csv_path.is_file(), "scope-save did not create the captured CSV")
        csv = csv_path.read_bytes()
        require(csv.startswith(b"sample,record,module,port,value_kind,value,status,data1,data2\n"), "scope-save changed the CSV schema")
        command(session, "scope text", b"module=\"lfo_main\" port=\"bipolar_out\"")
        reset_start = len(session.terminal)
        command(session, "reset", b"rack-live: reset at sample")
        reset_output = ANSI.sub(b"", bytes(session.terminal[reset_start:]))
        reset_marker = b"rack-live: reset at sample "
        reset_at = int(reset_output.split(reset_marker, 1)[1].split(b"\r\n", 1)[0])
        command(
            session,
            'scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]',
            b"Scope selectors updated",
        )
        reselected_start = len(session.terminal)
        command(session, "scope", b"empty capture; no sample axis")
        reselected_frame = ANSI.sub(b"", bytes(session.terminal[reselected_start:]))
        require(
            f"completed_samples={reset_at}".encode("ascii") in reselected_frame,
            "reset/reselect changed sample time while dropping the prior capture",
        )
        session.send(b"quit\r")
        code, terminal, trace = session.finish()
        require(code == 0, f"Scope PTY exited {code}: {terminal[-1600:]!r}")
        require(b"rack-live: command completed" in terminal, "quit result did not reach the TTY sink")
        midi_rows = assert_midi_only(trace, nonempty=True)
        require(midi_rows > 0, "playing Scope session emitted no MIDI trace rows")
        raw_path.write_bytes(terminal)
        frame_path.write_bytes(frame + b"\n")
        trace_path.write_bytes(trace)
        print(f"Scope PTY: four shared-axis lanes; playing frame; watch redrew held `sta`; visible status polling reached sample={midi_sample}; frozen paused frame + same-capture CSV + scope text; reset/reselect kept sample time and showed empty capture; strict MIDI stdout rows={midi_rows}; exit=0")
        print(f"artifacts: {raw_path}, {frame_path}, {trace_path}, {csv_path}")
    except BaseException as error:
        failure = artifact_dir / "scope-failure.txt"
        failure.write_text(f"{type(error).__name__}: {error}\n")
        (artifact_dir / "scope-failure-terminal.raw").write_bytes(bytes(session.terminal))
        (artifact_dir / "scope-failure-midi.stdout").write_bytes(bytes(session.trace))
        raise
    finally:
        session.close()
    run_public_recipe(artifact_dir / "public-recipe")


def run_public_recipe(artifact_dir: pathlib.Path) -> None:
    artifact_dir.mkdir(parents=True, exist_ok=True)
    raw_path = artifact_dir / "public-pty.raw"
    frame_path = artifact_dir / "public-frame.txt"
    trace_path = artifact_dir / "public-midi.stdout"
    csv_path = artifact_dir / "public-capture.csv"
    commands_path = artifact_dir / "public-recipe-commands.txt"
    receipt_path = artifact_dir / "public-recipe-receipt.json"
    for path in (raw_path, frame_path, trace_path, csv_path, commands_path, receipt_path):
        require(not path.exists(), f"refusing to overwrite existing artifact {path}")

    os.environ.pop("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE", None)
    hook_absent_before_spawn = "OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE" not in os.environ
    require(hook_absent_before_spawn, "public recipe inherited the sample hook")
    session = PtyRun()
    try:
        session.wait_prompt()
        selectors = 'scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]'
        command(session, selectors, b"Scope selectors updated")
        command(session, "set lfo_main frequency_hz 1", b"lfo_main.frequency_hz=1")
        command(session, "watch on", b"observation watch on")
        command(session, "play", b"playing from sample")
        status_sample = wait_for_sample(session, 420)

        playing_start = len(session.terminal)
        command(session, "scope", b"axis=")
        playing_frame = ANSI.sub(b"", bytes(session.terminal[playing_start:]))
        require(b"lfo_main.bipolar_out" in playing_frame, "public playing Scope omitted the LFO")

        command(session, "pause", b"paused at sample")
        paused_start = len(session.terminal)
        command(session, "scope", b"axis=")
        frame_terminal = ANSI.sub(b"", bytes(session.terminal[paused_start:]))
        frame_start = frame_terminal.find(b"Scope ")
        frame_end = frame_terminal.find(b"[ready]> ", frame_start)
        require(frame_start >= 0 and frame_end > frame_start, f"could not isolate public paused frame: {frame_terminal[-1200:]!r}")
        rendered = frame_terminal[frame_start:frame_end]
        frame_lines = []
        for raw_line in rendered.split(b"\n"):
            parts = raw_line.split(b"\r")
            if len(parts) >= 2:
                frame_lines.append(parts[-2].rstrip())
        frame = b"\n".join(frame_lines)
        require(frame.isascii(), "public Scope frame was not ASCII")
        require(all(len(line) <= 80 for line in frame.splitlines()), "public Scope frame line exceeded 80 bytes")
        require(len(frame) <= 12_000, "public Scope frame exceeded 12,000 bytes")
        for label in (b"lfo_main.bipolar_out", b"clock_main.pulse", b"tm_main.note", b"tm_main.note_valid"):
            require(label in frame, f"public Scope frame omitted selected lane {label!r}")

        command(session, f"scope-save {csv_path}", b"saved Scope CSV")
        require(csv_path.is_file(), "public scope-save did not create the captured CSV")
        csv_bytes = csv_path.read_bytes()
        require(csv_bytes.startswith(b"sample,record,module,port,value_kind,value,status,data1,data2\n"), "public CSV schema changed")
        csv_rows = list(csv.DictReader(csv_bytes.decode("utf-8").splitlines()))
        retained = re.search(rb"capacity=(\d+) retained=(\d+)", frame)
        axis_match = re.search(rb"axis=(\d+)\.\.(\d+)", frame)
        completed = re.search(rb"completed_samples=(\d+)", frame)
        require(retained is not None and axis_match is not None and completed is not None, "public paused frame omitted capture identity fields")
        require(len(csv_rows) == int(retained.group(2)), "paused frame and CSV retained-record counts differ")
        csv_samples = [int(row["sample"]) for row in csv_rows]
        require(csv_samples and max(csv_samples) == int(axis_match.group(2)), "paused frame axis end and same-capture CSV differ")
        command(session, "scope text", b'module="lfo_main" port="bipolar_out"')

        reset_start = len(session.terminal)
        command(session, "reset", b"rack-live: reset at sample")
        reset_output = ANSI.sub(b"", bytes(session.terminal[reset_start:]))
        reset_marker = b"rack-live: reset at sample "
        reset_at = int(reset_output.split(reset_marker, 1)[1].split(b"\r\n", 1)[0])
        command(session, selectors, b"Scope selectors updated")
        reselected_start = len(session.terminal)
        command(session, "scope", b"empty capture; no sample axis")
        reselected_frame = ANSI.sub(b"", bytes(session.terminal[reselected_start:]))
        require(
            f"completed_samples={reset_at}".encode("ascii") in reselected_frame,
            "public reset/reselect changed the sample cursor",
        )
        session.send(b"quit\r")
        code, terminal, trace = session.finish()
        require(code == 0, f"public recipe PTY exited {code}: {terminal[-1600:]!r}")
        require(b"rack-live: command completed" in terminal, "public quit result did not reach the TTY sink")
        midi_rows = assert_midi_only(trace, nonempty=True)
        require(trace.splitlines()[0] == b"376|90 43 41", f"public hook-free first fixture event changed: {trace.splitlines()[:1]!r}")

        command_lines = [
            selectors,
            "set lfo_main frequency_hz 1",
            "watch on",
            "play",
            "status (repeat until sample >= 420; actual visible sample {})".format(status_sample),
            "scope",
            "pause",
            "scope",
            f"scope-save {csv_path}",
            "scope text",
            "reset",
            selectors,
            "scope",
            "quit",
        ]
        commands_path.write_text("\n".join(command_lines) + "\n")
        receipt_path.write_text(
            json.dumps(
                {
                    "runbook": "README.md Frozen graphical Scope prompt sequence",
                    "source_hook_removed_before_spawn": hook_absent_before_spawn,
                    "helper": "PtyRun from pty_regression.py; its base_env also removes the hook",
                    "status_barrier_minimum": 420,
                    "status_barrier_observed": status_sample,
                    "paused_completed_samples": int(completed.group(1)),
                    "paused_axis": [int(axis_match.group(1)), int(axis_match.group(2))],
                    "frame_retained_records": int(retained.group(2)),
                    "csv_records": len(csv_rows),
                    "csv_axis_end": max(csv_samples),
                    "reset_sample": reset_at,
                    "first_midi_row": trace.splitlines()[0].decode("ascii"),
                    "midi_rows": midi_rows,
                    "process_exit": code,
                },
                indent=2,
            )
            + "\n"
        )
        raw_path.write_bytes(terminal)
        frame_path.write_bytes(frame + b"\n")
        trace_path.write_bytes(trace)
        print(f"Public Scope recipe: hook removed; visible status reached sample={status_sample}; paused frame/CSV records={len(csv_rows)} agree at axis end={max(csv_samples)}; MIDI rows={midi_rows}; exit=0")
        print(f"public artifacts: {raw_path}, {frame_path}, {trace_path}, {csv_path}, {commands_path}, {receipt_path}")
    except BaseException as error:
        (artifact_dir / "public-failure.txt").write_text(f"{type(error).__name__}: {error}\n")
        (artifact_dir / "public-failure-terminal.raw").write_bytes(bytes(session.terminal))
        (artifact_dir / "public-failure-midi.stdout").write_bytes(bytes(session.trace))
        raise
    finally:
        session.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--artifact-dir", type=pathlib.Path, required=True)
    args = parser.parse_args()
    binary = pathlib.Path(__file__).resolve().parents[4] / "target/debug/examples/rack-live"
    require(binary.is_file(), "build the default rack-live example immediately before this script")
    run(args.artifact_dir)
