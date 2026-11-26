#!/usr/bin/env python3
"""Real-TTY regression for frozen Scope plotting and held-input redraw."""

from __future__ import annotations

import argparse
import pathlib
import re
import sys

sys.dont_write_bytecode = True

from pty_regression import ANSI, PtyRun, assert_midi_only, require


def command(run: PtyRun, line: str, expected: bytes) -> None:
    start = len(run.terminal)
    run.send(line.encode("utf-8") + b"\r")
    run.wait_for(expected, start=start)
    run.wait_prompt()


def wait_for_sample(run: PtyRun, minimum: int) -> int:
    for _ in range(512):
        start = len(run.terminal)
        command(run, "status", b"running=true")
        status = ANSI.sub(b"", bytes(run.terminal[start:]))
        match = re.search(rb"sample=(\d+) running=true", status)
        require(match is not None, f"status omitted its visible running sample: {status[-1200:]!r}")
        sample = int(match.group(1))
        if sample >= minimum:
            return sample
    raise AssertionError(f"status polling never reached sample {minimum}")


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


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--artifact-dir", type=pathlib.Path, required=True)
    args = parser.parse_args()
    binary = pathlib.Path(__file__).resolve().parents[4] / "target/debug/examples/rack-live"
    require(binary.is_file(), "build the default rack-live example immediately before this script")
    run(args.artifact_dir)
