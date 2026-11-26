#!/usr/bin/env python3
"""Focused config/controller process checks; debug ingress is software-only."""

from __future__ import annotations

import pathlib
import argparse
import fcntl
import hashlib
import json
import os
import re
import struct
import subprocess
import sys
import tempfile
import termios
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
    set_pty_size,
)

CONFIG_FIXTURE = ROOT / "crates/oxurack/examples/rack-live-controller.ron"
README = ROOT / "README.md"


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
        if (
            frames
            and identity[0] > frames[-1][0]
            and identity[1] > frames[-1][1]
            and identity[2] > frames[-1][2]
        ):
            frames.append(identity)
        elif not frames:
            frames.append(identity)
    return frames


def newer_live_scope_frames(
    frames: list[tuple[int, int, int]], baseline: tuple[int, int, int]
) -> list[tuple[int, int, int]]:
    return [
        frame
        for frame in frames
        if frame[0] > baseline[0] and frame[1] > baseline[1] and frame[2] > baseline[2]
    ]


def has_two_newer_live_scope_frames(data: bytes, baseline: tuple[int, int, int]) -> bool:
    return len(newer_live_scope_frames(distinct_live_scope_pair(data), baseline)) >= 2


def command(run: PtyRun, text: str, expected: bytes, *, start: int | None = None) -> None:
    if start is None:
        start = len(run.terminal)
    run.send(text.encode() + b"\r")
    run.wait_for(expected, start=start)
    run.wait_prompt()


def require_termios_restored(restored: bool | None, context: str) -> None:
    require(restored is True, f"{context}: complete termios state was not restored ({restored!r})")


def test_termios_guard_rejects_false_and_unreadable() -> None:
    for value in (False, None):
        try:
            require_termios_restored(value, "negative terminal-restoration oracle")
        except AssertionError:
            continue
        raise AssertionError(f"terminal-restoration oracle accepted {value!r}")


def readme_controller_recipe() -> tuple[pathlib.Path, pathlib.Path, pathlib.Path]:
    text = README.read_text(encoding="utf-8")
    section = text.split("### Controller configuration and hierarchical tags", 1)[1].split("\n## Lineage", 1)[0]
    copy_match = re.search(r"^cp\s+(\S+)\s+(\S+)\s*$", section, re.MULTILINE)
    require(copy_match is not None, "README controller discovery does not copy the shipped config")
    source = ROOT / copy_match.group(1)
    destination = pathlib.Path(copy_match.group(2))
    require(source == CONFIG_FIXTURE, f"README controller config source changed: {source}")
    blocks = []
    for marker in (
        "# Controller discovery launch (no output selected)",
        "# Controller live witness launch",
    ):
        require(section.count(marker) == 1, f"README controller launch marker must occur once: {marker}")
        launch = section.split(marker, 1)[1].split("```", 1)[0].replace("\\\n", " ")
        match = re.search(
            r"target/debug/examples/rack-live\s+--patch\s+(\S+)\s+--config\s+(\S+)\s+--controller-input-index\s+N",
            launch,
        )
        require(match is not None, f"README {marker} does not contain the expected patch/config/input arguments")
        blocks.append(match.groups())
    require(len(blocks) == 2, f"README must document exactly the discovery and live launch pairs: {blocks!r}")
    patch_paths = [ROOT / patch for patch, _config in blocks]
    config_paths = [config for _patch, config in blocks]
    expected_patch = ROOT / "crates/oxurack/examples/patches/turing-machine-lfo.ron"
    require(patch_paths == [expected_patch, expected_patch], f"README launch patches do not use the LFO fixture: {patch_paths!r}")
    require(config_paths == [str(destination), str(destination)], f"README launch config paths differ from copied config: {config_paths!r}")
    return source, destination, patch_paths[0]


def run_readme_pair_preflight(artifact_dir: pathlib.Path | None) -> None:
    source, _destination, patch = readme_controller_recipe()
    with tempfile.TemporaryDirectory(prefix="rack-live-readme-pair-") as temporary:
        copied_config = pathlib.Path(temporary) / "controller.ron"
        copied_config.write_bytes(source.read_bytes())
        env = base_env()
        result = subprocess.run(
            [
                str(BINARY),
                "--patch",
                str(patch),
                "--config",
                str(copied_config),
                "--controller-input-name",
                "__nonexistent_review_port__",
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env=env,
            timeout=10,
            check=False,
        )
        receipt = {
            "argv": [str(BINARY), "--patch", str(patch), "--config", str(copied_config), "--controller-input-name", "__nonexistent_review_port__"],
            "readme_patch": str(patch.relative_to(ROOT)),
            "readme_config_source": str(source.relative_to(ROOT)),
            "environment_hooks": {
                name: env.get(name)
                for name in (
                    "OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE",
                    "OXURACK_RACK_LIVE_TEST_POST_REAP_MS",
                    "OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE",
                )
            },
            "exit": result.returncode,
            "stdout_bytes": len(result.stdout),
            "stderr_sha256": hashlib.sha256(result.stderr).hexdigest(),
            "native_endpoint_opened": False,
            "method": "explicit nonexistent input-name preflight; no output selector and no endpoint fallback",
        }
        if artifact_dir is not None:
            write_artifact(artifact_dir, "readme-pair-preflight.stdout", result.stdout)
            write_artifact(artifact_dir, "readme-pair-preflight.stderr", result.stderr)
            write_artifact(artifact_dir, "readme-pair-preflight.json", (json.dumps(receipt, indent=2) + "\n").encode())
        require(all(value is None for value in receipt["environment_hooks"].values()), "README preflight inherited a debug hook")
        require(result.returncode != 0, f"nonexistent input unexpectedly succeeded: stdout={result.stdout!r} stderr={result.stderr!r}")
        require(result.stdout == b"", f"preflight wrote strict MIDI stdout: {result.stdout!r}")
        require(b"controller input name \"__nonexistent_review_port__\" must match exactly one port (matched 0)" in result.stderr, f"README patch/config pair did not reach exact safe input selection: {result.stderr!r}")
        require(b"unknown module instance" not in result.stderr, f"README patch/config failed target preflight before port selection: {result.stderr!r}")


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
    test_termios_guard_rejects_false_and_unreadable()
    run_readme_pair_preflight(artifact_dir)
    with tempfile.TemporaryDirectory(prefix="rack-live-cc-") as temporary:
        root = pathlib.Path(temporary)
        written = root / "written.ron"
        result = subprocess.run([str(BINARY), "--write-config", str(written)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=base_env(), timeout=10, check=False)
        require(result.returncode == 0 and written.is_file(), f"--write-config failed: {result.returncode} {result.stderr!r}")
        require(b"version: 1" in written.read_bytes() and b"capacity: 1000" in written.read_bytes(), "normalized default config omitted required defaults")
        loaded_written = cli("--config", str(written), data=b"get tm_main inversion_probability\nquit\n")
        if artifact_dir is not None:
            write_artifact(artifact_dir, "normalized-config-write.stdout", result.stdout)
            write_artifact(artifact_dir, "normalized-config-write.stderr", result.stderr)
            write_artifact(artifact_dir, "normalized-config-load.stdout", loaded_written.stdout)
            write_artifact(artifact_dir, "normalized-config-load.stderr", loaded_written.stderr)
        require(
            loaded_written.returncode == 0 and b"tm_main.inversion_probability=0.25" in loaded_written.stderr,
            f"--write-config output did not load with its normalized default effect: {loaded_written.returncode} {loaded_written.stderr!r}",
        )

        formatter_config = root / "formatter.ron"
        formatter_config.write_text(
            '(version:1, mappings:[], history:(capacity:3,file:None), '
            "formatter:(acronyms:{\"tm\":\"Synth\"},separators:['_','-']))"
        )
        formatted = cli("--config", str(formatter_config), data=b"status\nquit\n")
        if artifact_dir is not None:
            write_artifact(artifact_dir, "formatter-config-status.stderr", formatted.stderr)
        require(
            formatted.returncode == 0 and b'module=tm_main display_name="Synth Main"' in formatted.stderr,
            f"explicit formatter config did not survive Rack load: {formatted.returncode} {formatted.stderr!r}",
        )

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

        pipe_history = root / "pipe-history.txt"
        pipe_config = root / "pipe-history.ron"
        pipe_config.write_text(
            f'(version:1, mappings:[], history:(capacity:3, file:Some("{pipe_history}")), '
            "formatter:(acronyms:{}, separators:['_','-']))"
        )
        pipe_result = cli("--config", str(pipe_config), data=b"status\nquit\n")
        require(
            pipe_result.returncode == 0 and not pipe_history.exists(),
            f"pipe mode opened or wrote the configured TTY history path: {pipe_result.returncode} {pipe_result.stderr!r}",
        )
        if artifact_dir is not None:
            write_artifact(artifact_dir, "history-pipe.stderr", pipe_result.stderr)

        missing_history = root / "history-is-directory"
        missing_history.mkdir()
        (missing_history / "preserve.txt").write_bytes(b"owned obstruction marker\n")
        open_error_config = root / "history-open-error.ron"
        open_error_config.write_text(
            f'(version:1, mappings:[], history:(capacity:3, file:Some("{missing_history}")), '
            "formatter:(acronyms:{}, separators:['_','-']))"
        )
        open_error = PtyRun("--config", str(open_error_config))
        try:
            try:
                open_error.wait_prompt(timeout=5)
            except AssertionError:
                pass
            else:
                # A bad oracle must not leave the child running: cleanly cancel
                # the empty prompt before reporting the unexpected startup.
                open_error.send(b"\x15quit\r")
            code, terminal, trace = open_error.finish(timeout=5)
            require(
                code != 0
                and b"persistent editor history open failed" in terminal.lower()
                and str(missing_history).encode() in terminal
                and b"is a directory" in terminal.lower()
                and (missing_history / "preserve.txt").read_bytes() == b"owned obstruction marker\n",
                f"invalid persistent-history open was not reported: {code} {terminal[-1200:]!r}",
            )
            if artifact_dir is not None:
                write_artifact(artifact_dir, "history-open-error-terminal.raw", terminal)
                write_artifact(artifact_dir, "history-open-error-midi.stdout", trace)
        except BaseException as error:
            if artifact_dir is not None:
                write_artifact(artifact_dir, "history-open-error.failed-terminal.raw", bytes(open_error.terminal))
                write_artifact(artifact_dir, "history-open-error.failed-midi.stdout", bytes(open_error.trace))
                write_artifact(artifact_dir, "history-open-error.failure.txt", repr(error).encode())
            if open_error.process.poll() is None:
                try:
                    open_error.send(b"\x15quit\r")
                    open_error.finish(timeout=5)
                except BaseException:
                    open_error.close()
            raise
        finally:
            require(
                __import__("termios").tcgetattr(open_error.master) == open_error.baseline,
                "history-open failure did not restore complete termios state",
            )
            __import__("os").close(open_error.master)

        sync_file = root / "history-sync-error.txt"
        sync_config = root / "history-sync-error.ron"
        sync_config.write_text(
            f'(version:1, mappings:[], history:(capacity:3, file:Some("{sync_file}")), '
            "formatter:(acronyms:{}, separators:['_','-']))"
        )
        sync_error = PtyRun("--config", str(sync_config))
        try:
            sync_error.wait_prompt()
            command(sync_error, "status", b"patch=")
            saved_history = root / "history-before-sync-error.txt"
            if sync_file.exists():
                __import__("shutil").copyfile(sync_file, saved_history)
            sync_file.unlink(missing_ok=True)
            sync_file.mkdir()
            sync_file.joinpath("preserve.txt").write_bytes(b"owned sync obstruction\n")
            sync_error.send(b"quit\r")
            code, terminal, trace = sync_error.finish(timeout=5)
            require(
                code != 0
                and b"persistent editor history sync failed" in terminal.lower()
                and str(sync_file).encode() in terminal,
                f"persistent-history sync error was not reported: {code} {terminal[-1200:]!r}",
            )
            require(
                sync_file.joinpath("preserve.txt").read_bytes() == b"owned sync obstruction\n",
                "sync failure damaged its owned obstruction fixture",
            )
            if artifact_dir is not None:
                write_artifact(artifact_dir, "history-sync-error-terminal.raw", terminal)
                write_artifact(artifact_dir, "history-sync-error-midi.stdout", trace)
                if saved_history.exists():
                    write_artifact(artifact_dir, "history-before-sync-error.txt", saved_history.read_bytes())
        except BaseException as error:
            if artifact_dir is not None:
                write_artifact(artifact_dir, "history-sync-error.failed-terminal.raw", bytes(sync_error.terminal))
                write_artifact(artifact_dir, "history-sync-error.failed-midi.stdout", bytes(sync_error.trace))
                write_artifact(artifact_dir, "history-sync-error.failure.txt", repr(error).encode())
            if sync_error.process.poll() is None:
                try:
                    sync_error.send(b"\x15quit\r")
                    sync_error.finish(timeout=5)
                except BaseException:
                    sync_error.close()
            raise
        finally:
            require(
                __import__("termios").tcgetattr(sync_error.master) == sync_error.baseline,
                "history-sync failure did not restore complete termios state",
            )
            __import__("os").close(sync_error.master)

        config = root / "controller.ron"
        config.write_bytes(CONFIG_FIXTURE.read_bytes())
        session = PtyRun("--config", str(config), OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE="300")
        child_env = base_env(OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE="300")
        receipt: dict[str, object] = {
            "source_binary_sha256": hashlib.sha256(BINARY.read_bytes()).hexdigest(),
            "argv": session.process.args,
            "environment": {
                name: child_env.get(name)
                for name in (
                    "TERM",
                    "NO_COLOR",
                    "OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE",
                    "OXURACK_RACK_LIVE_TEST_POST_REAP_MS",
                    "OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE",
                )
            },
            "dimensions_before": list(
                struct.unpack("HHHH", fcntl.ioctl(session.master, termios.TIOCGWINSZ, b"\0" * 8))
            ),
            "dimensions_used": None,
            "commands": [],
            "baseline": None,
            "frames": [],
            "exit": None,
            "termios_restored": None,
            "midi_rows": None,
            "failure": None,
        }
        primary_error: BaseException | None = None
        try:
            set_pty_size(session)
            receipt["dimensions_used"] = list(
                struct.unpack("HHHH", fcntl.ioctl(session.master, termios.TIOCGWINSZ, b"\0" * 8))
            )
            session.wait_prompt()
            receipt["commands"].append(SELECTORS)
            command(session, SELECTORS, b"Scope selectors updated")
            receipt["commands"].append("set lfo_main frequency_hz 1")
            command(session, "set lfo_main frequency_hz 1", b"lfo_main.frequency_hz=1")
            receipt["commands"].append("watch on")
            command(session, "watch on", b"observation watch on")
            receipt["commands"].append("scope live")
            command(session, "scope live", b"Scope live")
            receipt["commands"].append("play")
            command(session, "play", b"playing from sample")
            setup_commands: list[str] = []
            wait_for_sample(session, 150, setup_commands)
            live_before = wait_for_panel(session, 150, mode=b"live")
            baseline_revision = int(live_before[0].group(2))
            baseline_image_id = int(live_before[0].group(3))
            baseline_sample = int(live_before[0].group(4))
            receipt["commands"].extend(setup_commands)
            receipt["baseline"] = {
                "revision": baseline_revision,
                "image_id": baseline_image_id,
                "captured_sample": baseline_sample,
            }
            baseline = (baseline_revision, baseline_image_id, baseline_sample)
            partial_start = len(session.terminal)
            if artifact_dir is not None:
                write_artifact(
                    artifact_dir,
                    "debug-cc-partial-start.txt",
                    f"offset={partial_start} baseline_revision={baseline_revision} baseline_image_id={baseline_image_id} baseline_sample={live_before[0].group(4).decode()}\n".encode(),
                )
            session.send(b"sta")
            receipt["commands"].append("[partial input] sta")
            session.wait_for(b"sample=300", start=partial_start, timeout=10)
            session.wait_for(b"ParameterChanged", start=partial_start, timeout=10)
            watch_start = session.terminal.find(b"change=Core(ParameterChanged", partial_start)
            watch_end = session.terminal.find(b"\r\n", watch_start)
            require(watch_start >= 0 and watch_end >= 0, "sample-300 ParameterChanged watch line was incomplete")
            redraw_start = watch_end + 2
            session.wait_for(b"> sta", start=redraw_start, timeout=10)
            receipt["commands"].append("held partial sta across sample-300 event and watch repaint")
            held_frame = wait_for_panel(
                session,
                420,
                mode=b"live",
                minimum_image_id=baseline_image_id + 2,
            )
            receipt["latest_held_frame"] = {
                "revision": int(held_frame[0].group(2)),
                "image_id": int(held_frame[0].group(3)),
                "captured_sample": int(held_frame[0].group(4)),
            }
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and not has_two_newer_live_scope_frames(
                bytes(session.terminal[redraw_start:]), baseline
            ):
                session.pump(0.025)
            frames = distinct_live_scope_pair(bytes(session.terminal[redraw_start:]))
            qualifying_frames = newer_live_scope_frames(frames, baseline)
            receipt["frames"] = [list(frame) for frame in frames]
            receipt["qualifying_frames"] = [list(frame) for frame in qualifying_frames]
            require(
                has_two_newer_live_scope_frames(bytes(session.terminal[redraw_start:]), baseline)
                and qualifying_frames[-1][2] >= 420,
                f"held line survived fewer than two complete, distinct increasing live Scope images after baseline {baseline}: {frames!r}",
            )
            first_frame = next(match for match in PANEL.finditer(scope_visible(bytes(session.terminal[redraw_start:]))) if (int(match.group(2)), int(match.group(3)), int(match.group(4))) == qualifying_frames[0])
            one_frame = scope_visible(bytes(session.terminal[redraw_start:]))[first_frame.start():first_frame.end()]
            require(
                not has_two_newer_live_scope_frames(
                    live_before[1] + b"\r\n" + one_frame, baseline
                ),
                "baseline plus one newer frame passed the same complete-image predicate",
            )
            require(
                not has_two_newer_live_scope_frames(one_frame + b"\r\n" + one_frame, baseline),
                "duplicate same-frame repaint passed the same complete-image predicate",
            )
            # Complete the pre-existing partial word after the async CC outcome.
            command(session, "tus", b"patch=", start=partial_start)
            receipt["commands"].append("tus + Enter")
            command(session, "controller status", b"accepted=1 applied=1 ignored=1")
            receipt["commands"].append("controller status")
            require(b"last_cc=(channel=3,cc=74,value=17)" in scope_visible(bytes(session.terminal)), "controller status omitted the last valid unmapped CC tuple")
            command(session, "get tm_main inversion_probability", b"inversion_probability=1")
            receipt["commands"].append("get tm_main inversion_probability")
            terminal_before_quit = scope_visible(bytes(session.terminal))
            changed_lines = [line for line in terminal_before_quit.splitlines() if b"ParameterChanged" in line]
            expected_change = re.compile(
                rb"seq=\d+ batch=\d+ last=(?:true|false) lifetime=\d+ sample=300 source=Command "
                rb"change=Core\(ParameterChanged \{ module: \"tm_main\", "
                rb"param: ParameterName\(\"inversion_probability\"\), "
                rb"previous: Some\(Float\(0\.25\)\), new: Float\(1\.0\), source: Command \}\)"
            )
            require(
                len(changed_lines) == 1 and expected_change.fullmatch(changed_lines[0]) is not None,
                f"expected exactly one mapped ParameterChanged with literal sample/base/source fields: {changed_lines!r}",
            )
            controller_lines = [
                line for line in terminal_before_quit.splitlines() if b"rack-live: controller " in line
            ]
            require(len(controller_lines) == 1, f"expected one controller status line: {controller_lines!r}")
            require(
                re.search(
                    rb"input=debug fixture epoch=\d+ last_cc=\(channel=3,cc=74,value=17\) "
                    rb"accepted=1 applied=1 ignored=1 rejected=0 retired=0 overflow=false last_rejection=none$",
                    controller_lines[0],
                )
                is not None,
                f"controller counters/last tuple differ from the exact debug scenario: {controller_lines[0]!r}",
            )
            receipt["commands"].append("quit")
            session.send(b"quit\r")
            code, terminal, trace = session.finish()
            receipt["exit"] = code
            require(code == 0, f"debug-CC session failed: {code} {bytes(terminal[-1200:])!r}")
            receipt["midi_rows"] = assert_midi_only(bytes(trace), nonempty=False)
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
        except BaseException as error:
            primary_error = error
            receipt["failure"] = repr(error)
            if artifact_dir is not None:
                write_artifact(artifact_dir, "debug-cc-terminal.failed.raw", bytes(session.terminal))
                write_artifact(artifact_dir, "debug-cc-midi.failed.stdout", bytes(session.trace))
            else:
                print(f"RAW FAILED CONTROLLER PTY TERMINAL={bytes(session.terminal)!r}", file=sys.stderr)
                print(f"RAW FAILED CONTROLLER PTY MIDI={bytes(session.trace)!r}", file=sys.stderr)
        finally:
            cleanup_errors: list[str] = []
            if session.process.poll() is None:
                try:
                    session.send(b"\x15quit\r")
                    code, terminal, trace = session.finish(timeout=5)
                    receipt["cleanup_exit"] = code
                    if receipt["exit"] is None:
                        receipt["exit"] = code
                    if receipt["midi_rows"] is None:
                        receipt["cleanup_midi_rows"] = len(trace.splitlines())
                    if not bytes(session.terminal):
                        session.terminal.extend(terminal)
                except BaseException as cleanup_error:
                    cleanup_errors.append(repr(cleanup_error))
                    try:
                        session.close()
                    except BaseException as close_error:
                        cleanup_errors.append(f"close: {close_error!r}")
            try:
                receipt["termios_restored"] = termios.tcgetattr(session.master) == session.baseline
            except OSError as cleanup_error:
                receipt["termios_restored"] = None
                cleanup_errors.append(f"termios read: {cleanup_error!r}")
            if cleanup_errors:
                receipt["cleanup_errors"] = cleanup_errors
            if receipt["termios_restored"] is not True:
                receipt["failure"] = receipt["failure"] or f"complete termios state was not restored ({receipt['termios_restored']!r})"
            if artifact_dir is not None:
                write_artifact(
                    artifact_dir,
                    "debug-cc-process-receipt.json",
                    (json.dumps(receipt, indent=2) + "\n").encode(),
                )
            try:
                os.close(session.master)
            except OSError as cleanup_error:
                cleanup_errors.append(f"master close: {cleanup_error!r}")
                receipt["cleanup_errors"] = cleanup_errors
                if artifact_dir is not None:
                    write_artifact(
                        artifact_dir,
                        "debug-cc-process-receipt.after-close-error.json",
                        (json.dumps(receipt, indent=2) + "\n").encode(),
                    )
        if primary_error is not None:
            if receipt.get("cleanup_errors"):
                raise AssertionError(f"debug-CC primary failure {primary_error!r}; cleanup failures {receipt['cleanup_errors']!r}") from primary_error
            raise primary_error
        require_termios_restored(receipt["termios_restored"], "debug-CC process")
        require(not receipt.get("cleanup_errors"), f"debug-CC process cleanup failed: {receipt.get('cleanup_errors')!r}")
    print("controller/config process regression passed (debug queue proves software wiring only)")


if __name__ == "__main__":
    main()
