#!/usr/bin/env python3
"""Finite public-entrypoint shutdown and session workflow regressions."""

from __future__ import annotations

import fcntl
import hashlib
import os
import pathlib
import pty
import re
import select
import signal
import subprocess
import sys
import termios
import tempfile
import time

import pty_regression as canonical
import trace_regression as trace_cases


BINARY = canonical.BINARY
PATCH = canonical.PATCH
WATCHDOG = 8.0


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def children(parent: int) -> list[tuple[int, str]]:
    return [(pid, command) for pid, ppid, command in canonical.process_rows() if ppid == parent]


def worker_pids(parent: int) -> dict[str, int]:
    found: dict[str, int] = {}
    for pid, command in children(parent):
        if "--editor-worker" in command:
            found["editor"] = pid
        elif "--trace-worker" in command:
            found["trace"] = pid
    return found


def present_pids(pids: list[int]) -> list[int]:
    active = {pid for pid, _, _ in canonical.process_rows()}
    return [pid for pid in pids if pid in active]


def live_parent_termios_witness(process: subprocess.Popen[bytes], master: int,
                                baseline: list[object], workers: list[int]) -> dict[str, object] | None:
    if process.poll() is not None or present_pids(workers):
        return None
    try:
        before = trace_cases.process_state(process.pid)
    except subprocess.CalledProcessError:
        return None
    if not trace_cases.process_is_live(before) or process.poll() is not None:
        return None
    during = termios.tcgetattr(master)
    try:
        after = trace_cases.process_state(process.pid)
    except subprocess.CalledProcessError:
        return None
    if process.poll() is not None or not trace_cases.process_is_live(after):
        return None
    return {
        "rack_pid": process.pid,
        "rack_state_before": before,
        "rack_state_after": after,
        "workers_absent": True,
        "termios_baseline": baseline,
        "termios_during": during,
        "termios_equal": during == baseline,
        "observed_monotonic": time.monotonic(),
    }


def run_rejected_commands() -> None:
    missing_root = pathlib.Path(tempfile.mkdtemp(prefix="oxurack-shutdown-missing-"))
    missing_root.rmdir()
    missing_patch = missing_root / "missing.ron"
    missing_save = missing_root / "live.ron"
    commands = (
        "watch on\n"
        "set tm_main inversion_probability 0.375\n"
        "get tm_main inversion_probability\n"
        "set tm_main inversion_probability 1.5\n"
        "get tm_main inversion_probability\n"
        f"load {missing_patch}\n"
        "get tm_main inversion_probability\n"
        "status\n"
        f"save {missing_save}\n"
        "get tm_main inversion_probability\n"
        "status\n"
        'note edit 0 ("must not land", None)\n'
        "note list\n"
        'label set module missing display_name "must not land"\n'
        "label get rack display_name\n"
        "set tm_main inversion_probability 0.5\n"
        "get tm_main inversion_probability\n"
        "quit\n"
    ).encode()
    result = canonical.launch_pipe(commands)
    try:
        require(result.returncode == 0, f"rejected-command session exited {result.returncode}: {result.stderr[-1800:]!r}")
        require(not missing_save.exists(), "failed save created a file under the missing directory")
        stderr = result.stderr
        require(stderr.count(b"inversion_probability=0.375") >= 4, f"q=0.375 did not survive invalid set/load/save: {stderr[-2200:]!r}")
        require(b"inversion_probability=0.5" in stderr, "later valid q=0.5 was not delivered")
        require(b"must not land" not in stderr, "rejected note or label mutation became visible")
        require(b"rack-live: no notes" in stderr and b"None" in stderr, f"later note/label getters did not show unchanged state: {stderr[-1800:]!r}")
        require(b"observation watch on" in stderr, f"watch enable outcome was not delivered: {stderr[-1800:]!r}")
        canonical.assert_midi_only(result.stdout, nonempty=False)
        print(f"rejected commands: exit=0; q stayed 0.375 through invalid set/load/save then reached 0.5; missing save absent; note/label text absent; stdout empty; unique missing root={missing_root}", flush=True)
    finally:
        if missing_root.exists():
            missing_root.rmdir()


def run_foreground_no_result_host(*, combined_output: bool = False) -> None:
    master, slave = pty.openpty()
    baseline = termios.tcgetattr(master)
    original_flags = fcntl.fcntl(slave, fcntl.F_GETFL)
    process = None
    host_pid = os.getpid()
    try:
        os.setsid()
        fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
        host_sid, host_pgid = os.getsid(0), os.getpgrp()
        foreground = os.tcgetpgrp(master)
        # Fill the slave's output queue before product startup; restore the
        # inherited open-file description to blocking before Popen.
        fcntl.fcntl(slave, fcntl.F_SETFL, original_flags | os.O_NONBLOCK)
        fill = bytearray()
        while True:
            try:
                written = os.write(slave, b"H" * 4096)
                fill.extend(b"H" * written)
            except BlockingIOError:
                break
        require(len(fill) > 0, "fixture could not prefill the terminal before spawn")
        fcntl.fcntl(slave, fcntl.F_SETFL, original_flags)
        os.set_blocking(slave, True)
        stdout_reader = stdout_writer = None
        stdout_prefill = bytearray()
        if combined_output:
            stdout_reader, stdout_writer = os.pipe()
            os.set_blocking(stdout_writer, False)
            stdout_chunk = b"TRACE_PREFILL\n" * 512
            while True:
                try:
                    written = os.write(stdout_writer, stdout_chunk)
                    stdout_prefill.extend(stdout_chunk[:written])
                except BlockingIOError:
                    break
            require(bool(stdout_prefill), "fixture could not prefill stdout before product spawn")
            os.set_blocking(stdout_writer, True)
        signal.signal(signal.SIGHUP, signal.SIG_IGN)
        trigger = time.monotonic()
        process = subprocess.Popen(
            [str(BINARY), "--patch", str(PATCH)], stdin=slave,
            stdout=stdout_writer if combined_output else subprocess.PIPE, stderr=slave,
            env=canonical.base_env(OXURACK_RACK_LIVE_TEST_POST_REAP_MS="150"), close_fds=True,
        )
        if stdout_writer is not None:
            os.close(stdout_writer)
            stdout_writer = None
        rack_sid, rack_pgid = os.getsid(process.pid), os.getpgid(process.pid)
        require(rack_sid == host_sid and rack_pgid == foreground == host_pgid, "rack escaped the foreground host session/group")
        require(fcntl.fcntl(slave, fcntl.F_GETFL) & os.O_NONBLOCK == 0, "product inherited a nonblocking terminal descriptor")
        helper_deadline = min(trigger + 2.0, time.monotonic() + 2.0)
        children_now: list[tuple[int, str]] = []
        workers: dict[str, int] = {}
        while time.monotonic() < helper_deadline and process.poll() is None:
            children_now = children(process.pid)
            workers = worker_pids(process.pid)
            if set(workers) == {"editor", "trace"}:
                break
            time.sleep(0.01)
        require(set(workers) == {"editor", "trace"}, f"expected actual editor and trace workers under rack; host/rack={host_pid}/{process.pid}; rack_status={process.poll()} elapsed_ms={(time.monotonic()-trigger)*1000:.1f}; children={children_now}")
        worker_ids = list(workers.values())
        prefill_hash = hashlib.sha256(fill).hexdigest()
        deadline = trigger + 4.0
        parent_live_witness = None
        while process.poll() is None and time.monotonic() < deadline:
            if parent_live_witness is None:
                parent_live_witness = live_parent_termios_witness(
                    process, master, baseline, worker_ids
                )
            time.sleep(0.01)
        alive_ms = (time.monotonic() - trigger) * 1000
        require(process.poll() is not None, f"rack remained alive after {alive_ms:.1f}ms with no result debt")
        rack_status = process.returncode
        workers_remaining = present_pids(worker_ids)
        final_termios = termios.tcgetattr(master)
        final_termios_equal = final_termios == baseline
        require(rack_status == 1, f"renderer loss should use bounded recovery exit1, got {rack_status}")
        require(alive_ms <= 4_000, f"renderer loss exceeded its actual four-second bound: {alive_ms:.1f}ms")
        require(not workers_remaining, f"editor/trace helper PIDs remained after rack recovery: {workers_remaining}")
        require(parent_live_witness is not None and parent_live_witness["termios_equal"], "did not observe helper reap and full termios restoration while rack parent remained live")
        require(final_termios_equal, "final full termios state did not restore")
        print(f"renderer no-result stall: host/rack/editor/trace={host_pid}/{process.pid}/{workers['editor']}/{workers['trace']}; session/group/foreground={host_sid}/{host_pgid}/{foreground}; prefill_bytes={len(fill)} sha256={prefill_hash}; no command/result debt; unread master; inherited blocking flags; rack actual wait status={rack_status} after {alive_ms:.1f}ms; editor+trace PID absence after reap={not workers_remaining}; rack-live states={parent_live_witness['rack_state_before']}/{parent_live_witness['rack_state_after']}; full parent-live termios baseline/during={parent_live_witness['termios_baseline']!r}/{parent_live_witness['termios_during']!r}; final full termios={final_termios!r}; equality={final_termios_equal}; no watchdog/parent signal", flush=True)
        # The diagnostic drain occurs only after actual rack reap.
        if process.stdout is not None:
            os.set_blocking(process.stdout.fileno(), False)
            diagnostic = bytearray()
            while True:
                try:
                    part = os.read(process.stdout.fileno(), 65_536)
                except BlockingIOError:
                    break
                if not part:
                    break
                diagnostic.extend(part)
            require(not diagnostic, f"idle no-result recovery wrote stdout bytes: {bytes(diagnostic[:128])!r}")
        if combined_output:
            assert stdout_reader is not None
            os.set_blocking(stdout_reader, False)
            actual_stdout = bytearray()
            while True:
                try:
                    part = os.read(stdout_reader, 65_536)
                except BlockingIOError:
                    break
                if not part:
                    break
                actual_stdout.extend(part)
            os.set_blocking(master, False)
            actual_terminal = bytearray()
            while True:
                try:
                    part = os.read(master, 65_536)
                except BlockingIOError:
                    break
                if not part:
                    break
                actual_terminal.extend(part)
            require(actual_stdout.startswith(stdout_prefill), "stdout did not retain its known held prefill through actual rack exit")
            require(actual_terminal.startswith(fill), "terminal did not retain its known held prefill through actual rack exit")
            print(f"combined held stdout+stderr: stdout prefill={len(stdout_prefill)} sha256={hashlib.sha256(stdout_prefill).hexdigest()}; PTY prefill={len(fill)} sha256={prefill_hash}; neither read before rack exit; post-exit prefix verified; editor/trace PIDs={workers['editor']}/{workers['trace']}", flush=True)
    except BaseException as error:
        print(f"foreground no-result fixture failed: {type(error).__name__}: {error}; host/rack={host_pid}/{process.pid if process else None}; rack_status={process.poll() if process else None}", file=sys.stderr, flush=True)
        if process is not None and process.poll() is None:
            try:
                os.kill(process.pid, signal.SIGINT)
                process.wait(timeout=0.75)
            except (ProcessLookupError, subprocess.TimeoutExpired):
                try:
                    os.kill(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                try:
                    process.wait(timeout=0.75)
                except subprocess.TimeoutExpired:
                    print(f"harness cleanup could not reap rack pid={process.pid} after SIGKILL", file=sys.stderr, flush=True)
        raise
    finally:
        if process is not None and process.stdout is not None:
            process.stdout.close()
        if "stdout_reader" in locals() and stdout_reader is not None:
            os.close(stdout_reader)
        if "stdout_writer" in locals() and stdout_writer is not None:
            os.close(stdout_writer)
        os.close(slave)
        os.close(master)


def run_foreground_no_result_stall() -> None:
    result = subprocess.run(
        [sys.executable, str(pathlib.Path(__file__).resolve()), "--no-result-host"],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=7.0, check=False,
        env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
    )
    sys.stdout.buffer.write(result.stdout)
    sys.stderr.buffer.write(result.stderr)
    require(result.returncode == 0, f"separate foreground host failed with {result.returncode}; stdout={result.stdout[-1000:]!r}; stderr={result.stderr[-1500:]!r}")


def run_foreground_combined_output() -> None:
    result = subprocess.run(
        [sys.executable, str(pathlib.Path(__file__).resolve()), "--combined-output-run"],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=7.0, check=False,
        env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
    )
    sys.stdout.buffer.write(result.stdout)
    sys.stderr.buffer.write(result.stderr)
    require(result.returncode == 0, f"combined-output host failed {result.returncode}; stderr={result.stderr[-1800:]!r}")


def run_actual_worker_death(kind: str) -> None:
    run = trace_cases.TraceRun()
    try:
        run.set_fast_clock_and_play(drain_stdout=True)
        editor = next(pid for pid, _, command in run.children if "--editor-worker" in command)
        trace = next(pid for pid, _, command in run.children if "--trace-worker" in command)
        victim = editor if kind == "editor" else trace
        before = time.monotonic()
        os.kill(victim, signal.SIGKILL)
        run.shutdown_started = time.monotonic()
        witness = run.await_parent_live_cleanup()
        deadline = time.monotonic() + WATCHDOG
        while run.process.poll() is None and time.monotonic() < deadline:
            run.pump(0.02, drain_stdout=True)
        require(run.process.poll() is not None, f"rack did not exit after actual {kind} worker death")
        run.process.wait(timeout=0.1)
        live = {pid for pid, _, _ in canonical.process_rows()}
        missing = [pid for pid in (editor, trace) if pid in live]
        require(not missing, f"actual worker PID(s) remained after rack exit: {missing}")
        require(run.process.returncode == 1, f"actual {kind} worker death should preserve nonzero exit1, got {run.process.returncode}")
        require(termios.tcgetattr(run.master) == run.baseline, "full terminal state was not restored after worker death")
        print(f"actual {kind} worker death: host/rack/editor/trace={run.process.pid}/{run.rack_pid}/{editor}/{trace}; killed only {kind} PID={victim}; rack exit={run.process.returncode}; helper PIDs absent after reap; full termios restored; rack-parent-live witness={witness}; elapsed_ms={(time.monotonic()-before)*1000:.1f}; no direct rack signal/watchdog", flush=True)
    finally:
        run.close()


def run_public_pipe_closed_stderr() -> None:
    process = subprocess.Popen(
        [str(BINARY), "--patch", str(PATCH)],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        env=canonical.base_env(), close_fds=True,
    )
    assert process.stdin is not None and process.stdout is not None and process.stderr is not None
    stdout_fd, stderr_fd = process.stdout.fileno(), process.stderr.fileno()
    os.set_blocking(stdout_fd, False)
    os.set_blocking(stderr_fd, False)
    stdout = bytearray()
    stderr = bytearray()

    def pump(timeout: float, *, read_stderr: bool) -> None:
        fds = [stdout_fd] + ([stderr_fd] if read_stderr else [])
        ready, _, _ = select.select(fds, [], [], timeout)
        for fd in ready:
            try:
                chunk = os.read(fd, 65_536)
            except BlockingIOError:
                continue
            if chunk:
                (stdout if fd == stdout_fd else stderr).extend(chunk)

    try:
        deadline = time.monotonic() + WATCHDOG
        while b"paused at sample 0" not in stderr and time.monotonic() < deadline:
            pump(0.02, read_stderr=True)
            require(process.poll() is None, f"pipe rack exited before startup notice: {process.returncode}")
        require(b"paused at sample 0" in stderr, "initial public startup notice was not read")
        process.stdin.write(b"get tm_main inversion_probability\n")
        process.stdin.flush()
        deadline = time.monotonic() + WATCHDOG
        while b"inversion_probability=0.25" not in stderr and time.monotonic() < deadline:
            pump(0.02, read_stderr=True)
            require(process.poll() is None, f"pipe rack exited before initial getter: {process.returncode}")
        require(b"inversion_probability=0.25" in stderr, "initial public getter was not delivered")
        rows = canonical.process_rows()
        children_now = [(pid, command) for pid, ppid, command in rows if ppid == process.pid]
        editor = next((pid, command) for pid, command in children_now if "--editor-worker" in command)
        trace = next((pid, command) for pid, command in children_now if "--trace-worker" in command)
        editor_pid, editor_command = editor
        trace_pid, trace_command = trace
        editor_dir = pathlib.Path(re.search(r"--editor-worker\s+(\S+)", editor_command).group(1))
        trace_dir = pathlib.Path(re.search(r"--trace-worker\s+(\S+)", trace_command).group(1))
        process.stderr.close()
        process.stdin.write(b"status\n")
        process.stdin.flush()
        exit_deadline = time.monotonic() + 4.0
        while process.poll() is None and time.monotonic() < exit_deadline:
            pump(0.02, read_stderr=False)
        require(process.poll() is not None, "public rack did not fail/recover after the stderr reader closed")
        process.wait(timeout=0.1)
        require(process.returncode == 1, f"closed-stderr public route expected nonzero exit1, got {process.returncode}")
        live_pids = {pid for pid, _, _ in canonical.process_rows()}
        require(editor_pid not in live_pids and trace_pid not in live_pids, "editor or trace worker remained after closed-stderr rack reap")
        require(not editor_dir.exists() and not trace_dir.exists(), "owned editor/trace IPC paths remained after rack reap")
        canonical.assert_midi_only(bytes(stdout), nonempty=False)
        print(f"public pipe closed stderr: rack/editor/trace={process.pid}/{editor_pid}/{trace_pid}; initial getter observed; stderr reader closed before status; stdin remained open through rack exit; stdout reader active and empty; exit=1; both worker PIDs absent; owned paths absent; no human error text inferred", flush=True)
    finally:
        if process.poll() is None:
            process.kill()
            process.wait(timeout=1)
        process.stdin.close()
        process.stdout.close()
        if not process.stderr.closed:
            process.stderr.close()


def run_foreground_partial_raw_interrupt_host() -> None:
    master, slave = pty.openpty()
    baseline = termios.tcgetattr(master)
    slave_path = os.ttyname(slave)
    os.setsid()
    fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
    host_pid, host_sid, host_pgid = os.getpid(), os.getsid(0), os.getpgrp()
    foreground = os.tcgetpgrp(master)
    signal.signal(signal.SIGHUP, signal.SIG_IGN)
    process = subprocess.Popen(
        [str(BINARY), "--patch", str(PATCH)], stdin=slave,
        stdout=subprocess.PIPE, stderr=slave,
        env=canonical.base_env(OXURACK_RACK_LIVE_TEST_POST_REAP_MS="150"),
        close_fds=True,
    )
    os.set_blocking(master, False)
    assert process.stdout is not None
    os.set_blocking(process.stdout.fileno(), False)
    terminal = bytearray()
    trace = bytearray()

    def pump(timeout: float = 0.02) -> None:
        ready, _, _ = select.select([master, process.stdout], [], [], timeout)
        for source in ready:
            try:
                part = os.read(source.fileno() if source is process.stdout else master, 65_536)
            except BlockingIOError:
                continue
            if part:
                (trace if source is process.stdout else terminal).extend(part)

    def wait_terminal(needle: bytes, timeout: float = WATCHDOG) -> None:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            pump()
            if needle in terminal:
                return
            if process.poll() is not None:
                break
        raise AssertionError(f"terminal did not reach {needle!r}; rack={process.pid} status={process.poll()} tail={bytes(terminal[-1200:])!r}")

    def wait_prompt_after(start: int, timeout: float = WATCHDOG) -> None:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            pump()
            visible = canonical.ANSI.sub(b"", bytes(terminal)).replace(b"\x1b7", b"").replace(b"\x1b8", b"")
            if visible.find(b"[ready]> ", start) >= 0 and visible.endswith(b"[ready]> "):
                return
            if process.poll() is not None:
                break
        raise AssertionError(f"terminal did not return to ready prompt; rack={process.pid} status={process.poll()} tail={bytes(terminal[-1200:])!r}")

    helper_pid = None
    pressure_started = None
    try:
        require(os.getsid(process.pid) == host_sid and os.getpgid(process.pid) == foreground == host_pgid, "rack did not remain in the separate foreground host")
        wait_terminal(b"[ready]> ")
        workers = worker_pids(process.pid)
        require(set(workers) == {"editor", "trace"}, f"expected actual editor and trace workers, found {workers}")
        worker_ids = list(workers.values())
        start = len(canonical.ANSI.sub(b"", bytes(terminal)))
        os.write(master, b"get tm_main inversion_probability\r")
        wait_terminal(b"0.25")
        wait_prompt_after(start)
        start = len(canonical.ANSI.sub(b"", bytes(terminal)))
        os.write(master, b"watch on\r")
        wait_terminal(b"observation watch on")
        wait_prompt_after(start)
        require(process.poll() is None, "rack exited before the watch ACK/result completed")
        os.write(master, b"set tm_main inversion_probability 0.9")
        wait_terminal(b"0.9")
        require(b"= 0.9" not in terminal, "partial set line was submitted before pressure")
        # This is a fresh open file description for the harness only. Never
        # change the blocking mode on the inherited product descriptor.
        harness_slave = os.open(slave_path, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
        fill = bytearray()
        while True:
            try:
                block = b"F" * 4096
                written = os.write(harness_slave, block)
                fill.extend(block[:written])
            except BlockingIOError:
                break
        require(len(fill) > 0, "could not establish the independently opened slave output pressure")
        original_product_flags_blocking = fcntl.fcntl(slave, fcntl.F_GETFL) & os.O_NONBLOCK == 0
        require(original_product_flags_blocking, "product-inherited slave descriptor stopped being blocking")
        os.close(harness_slave)
        pressure_started = time.monotonic()
        os.write(master, b"x")
        os.write(master, b"\x03")
        deadline = pressure_started + 4.0
        parent_live_witness = None
        while process.poll() is None and time.monotonic() < deadline:
            if parent_live_witness is None:
                parent_live_witness = live_parent_termios_witness(
                    process, master, baseline, worker_ids
                )
            time.sleep(0.01)
        elapsed_ms = (time.monotonic() - pressure_started) * 1000
        require(process.poll() is not None, f"raw interrupt under held output did not recover within 4s: elapsed={elapsed_ms:.1f}ms")
        require(process.returncode == 1, f"held-output raw interrupt expected forced recovery exit1, got {process.returncode}")
        workers_remaining = present_pids(worker_ids)
        require(not workers_remaining, f"editor/trace helper PIDs remained after raw-interrupt recovery: {workers_remaining}")
        require(parent_live_witness is not None and parent_live_witness["termios_equal"], "no full termios restoration witness while rack parent was still live")
        final_termios = termios.tcgetattr(master)
        final_termios_equal = final_termios == baseline
        require(final_termios_equal, "full termios state differed after rack exit")
        require(not trace, f"idle raw-interrupt scenario emitted stdout bytes: {bytes(trace[:128])!r}")
        require(elapsed_ms <= 4_000, f"raw-byte recovery exceeded its actual four-second bound: {elapsed_ms:.1f}ms")
        print(f"partial/raw-byte recovery: host/rack/editor/trace={host_pid}/{process.pid}/{workers['editor']}/{workers['trace']}; session/group/foreground={host_sid}/{host_pgid}/{foreground}; getter and watch result observed; unsubmitted set partial; independent slave prefill={len(fill)} sha256={hashlib.sha256(fill).hexdigest()}; product descriptor remained blocking={original_product_flags_blocking}; sent x then raw03 (receipt not asserted); master held unread; actual rack wait status={process.returncode} at {elapsed_ms:.1f}ms; editor+trace PID absence after reap={not workers_remaining}; full termios baseline={baseline!r}; rack-live states={parent_live_witness['rack_state_before']}/{parent_live_witness['rack_state_after']}; full parent-live termios={parent_live_witness['termios_during']!r}; final full termios={final_termios!r}; final equality={final_termios_equal}; no watchdog/parent signal", flush=True)
    finally:
        if process.poll() is None:
            try:
                os.kill(process.pid, signal.SIGINT)
                process.wait(timeout=0.75)
            except (ProcessLookupError, subprocess.TimeoutExpired):
                try:
                    os.kill(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                try:
                    process.wait(timeout=0.75)
                except subprocess.TimeoutExpired:
                    pass
        process.stdout.close()
        os.close(slave)
        os.close(master)


def run_foreground_partial_raw_interrupt() -> None:
    result = subprocess.run(
        [sys.executable, str(pathlib.Path(__file__).resolve()), "--partial-raw-run"],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=9.0, check=False,
        env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
    )
    sys.stdout.buffer.write(result.stdout)
    sys.stderr.buffer.write(result.stderr)
    require(result.returncode == 0, f"partial/raw foreground host failed {result.returncode}; stdout={result.stdout[-1200:]!r}; stderr={result.stderr[-1800:]!r}")


def run_positive_foreground_save() -> None:
    with tempfile.TemporaryDirectory(prefix="oxurack-shutdown-positive-") as directory:
        saved_patch = pathlib.Path(directory) / "session.ron"
        run = canonical.PtyRun(OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE="300")
        try:
            run.wait_prompt()
            for command, expected in (
                (b"set clock_main bpm 1000\r", b"1000"),
                (b"set clock_main ppqn 30\r", b"30"),
                (b"watch on\r", b"observation watch on"),
                (b"play\r", b"playing from sample"),
            ):
                run.send(command)
                run.wait_for(expected)
                run.wait_prompt()
            partial_start = len(run.terminal)
            run.send(b"sta")
            canonical.wait_visible_suffix(run, b"sta", start=partial_start)
            run.wait_for(b"change=Core(ParameterChanged", start=partial_start)
            canonical.wait_visible_suffix(run, b"sta", start=partial_start)
            partial_visible = canonical.ANSI.sub(b"", bytes(run.terminal[partial_start:]))
            require(partial_visible.endswith(b"sta"), "watch redraw did not preserve the incomplete status line")
            status_start = len(run.terminal)
            run.send(b"tus\r")
            run.wait_for(b"patch=", start=status_start)
            run.wait_for(b"inversion_probability=0.5", start=status_start)
            run.wait_prompt()
            samples: list[int] = []
            for _ in range(2):
                run.send(b"status\r")
                start = len(run.terminal)
                run.wait_for(b"sample=", start=start)
                match = re.search(rb"sample=(\d+)", run.terminal[start:])
                require(match is not None, "status omitted its sample witness")
                samples.append(int(match.group(1)))
                run.wait_prompt()
            require(samples[1] > samples[0], f"sample witnesses did not increase: {samples}")
            run.send(b'note add ("foundation witness", Some("Duncan"))\r')
            run.wait_for(b"note added")
            run.wait_prompt()
            run.send(f"pause\rsave {saved_patch}\r".encode())
            run.wait_for(b"saved")
            run.wait_prompt()
            require(saved_patch.is_file(), "foreground save did not create the expected patch")
            run.send(b"quit\r")
            code, terminal, trace = run.finish()
            require(code == 0, f"foreground workflow quit exited {code}: {terminal[-1600:]!r}")
            canonical.assert_midi_only(trace, nonempty=True)
            replay = canonical.launch_pipe(b"get clock_main bpm\nget tm_main inversion_probability\nnote list\nstatus\n", patch=saved_patch)
            require(replay.returncode == 0, f"fresh saved-patch process exited {replay.returncode}: {replay.stderr[-1600:]!r}")
            require(not replay.stdout, f"fresh saved-patch process wrote unexpected stdout: {replay.stdout[-1600:]!r}")
            canonical.assert_midi_only(replay.stdout, nonempty=False)
            require(b"clock_main.bpm=1000" in replay.stderr and b"inversion_probability=0.5" in replay.stderr and b"foundation witness" in replay.stderr and b"Duncan" in replay.stderr, "fresh process omitted saved clock/q/note data")
            require(b"sample=0" in replay.stderr, f"fresh process did not restart from sample zero: {replay.stderr[-1800:]!r}")
            print(f"foreground play/watch/partial-redraw/save/fresh/quit: watch redraw preserved partial 'sta'; fresh status q=0.5; increasing sample witnesses={samples}; strict MIDI rows={trace.count(bytes([10]))}; fresh getters/note/status exit=0 sample=0; save={saved_patch}", flush=True)
        finally:
            run.close()


def main() -> int:
    if sys.argv[1:] == ["--no-result-host"]:
        run_foreground_no_result_host()
        return 0
    if sys.argv[1:] == ["--combined-output-run"]:
        run_foreground_no_result_host(combined_output=True)
        return 0
    if sys.argv[1:] == ["--combined-output-host"]:
        run_foreground_combined_output()
        return 0
    if sys.argv[1:] == ["--partial-raw-run"]:
        run_foreground_partial_raw_interrupt_host()
        return 0
    if sys.argv[1:] == ["--partial-raw-host"]:
        run_foreground_partial_raw_interrupt()
        return 0
    run_rejected_commands()
    run_foreground_no_result_stall()
    run_foreground_combined_output()
    run_foreground_partial_raw_interrupt()
    run_actual_worker_death("editor")
    run_actual_worker_death("trace")
    run_public_pipe_closed_stderr()
    run_positive_foreground_save()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
