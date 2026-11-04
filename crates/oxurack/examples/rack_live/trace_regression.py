#!/usr/bin/env python3
"""Finite public-entrypoint trace pressure checks for rack-live on Unix."""

from __future__ import annotations

import fcntl
import hashlib
import json
import os
import pathlib
import pty
import re
import select
import signal
import subprocess
import sys
import termios
import time

sys.dont_write_bytecode = True

from pty_regression import ANSI, WATCHDOG, base_env, process_rows, require


ROOT = pathlib.Path(__file__).resolve().parents[4]
BINARY = ROOT / "target/debug/examples/rack-live"
PATCH = ROOT / "crates/oxurack/examples/patches/turing-machine-midi.ron"
SOURCE_HEAD = subprocess.run(
    ["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=True
).stdout.strip()
SOURCE_DIRTY = bool(subprocess.run(
    ["git", "status", "--porcelain"], cwd=ROOT, capture_output=True, text=True, check=True
).stdout.strip())
MIDI_ROW = re.compile(rb"[0-9]+\|[0-9A-Fa-f]{2}(?: [0-9A-Fa-f]{2}){2}\n")
RECEIPTS = pathlib.Path(os.environ.get("OXURACK_TRACE_RECEIPT_DIR", "/tmp"))
HOST_CODE = r"""
import os, subprocess, sys
pid_fd = int(sys.argv[1])
child = subprocess.Popen(sys.argv[2:], stdin=0, stdout=1, stderr=2, close_fds=True)
os.write(pid_fd, (str(child.pid) + "\n").encode())
os.close(pid_fd)
raise SystemExit(child.wait())
"""


def process_metadata(pids: list[int], foreground_pgid: int) -> list[dict[str, object]]:
    result = subprocess.run(
        ["ps", "-p", ",".join(str(pid) for pid in pids), "-o", "pid=,ppid=,pgid=,command="],
        capture_output=True,
        text=True,
        check=True,
    )
    rows = []
    for line in result.stdout.splitlines():
        fields = line.split(None, 3)
        if len(fields) == 4:
            pid = int(fields[0])
            rows.append({
                "pid": pid,
                "ppid": int(fields[1]),
                "sid": os.getsid(pid),
                "pgid": int(fields[2]),
                "tpgid": foreground_pgid,
                "command": fields[3],
            })
    return rows


def process_state(pid: int) -> str:
    result = subprocess.run(
        ["ps", "-p", str(pid), "-o", "stat="],
        capture_output=True,
        text=True,
        check=True,
    )
    return result.stdout.strip()


def process_is_live(state: str) -> bool:
    return bool(state) and state[0] not in "ZEX"


def trace_failure_witness(terminal: bytes) -> dict[str, object]:
    text = ANSI.sub(b"", terminal).decode("utf-8", "replace")
    lines = [line.strip(" \r") for line in text.splitlines()]
    summary = next((line for line in reversed(lines) if "committed_rows=" in line), None)
    require(summary is not None, "product failure report omitted trace accounting")
    values = {
        key: int(value)
        for key, value in re.findall(
            r"\b(committed_rows|stdout_write_acked_rows|queued_not_inflight_rows|"
            r"in_flight_unknown_rows|last_ipc_frame_bytes_sent|"
            r"batch_frame_written_without_stdout_ACK_rows)=(\d+)",
            summary,
        )
    }
    required = {
        "committed_rows",
        "stdout_write_acked_rows",
        "queued_not_inflight_rows",
        "in_flight_unknown_rows",
        "last_ipc_frame_bytes_sent",
        "batch_frame_written_without_stdout_ACK_rows",
    }
    require(required <= values.keys(), f"incomplete trace accounting: {summary!r}")
    exit_matches = re.findall(r"\bhelper_exit=(.*?)\s+paths_removed=", summary)
    helper_exit = exit_matches[-1] if exit_matches else None
    require(helper_exit is not None and helper_exit != "None",
            f"trace helper exit/reap status absent from failure report: {summary!r}")
    return {
        "summary": summary,
        "counts": values,
        "helper_exit": helper_exit,
        "editor_status_exposed": False,
        "editor_status_note": "the editor-owned Fatal precedes its own reap; recorded child PID disappearance is checked separately",
        "paths_removed": "paths_removed=true" in summary,
    }


class TraceRun:
    """Use the canonical foreground PTY setup with an independently held stdout pipe."""

    def __init__(self, *, prefill: bool = False, closed_reader: bool = False) -> None:
        self.master, slave = pty.openpty()
        self.baseline = termios.tcgetattr(self.master)
        self.reader, writer = os.pipe()
        self.prefilled = bytearray()
        self.reader_open = not closed_reader
        if prefill:
            os.set_blocking(writer, False)
            chunk = b"HARNESS_PREFILL\n" * 512
            while True:
                try:
                    written = os.write(writer, chunk)
                    self.prefilled.extend(chunk[:written])
                except BlockingIOError:
                    break
            require(bool(self.prefilled), "harness did not prefill stdout to EAGAIN")
            # The child inherits the blocking open-file description.
            os.set_blocking(writer, True)
        if closed_reader:
            os.close(self.reader)
            self.reader = -1

        def attach_controlling_terminal() -> None:
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        pid_reader, pid_writer = os.pipe()
        self.process = subprocess.Popen(
            [sys.executable, "-c", HOST_CODE, str(pid_writer), str(BINARY), "--patch", str(PATCH)],
            stdin=slave,
            stdout=writer,
            stderr=slave,
            env=base_env(OXURACK_RACK_LIVE_TEST_POST_REAP_MS="150"),
            pass_fds=(pid_writer,),
            close_fds=True,
            preexec_fn=attach_controlling_terminal,
        )
        os.close(slave)
        os.close(writer)
        os.close(pid_writer)
        os.set_blocking(self.master, False)
        os.set_blocking(pid_reader, False)
        pid_bytes = bytearray()
        deadline = time.monotonic() + WATCHDOG
        while time.monotonic() < deadline and b"\n" not in pid_bytes:
            ready, _, _ = select.select([pid_reader], [], [], 0.025)
            if ready:
                pid_bytes.extend(os.read(pid_reader, 64))
        os.close(pid_reader)
        require(b"\n" in pid_bytes, "separate terminal host did not report rack PID")
        self.rack_pid = int(pid_bytes.splitlines()[0])
        if self.reader_open:
            os.set_blocking(self.reader, False)
        self.terminal = bytearray()
        self.stdout = bytearray()
        self.children: list[tuple[int, int, str]] = []
        self.metadata: list[dict[str, object]] = []
        self.parent_live_cleanup_witness: dict[str, object] | None = None
        self.foreground_pgid = os.tcgetpgrp(self.master)

    def pump(
        self,
        timeout: float = 0.025,
        *,
        drain_stdout: bool = True,
        read_terminal: bool = True,
    ) -> None:
        ready, _, _ = select.select([self.master], [], [], timeout)
        if self.reader_open and drain_stdout:
            try:
                self.stdout.extend(os.read(self.reader, 65_536))
            except BlockingIOError:
                pass
        for descriptor in ready if read_terminal else ():
            try:
                chunk = os.read(descriptor, 65_536)
            except BlockingIOError:
                continue
            if chunk:
                self.terminal.extend(chunk)

    def wait_for(
        self,
        needle: bytes,
        timeout: float = WATCHDOG,
        *,
        drain_stdout: bool = True,
    ) -> None:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline and self.process.poll() is None:
            self.pump(drain_stdout=drain_stdout)
            if needle in self.terminal:
                return
        raise AssertionError(
            f"missing terminal output {needle!r}; exit={self.process.poll()} "
            f"tail={bytes(self.terminal[-900:])!r}"
        )

    def wait_prompt(self, *, drain_stdout: bool = True) -> None:
        self.wait_for(b"[ready]> ", drain_stdout=drain_stdout)

    def send(self, command: str) -> None:
        os.write(self.master, command.encode("utf-8") + b"\r")

    def set_fast_clock_and_play(self, *, drain_stdout: bool = True) -> float:
        self.wait_prompt(drain_stdout=drain_stdout)
        rows = [row for row in process_rows() if row[1] == self.rack_pid]
        self.children = rows
        require(
            any("--trace-worker" in row[2] for row in rows)
            and any("--editor-worker" in row[2] for row in rows),
            f"expected distinct trace/editor helper processes, saw {rows!r}",
        )
        self.metadata = process_metadata(
            [self.process.pid, self.rack_pid, *(row[0] for row in rows)],
            self.foreground_pgid,
        )
        by_pid = {row["pid"]: row for row in self.metadata}
        host = by_pid[self.process.pid]
        rack = by_pid[self.rack_pid]
        require(host["sid"] == self.process.pid and host["pgid"] == self.process.pid,
                f"separate terminal host is not the foreground session leader: {host!r}")
        require(host["tpgid"] == self.foreground_pgid == self.process.pid,
                f"terminal foreground process group mismatch: host={host!r} tcgetpgrp={self.foreground_pgid}")
        require(rack["sid"] == host["sid"] and rack["tpgid"] == host["tpgid"]
                and rack["pid"] != rack["sid"],
                f"rack is not a nonleader in the controlling session: host={host!r} rack={rack!r}")
        self.send("set clock_main bpm 1000.0")
        self.wait_for(b"clock_main.bpm=1000", drain_stdout=drain_stdout)
        self.send("set clock_main ppqn 30")
        self.wait_for(b"clock_main.ppqn=30", drain_stdout=drain_stdout)
        self.send("play")
        self.wait_for(b"playing from sample 0", drain_stdout=drain_stdout)
        return time.monotonic()

    def status_sample(self, *, drain_stdout: bool = True) -> tuple[int, float]:
        start = len(self.terminal)
        sent_at = time.monotonic()
        self.send("status")
        deadline = time.monotonic() + 2.0
        while time.monotonic() < deadline and self.process.poll() is None:
            self.pump(drain_stdout=drain_stdout)
            if b"global BPM is patch metadata" in self.terminal[start:]:
                match = re.search(rb"sample=(\d+)", self.terminal[start:])
                if match:
                    return int(match.group(1)), time.monotonic() - sent_at
        raise AssertionError("status command did not produce a sample witness")

    def await_parent_live_cleanup(self) -> dict[str, object]:
        deadline = time.monotonic() + 3.0
        helper_pids = {pid for pid, _, _ in self.children}
        while time.monotonic() < deadline and self.process.poll() is None:
            live = {pid for pid, _, _ in process_rows()}
            state_before = process_state(self.rack_pid) if self.rack_pid in live else ""
            if process_is_live(state_before) and helper_pids.isdisjoint(live):
                restored = termios.tcgetattr(self.master) == self.baseline
                state_after = process_state(self.rack_pid)
                if restored and process_is_live(state_after):
                    self.parent_live_cleanup_witness = {
                        "parent_pid": self.rack_pid,
                        "parent_state_before_termios": state_before,
                        "parent_state_after_termios": state_after,
                        "trace_and_editor_helper_pids_reaped": sorted(helper_pids),
                        "full_termios_equal_while_parent_alive": True,
                        "termios_read_bracketed_by_live_parent": True,
                        "foreground_pgid": self.foreground_pgid,
                        "rack_session_and_group_metadata": self.metadata[
                            next(i for i, item in enumerate(self.metadata) if item["pid"] == self.rack_pid)
                        ],
                        "elapsed_since_observation_origin_seconds": time.monotonic() - self.shutdown_started,
                    }
                    return self.parent_live_cleanup_witness
            self.pump(0.005, drain_stdout=False)
        raise AssertionError(
            "could not witness both helper reaps and full termios restoration while rack parent remained alive"
        )

    def finish(self, *, drain_stdout: bool = True, expected_exit: int) -> dict[str, object]:
        deadline = time.monotonic() + WATCHDOG
        while self.process.poll() is None and time.monotonic() < deadline:
            self.pump(drain_stdout=drain_stdout)
        if self.process.poll() is None:
            raise AssertionError("product did not exit before the harness watchdog")
        self.process.wait()
        self.pump(0.05, drain_stdout=drain_stdout)
        live = {pid for pid, _, _ in process_rows()}
        remaining = [row for row in self.children if row[0] in live]
        failure_witness = None
        if expected_exit != 0:
            failure_witness = trace_failure_witness(bytes(self.terminal))
        report = {
            "exit": self.process.returncode,
            "expected_exit": expected_exit,
            "rack_pid": self.rack_pid,
            "rack_pid_gone": self.rack_pid not in live,
            "foreground_pgid": self.foreground_pgid,
            "process_metadata_before_exit": self.metadata,
            "children_seen": self.children,
            "remaining_recorded_child_pids": remaining,
            "termios_full_equal": termios.tcgetattr(self.master) == self.baseline,
            "terminal_tail": bytes(self.terminal[-1000:]).decode("ascii", "backslashreplace"),
            "trace_failure_witness": failure_witness,
            "stdout_bytes": len(self.stdout),
            "stdout_sha256": hashlib.sha256(self.stdout).hexdigest(),
        }
        require(self.process.returncode == expected_exit, f"unexpected product exit: {report!r}")
        require(not remaining, f"recorded helper PID(s) remain after product wait: {remaining!r}")
        require(report["rack_pid_gone"], f"rack PID {self.rack_pid} remains after host wait")
        require(report["termios_full_equal"], "full baseline termios was not restored")
        return report

    def close(self) -> None:
        if self.process.poll() is None:
            try:
                os.killpg(self.process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill()
                try:
                    os.kill(self.rack_pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                for pid, _, _ in self.children:
                    try:
                        os.kill(pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                self.process.wait(timeout=2)
        for descriptor in (self.master, self.reader):
            if descriptor >= 0:
                try:
                    os.close(descriptor)
                except OSError:
                    pass


def save_receipt(name: str, report: dict[str, object], stdout: bytes, terminal: bytes = b"") -> None:
    RECEIPTS.mkdir(parents=True, exist_ok=True)
    report.setdefault("source_head", SOURCE_HEAD)
    report.setdefault("source_worktree_dirty_at_run", SOURCE_DIRTY)
    (RECEIPTS / f"trace-{name}.stdout.bin").write_bytes(stdout)
    (RECEIPTS / f"trace-{name}.terminal.bin").write_bytes(terminal)
    report["terminal_bytes"] = len(terminal)
    report["terminal_sha256"] = hashlib.sha256(terminal).hexdigest()
    (RECEIPTS / f"trace-{name}.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"case": name, **report}, sort_keys=True))


def save_failure(name: str, run: TraceRun, error: BaseException) -> None:
    save_receipt(
        f"{name}-failed",
        {
            "failure": repr(error),
            "exit_at_capture": run.process.poll(),
            "rack_pid": run.rack_pid,
            "children_seen": run.children,
            "foreground_pgid": run.foreground_pgid,
            "termios_full_equal_at_capture": termios.tcgetattr(run.master) == run.baseline,
            "terminal_tail": bytes(run.terminal[-1000:]).decode("ascii", "backslashreplace"),
            "prefill_bytes": len(run.prefilled),
            "prefill_sha256": hashlib.sha256(run.prefilled).hexdigest(),
        },
        bytes(run.stdout),
        bytes(run.terminal),
    )


def check_rows(stdout: bytes) -> int:
    rows = stdout.splitlines(keepends=True)
    require(bool(rows), "released trace contained no MIDI rows")
    require(all(MIDI_ROW.fullmatch(row) for row in rows), f"stdout contained non-MIDI or partial rows: {stdout[:256]!r}")
    return len(rows)


def run_released_before_deadline() -> None:
    run = TraceRun(prefill=True)
    try:
        play_started = run.set_fast_clock_and_play(drain_stdout=False)
        first, first_elapsed = run.status_sample(drain_stdout=False)
        first_at = time.monotonic() - play_started
        second, second_elapsed = run.status_sample(drain_stdout=False)
        second_at = time.monotonic() - play_started
        released_at = time.monotonic()
        require(second > first, f"sample did not advance under held stdout: {first} -> {second}")
        require(second_at < 0.5, "sample witnesses missed the 500ms trace deadline")
        run.pump(0.05, drain_stdout=True)
        run.send("quit")
        run.shutdown_started = time.monotonic()
        cleanup_witness = run.await_parent_live_cleanup()
        report = run.finish(drain_stdout=True, expected_exit=0)
        require(run.stdout.startswith(run.prefilled), "known harness prefill did not remain the pipe prefix")
        product_bytes = bytes(run.stdout[len(run.prefilled):])
        rows = check_rows(product_bytes)
        report.update({
            "prefill_bytes": len(run.prefilled),
            "prefill_sha256": hashlib.sha256(run.prefilled).hexdigest(),
            "release_elapsed_seconds": released_at - play_started,
            "sample_witnesses": [first, second],
            "sample_witness_elapsed_since_play": [first_at, second_at],
            "status_elapsed_seconds": [first_elapsed, second_elapsed],
            "product_trace_rows_after_prefill": rows,
            "product_trace_sha256": hashlib.sha256(product_bytes).hexdigest(),
            "parent_live_cleanup_witness": cleanup_witness,
        })
        save_receipt("released", report, bytes(run.stdout), bytes(run.terminal))
    except BaseException as error:
        save_failure("released", run, error)
        raise
    finally:
        run.close()


def run_held_pipe_failure() -> None:
    run = TraceRun(prefill=True)
    try:
        play_started = run.set_fast_clock_and_play(drain_stdout=False)
        first, first_elapsed = run.status_sample(drain_stdout=False)
        first_at = time.monotonic() - play_started
        second, second_elapsed = run.status_sample(drain_stdout=False)
        second_at = time.monotonic() - play_started
        require(second > first, f"sample did not advance while stdout stayed full: {first} -> {second}")
        require(second_at < 0.5, "sample witnesses arrived outside the 500ms observed-service interval")
        # No quit, EOF, cancellation, or signal follows these playing witnesses.
        run.shutdown_started = time.monotonic()
        cleanup_witness = run.await_parent_live_cleanup()
        report = run.finish(drain_stdout=False, expected_exit=1)
        no_read_before_exit = len(run.stdout) == 0
        require(no_read_before_exit, "failure oracle drained stdout before actual parent exit")
        failure = report["trace_failure_witness"]
        require(
            "oldest committed trace row exceeded 500ms observed-service deadline"
            in failure["summary"],
            "held stdout did not fail through the automatic oldest-row deadline",
        )
        require(
            failure["counts"]["stdout_write_acked_rows"] == 0
            and failure["counts"]["in_flight_unknown_rows"] >= 1,
            f"held trace accounting did not preserve the unknown write prefix: {failure!r}",
        )
        require(failure["paths_removed"], "trace helper paths were not removed after reap")
        # Drain only after parent and both recorded children have actually exited.
        run.pump(0.05, drain_stdout=True)
        require(bytes(run.stdout) == bytes(run.prefilled), "held failure wrote beyond the known full-pipe prefill")
        report.update({
            "prefill_bytes": len(run.prefilled),
            "prefill_sha256": hashlib.sha256(run.prefilled).hexdigest(),
            "sample_witnesses": [first, second],
            "sample_witness_elapsed_since_play": [first_at, second_at],
            "status_elapsed_seconds": [first_elapsed, second_elapsed],
            "stdout_read_started_after_parent_and_host_exit": no_read_before_exit,
            "stdout_rows_before_exit": 0,
            "stdout_complete_trace": False,
            "parent_live_cleanup_witness": cleanup_witness,
        })
        save_receipt("held-failure", report, bytes(run.stdout), bytes(run.terminal))
    except BaseException as error:
        save_failure("held-failure", run, error)
        raise
    finally:
        run.close()


def run_combined_watch_partial_parent_sigint() -> None:
    run = TraceRun(prefill=True)
    try:
        play_started = run.set_fast_clock_and_play(drain_stdout=False)
        run.send("watch on")
        run.wait_for(b"observation watch on", drain_stdout=False)
        os.write(run.master, b"sta")
        deadline = time.monotonic() + 0.25
        while time.monotonic() < deadline:
            run.pump(0.005, drain_stdout=False)
            plain = ANSI.sub(b"", run.terminal).replace(b"\x1b7", b"").replace(b"\x1b8", b"")
            if plain.endswith(b"> sta"):
                break
        else:
            raise AssertionError("partial sta was not painted before parent SIGINT")
        partial_painted_at = len(run.terminal)
        elapsed = time.monotonic() - play_started
        require(elapsed < 0.45, "combined setup missed the pre-stall cancellation interval")
        run.shutdown_started = time.monotonic()
        os.kill(run.rack_pid, signal.SIGINT)
        cleanup_witness = run.await_parent_live_cleanup()
        report = run.finish(drain_stdout=False, expected_exit=1)
        require(len(run.stdout) == 0, "combined oracle drained stdout before actual exit")
        terminal_after_partial = ANSI.sub(b"", bytes(run.terminal[partial_painted_at:]))
        require(b"change=Reset" in terminal_after_partial, "cleanup Reset was not rendered after partial input")
        require(
            b"watch page remained unacknowledged" not in terminal_after_partial,
            "final watch ACK debt remained after cancellation",
        )
        run.pump(0.05, drain_stdout=True)
        require(bytes(run.stdout) == bytes(run.prefilled), "combined route wrote beyond the held stdout prefill")
        report.update({
            "scope": "combined held stdout, painted partial sta, watch, and direct parent SIGINT",
            "partial_input": "sta",
            "partial_painted_before_signal": True,
            "parent_sigint_seconds_after_play": elapsed,
            "reset_watch_after_partial": True,
            "stdout_unread_through_exit": True,
            "prefill_bytes": len(run.prefilled),
            "prefill_sha256": hashlib.sha256(run.prefilled).hexdigest(),
            "parent_live_cleanup_witness": cleanup_witness,
            "binary_sha256": hashlib.sha256(BINARY.read_bytes()).hexdigest(),
        })
        save_receipt("combined-watch-cancel", report, bytes(run.stdout), bytes(run.terminal))
    except BaseException as error:
        save_failure("combined-watch-cancel", run, error)
        raise
    finally:
        run.close()


def run_closed_reader_failure() -> None:
    run = TraceRun(closed_reader=True)
    try:
        run.set_fast_clock_and_play()
        run.shutdown_started = time.monotonic()
        cleanup_witness = run.await_parent_live_cleanup()
        report = run.finish(drain_stdout=False, expected_exit=1)
        require("panic" not in str(report["terminal_tail"]).lower(), "closed reader caused a visible panic path")
        report.update({
            "stdout_reader_closed_before_spawn": True,
            "exit_is_explicit_failure": True,
            "parent_live_cleanup_witness": cleanup_witness,
        })
        save_receipt("closed-reader", report, bytes(run.stdout), bytes(run.terminal))
    except BaseException as error:
        save_failure("closed-reader", run, error)
        raise
    finally:
        run.close()


def run_slow_stderr_control() -> None:
    run = TraceRun()
    try:
        play_started = run.set_fast_clock_and_play()
        first, first_elapsed = run.status_sample()
        baseline_statuses = run.terminal.count(b"global BPM is patch metadata")
        for _ in range(8):
            run.send("status")
        hold_started = time.monotonic()
        while time.monotonic() - hold_started < 0.25:
            run.pump(0.02, drain_stdout=True, read_terminal=False)
        held_seconds = time.monotonic() - hold_started
        run.pump(0.05, drain_stdout=True)
        deadline = time.monotonic() + 2.0
        while (
            run.terminal.count(b"global BPM is patch metadata") < baseline_statuses + 8
            and time.monotonic() < deadline
            and run.process.poll() is None
        ):
            run.pump(0.02, drain_stdout=True)
        observed_statuses = run.terminal.count(b"global BPM is patch metadata") - baseline_statuses
        require(observed_statuses == 8, f"slow-stderr queue lost or duplicated status outcomes: {observed_statuses}/8")
        second, second_elapsed = run.status_sample()
        require(second > first, f"sample did not progress during slow stderr: {first} -> {second}")
        require(held_seconds >= 0.25, "stderr consumer hold ended before its bounded interval")
        run.send("quit")
        run.shutdown_started = time.monotonic()
        cleanup_witness = run.await_parent_live_cleanup()
        report = run.finish(expected_exit=0)
        product_rows = check_rows(bytes(run.stdout))
        report.update({
            "stderr_hold_seconds": held_seconds,
            "stderr_hold_stdout_reader_active": True,
            "queued_status_commands": 8,
            "observed_status_outcomes": observed_statuses,
            "sample_witnesses": [first, second],
            "sample_elapsed_seconds": [first_elapsed, second_elapsed],
            "product_trace_rows": product_rows,
            "parent_live_cleanup_witness": cleanup_witness,
        })
        save_receipt("slow-stderr", report, bytes(run.stdout), bytes(run.terminal))
    except BaseException as error:
        save_failure("slow-stderr", run, error)
        raise
    finally:
        run.close()


def run_playing_command_flood() -> None:
    commands = (
        "set clock_main bpm 1000\n"
        "set clock_main ppqn 30\n"
        "play\n"
        + "status\n" * 64
        + "quit\n"
    ).encode()
    process = subprocess.Popen(
        [str(BINARY), "--patch", str(PATCH)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=base_env(),
    )
    children: list[tuple[int, int, str]] = []
    deadline = time.monotonic() + 2.0
    while time.monotonic() < deadline and len(children) < 2 and process.poll() is None:
        children = [row for row in process_rows() if row[1] == process.pid]
        time.sleep(0.01)
    try:
        stdout, stderr = process.communicate(commands, timeout=WATCHDOG)
    except subprocess.TimeoutExpired:
        process.kill()
        stdout, stderr = process.communicate()
        report = {
            "exit": process.returncode,
            "failure": "playing command-flood exceeded watchdog; harness kill is failure",
            "children_seen": children,
        }
        save_receipt("playing-command-flood-failed", report, stdout, stderr)
        raise AssertionError("playing command-flood exceeded the harness watchdog")
    live = {pid for pid, _, _ in process_rows()}
    remaining = [row for row in children if row[0] in live]
    rows = stdout.splitlines(keepends=True)
    require(process.returncode == 0, f"playing command-flood exited {process.returncode}: {stderr[-800:]!r}")
    require(len(children) == 2 and not remaining, f"command-flood helper PIDs were not both reaped: {children!r} remaining={remaining!r}")
    require(all(MIDI_ROW.fullmatch(row) for row in rows), "command-flood stdout was not strict MIDI-only")
    status_count = stderr.count(b"global BPM is patch metadata")
    require(status_count == 64, f"playing command-flood completed {status_count}/64 status outcomes")
    samples = [int(value) for value in re.findall(rb"sample=(\d+) running=true", stderr)]
    require(len(samples) == 64 and max(samples) > min(samples),
            f"status samples did not show progress through all 64 commands: count={len(samples)} range={samples[:4]}..{samples[-4:]}")
    report = {
        "exit": process.returncode,
        "expected_exit": 0,
        "command_flood": "64 status commands in one pipe write while playing",
        "completed_status_outcomes": status_count,
        "status_sample_first_last": [samples[0], samples[-1]],
        "status_samples_monotonic": all(a <= b for a, b in zip(samples, samples[1:])),
        "product_trace_rows": len(rows),
        "stdout_sha256": hashlib.sha256(stdout).hexdigest(),
        "stderr_sha256": hashlib.sha256(stderr).hexdigest(),
        "children_seen": children,
        "remaining_recorded_child_pids": remaining,
        "protected_credit_high_water_externally_observed": False,
    }
    require(report["status_samples_monotonic"], f"status sample order regressed: {samples!r}")
    save_receipt("playing-command-flood", report, stdout, stderr)


def main() -> int:
    if not sys.platform.startswith("darwin") and not sys.platform.startswith("linux"):
        raise SystemExit("trace regression currently requires a supported Unix PTY")
    require(BINARY.is_file(), f"build the default rack-live example first: {BINARY}")
    run_released_before_deadline()
    run_held_pipe_failure()
    run_combined_watch_partial_parent_sigint()
    run_closed_reader_failure()
    run_slow_stderr_control()
    run_playing_command_flood()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
