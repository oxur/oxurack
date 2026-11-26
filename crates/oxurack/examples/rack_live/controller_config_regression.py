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

ROOT = pathlib.Path(__file__).resolve().parents[4]
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from pty_regression import ANSI, BINARY, PATCH, PtyRun, assert_midi_only, base_env, require

CONFIG_FIXTURE = ROOT / "crates/oxurack/examples/rack-live-controller.ron"


def write_artifact(directory: pathlib.Path | None, name: str, contents: bytes) -> None:
    if directory is None:
        return
    with (directory / name).open("xb") as output:
        output.write(contents)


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
            command(session, "scope live", b"Scope live")
            command(session, 'scope-select [("lfo_main","bipolar_out")]', b"Scope selectors updated")
            command(session, "watch on", b"observation watch on")
            command(session, "play", b"playing from sample")
            partial_start = len(session.terminal)
            session.send(b"sta")
            session.wait_for(b"sample=300", start=partial_start, timeout=10)
            session.wait_for(b"ParameterChanged", start=partial_start, timeout=10)
            session.wait_for(b"revision=", start=partial_start, timeout=10)
            deadline = time.monotonic() + 3
            while time.monotonic() < deadline and ANSI.sub(b"", session.terminal[partial_start:]).count(b"revision=") < 2:
                session.pump(0.025)
            require(ANSI.sub(b"", session.terminal[partial_start:]).count(b"revision=") >= 2, "held line survived fewer than two live Scope revisions")
            # Complete the pre-existing partial word after the async CC outcome.
            command(session, "tus", b"patch=", start=partial_start)
            command(session, "controller status", b"accepted=1 applied=1")
            command(session, "get tm_main inversion_probability", b"inversion_probability=1")
            session.send(b"quit\r")
            code, terminal, trace = session.finish()
            require(code == 0, f"debug-CC session failed: {code} {bytes(terminal[-1200:])!r}")
            assert_midi_only(bytes(trace), nonempty=False)
            require(b"input=debug fixture" in ANSI.sub(b"", terminal), "software-only debug source was not identified")
            require(b"overflow=false" in ANSI.sub(b"", terminal), "debug ingress reported queue overflow")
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
