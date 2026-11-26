#!/usr/bin/env python3
"""Focused config/controller process checks; debug ingress is software-only."""

from __future__ import annotations

import pathlib
import argparse
import os
import subprocess
import sys
import tempfile
import time
sys.dont_write_bytecode = True

ROOT = pathlib.Path(__file__).resolve().parents[4]
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from pty_regression import ANSI, BINARY, PATCH, PtyRun, assert_midi_only, base_env, require
from scope_live_regression import (
    PANEL,
    SELECTORS,
    validate_panel_geometry,
    visible as scope_visible,
    wait_for_panel,
    wait_for_sample,
)

CONFIG_FIXTURE = ROOT / "crates/oxurack/examples/rack-live-controller.ron"


def write_artifact(directory: pathlib.Path | None, name: str, contents: bytes) -> None:
    if directory is None:
        return
    with (directory / name).open("xb") as output:
        output.write(contents)


def distinct_live_scope_pair(data: bytes) -> list[tuple[int, int, int]]:
    cleaned = scope_visible(data)
    frames: list[tuple[int, int, int]] = []
    for match in PANEL.finditer(cleaned):
        if match.group(1) != b"live":
            continue
        validate_panel_geometry(cleaned[match.start():match.end()])
        identity = (int(match.group(2)), int(match.group(3)), int(match.group(4)))
        if frames and identity[0] > frames[-1][0] and identity[1] > frames[-1][1] and identity[2] >= frames[-1][2]:
            frames.append(identity)
        elif not frames:
            frames.append(identity)
    return frames


def has_two_distinct_live_scope_frames(data: bytes) -> bool:
    return len(distinct_live_scope_pair(data)) >= 2


def command(run: PtyRun, text: str, expected: bytes, *, start: int | None = None) -> None:
    if start is None:
        start = len(run.terminal)
    run.send(text.encode() + b"\r")
    run.wait_for(expected, start=start)
    run.wait_prompt()


def cli(*args: str, data: bytes = b"quit\n", **env: str) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        [str(BINARY), "--patch", str(PATCH), *args], input=data,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=base_env(**env), timeout=10, check=False,
    )


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--artifact-dir", type=pathlib.Path)
    args = parser.parse_args()
    artifact_dir = args.artifact_dir
    if artifact_dir is not None:
        artifact_dir.mkdir(parents=True, exist_ok=True)
    require(BINARY.is_file(), f"build rack-live first: {BINARY} is missing")
    with tempfile.TemporaryDirectory(prefix="rack-live-cc-") as temporary:
        root = pathlib.Path(temporary)
        written = root / "written.ron"
        result = subprocess.run([str(BINARY), "--write-config", str(written)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=base_env(), timeout=10, check=False)
        require(result.returncode == 0 and written.is_file(), f"--write-config failed: {result.returncode} {result.stderr!r}")
        require(b"version: 1" in written.read_bytes() and b"capacity: 1000" in written.read_bytes(), "normalized default config omitted required defaults")

        unknown = root / "unknown.ron"
        unknown.write_text("(version:1, unexpected:true)")
        rejected = cli("--config", str(unknown))
        require(rejected.returncode != 0 and b"unexpected" in rejected.stderr, f"unknown config field was not rejected: {rejected.stderr!r}")

        oversized = root / "oversized.ron"
        oversized.write_bytes(b" " * 65537)
        rejected = cli("--config", str(oversized))
        require(rejected.returncode != 0 and b"65536" in rejected.stderr, "oversized config was not rejected before startup")

        missing_input = cli("--config", str(CONFIG_FIXTURE))
        require(missing_input.returncode != 0 and b"select an input" in missing_input.stderr, "mapped config silently started without explicit input")

        legacy = cli(data=b"status\nquit\n")
        require(legacy.returncode == 0 and b"patch=" in legacy.stderr and b"rack-live" not in legacy.stdout, "no-config legacy pipe path changed")

        history_file = artifact_dir / "history.txt" if artifact_dir is not None else root / "history.txt"
        history_config = root / "history.ron"
        history_config.write_text(
            f'(version:1, mappings:[], history:(capacity:3, file:Some("{history_file}")), '
            "formatter:(acronyms:{}, separators:['_','-']))"
        )
        first = PtyRun("--config", str(history_config))
        try:
            first.wait_prompt()
            command(first, "help", b"find [exact|subtree]")
            command(first, "status", b"patch=")
            command(first, "scope status", b"scope mode=")
            command(first, "controller status", b"controller disabled")
            first.send(b"\x04")
            code, first_terminal, first_trace = first.finish()
            require(code == 0 and history_file.is_file(), f"TTY history process did not sync cleanly: {code}")
            history_bytes = history_file.read_bytes()
            history_entries = history_bytes.decode("utf-8").splitlines()
            require(history_entries == ["status", "scope status", "controller status"], f"history capacity/order mismatch: {history_entries!r}")
            write_artifact(artifact_dir, "history-capacity3.txt", history_bytes)
            write_artifact(artifact_dir, "history-process1-terminal.raw", first_terminal)
            write_artifact(artifact_dir, "history-process1-midi.stdout", first_trace)
        finally:
            if first.process.poll() is None:
                try:
                    first.send(b"\x15quit\r")
                    first.finish(timeout=5)
                except BaseException:
                    first.close()
                    raise
            require(__import__("termios").tcgetattr(first.master) == first.baseline, "first history process did not restore complete termios state")
            __import__("os").close(first.master)

        second = PtyRun("--config", str(history_config))
        try:
            second.wait_prompt()
            second.send(b"\x1b[A")
            second.wait_for(b"controller status")
            second.send(b"\x01\x0bstatus\r")
            second.wait_for(b"patch=")
            second.wait_prompt()
            second.send(b"\x04")
            code, terminal, _ = second.finish()
            require(code == 0 and b"patch=" in ANSI.sub(b"", terminal), "Up-recalled command was not editable/submitted as status")
            write_artifact(artifact_dir, "history-process2-terminal.raw", terminal)
        finally:
            if second.process.poll() is None:
                try:
                    second.send(b"\x15quit\r")
                    second.finish(timeout=5)
                except BaseException:
                    second.close()
                    raise
            require(__import__("termios").tcgetattr(second.master) == second.baseline, "second history process did not restore complete termios state")
            __import__("os").close(second.master)

        config = root / "controller.ron"
        config.write_bytes(CONFIG_FIXTURE.read_bytes())
        session = PtyRun("--config", str(config), OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE="300")
        try:
            session.wait_prompt()
            command(session, SELECTORS, b"Scope selectors updated")
            command(session, "set lfo_main frequency_hz 1", b"lfo_main.frequency_hz=1")
            command(session, "watch on", b"observation watch on")
            command(session, "scope live", b"Scope live")
            command(session, "play", b"playing from sample")
            setup_commands: list[str] = []
            wait_for_sample(session, 150, setup_commands)
            live_before = wait_for_panel(session, 150, mode=b"live")
            baseline_revision = int(live_before[0].group(2))
            baseline_image_id = int(live_before[0].group(3))
            partial_start = len(session.terminal)
            if artifact_dir is not None:
                write_artifact(
                    artifact_dir,
                    "debug-cc-partial-start.txt",
                    f"offset={partial_start} baseline_revision={baseline_revision} baseline_image_id={baseline_image_id} baseline_sample={live_before[0].group(4).decode()}\n".encode(),
                )
            session.send(b"sta")
            session.wait_for(b"sample=300", start=partial_start, timeout=10)
            session.wait_for(b"ParameterChanged", start=partial_start, timeout=10)
            session.wait_for(b"revision=", start=partial_start, timeout=10)
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and not has_two_distinct_live_scope_frames(bytes(session.terminal[partial_start:])):
                session.pump(0.025)
            frames = distinct_live_scope_pair(bytes(session.terminal[partial_start:]))
            require(
                len(frames) >= 2
                and frames[0][0] >= baseline_revision
                and frames[0][1] >= baseline_image_id
                and frames[1][0] >= baseline_revision + 2
                and frames[1][1] >= baseline_image_id + 2,
                f"held line survived fewer than two complete, distinct increasing live Scope images after baseline {(baseline_revision, baseline_image_id)}: {frames!r}",
            )
            first_frame = next(match for match in PANEL.finditer(scope_visible(bytes(session.terminal[partial_start:]))) if (int(match.group(2)), int(match.group(3)), int(match.group(4))) == frames[0])
            one_frame = scope_visible(bytes(session.terminal[partial_start:]))[first_frame.start():first_frame.end()]
            require(not has_two_distinct_live_scope_frames(one_frame + b"\r\n" + one_frame), "duplicate same-frame repaint passed the complete-image identity predicate")
            # Complete the pre-existing partial word after the async CC outcome.
            command(session, "tus", b"patch=", start=partial_start)
            command(session, "controller status", b"accepted=1 applied=1 ignored=1")
            require(b"last_cc=(channel=3,cc=74,value=17)" in scope_visible(bytes(session.terminal)), "controller status omitted the last valid unmapped CC tuple")
            command(session, "get tm_main inversion_probability", b"inversion_probability=1")
            terminal_before_quit = scope_visible(bytes(session.terminal))
            changed_lines = [line for line in terminal_before_quit.splitlines() if b"ParameterChanged" in line]
            require(len(changed_lines) == 1 and b"sample=300" in changed_lines[0], f"expected exactly one mapped ParameterChanged at completed sample 300: {changed_lines!r}")
            session.send(b"quit\r")
            code, terminal, trace = session.finish()
            require(code == 0, f"debug-CC session failed: {code} {bytes(terminal[-1200:])!r}")
            assert_midi_only(bytes(trace), nonempty=False)
            visible_terminal = scope_visible(terminal)
            require(b"input=debug fixture" in visible_terminal, "software-only debug source was not identified")
            require(b"overflow=false" in visible_terminal, "debug ingress reported queue overflow")
            require(b"last_cc=(channel=3,cc=74,value=17)" in visible_terminal, "final raw capture omitted the last valid unmapped CC")
            if artifact_dir is not None:
                write_artifact(artifact_dir, "debug-cc-terminal.raw", terminal)
                write_artifact(artifact_dir, "debug-cc-midi.stdout", trace)
                write_artifact(artifact_dir, "debug-cc-identities.txt", ("\n".join(f"revision={r} image_id={i} sample={s}" for r, i, s in frames) + "\n").encode())
                status_lines = [line for line in visible_terminal.splitlines() if b"rack-live: controller " in line]
                write_artifact(artifact_dir, "debug-cc-counters.txt", b"\n".join(status_lines) + b"\n")
        except BaseException:
            if artifact_dir is not None:
                write_artifact(artifact_dir, "debug-cc-terminal.failed.raw", bytes(session.terminal))
                write_artifact(artifact_dir, "debug-cc-midi.failed.stdout", bytes(session.trace))
            else:
                print(f"RAW FAILED CONTROLLER PTY TERMINAL={bytes(session.terminal)!r}", file=sys.stderr)
                print(f"RAW FAILED CONTROLLER PTY MIDI={bytes(session.trace)!r}", file=sys.stderr)
            raise
        finally:
            if session.process.poll() is None:
                try:
                    session.send(b"\x15quit\r")
                    session.finish(timeout=5)
                except BaseException:
                    session.close()
                    raise
            import os, termios
            require(termios.tcgetattr(session.master) == session.baseline, "controller regression did not restore complete termios state")
            os.close(session.master)
    print("controller/config process regression passed (debug queue proves software wiring only)")


if __name__ == "__main__":
    main()
