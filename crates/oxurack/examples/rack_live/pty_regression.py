#!/usr/bin/env python3
"""Finite public-entrypoint regressions for rack-live's supervised editor."""

from __future__ import annotations

import fcntl
import array
import os
import pathlib
import pty
import re
import select
import signal
import subprocess
import tempfile
import termios
import time


ROOT = pathlib.Path(__file__).resolve().parents[4]
BINARY = ROOT / "target/debug/examples/rack-live"
PATCH = ROOT / "crates/oxurack/examples/patches/turing-machine-lfo.ron"
MIDI_TRACE = re.compile(rb"(?:[0-9]+\|[0-9A-Fa-f]{2}(?: [0-9A-Fa-f]{2}){2}\n)*")
ANSI = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]")
WATCHDOG = 8.0


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def base_env(**extra: str) -> dict[str, str]:
    env = os.environ.copy()
    env["TERM"] = "xterm-256color"
    for name in ("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE", "OXURACK_RACK_LIVE_TEST_POST_REAP_MS"):
        env.pop(name, None)
    env.update(extra)
    return env


def launch_pipe(data: bytes, *, patch: pathlib.Path = PATCH, **extra: str) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        [str(BINARY), "--patch", str(patch)],
        input=data,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=base_env(**extra),
        timeout=WATCHDOG,
        check=False,
    )


class PtyRun:
    def __init__(self, **extra: str) -> None:
        self.master, slave = pty.openpty()
        self.baseline = termios.tcgetattr(self.master)

        def attach_controlling_terminal() -> None:
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        self.process = subprocess.Popen(
            [str(BINARY), "--patch", str(PATCH)],
            stdin=slave,
            stdout=subprocess.PIPE,
            stderr=slave,
            env=base_env(**extra),
            close_fds=True,
            preexec_fn=attach_controlling_terminal,
        )
        os.close(slave)
        os.set_blocking(self.master, False)
        assert self.process.stdout is not None
        os.set_blocking(self.process.stdout.fileno(), False)
        self.terminal = bytearray()
        self.trace = bytearray()

    def pump(self, timeout: float = 0.05) -> None:
        ready, _, _ = select.select([self.master, self.process.stdout], [], [], timeout)
        for source in ready:
            try:
                chunk = os.read(source.fileno() if source is self.process.stdout else self.master, 65_536)
            except BlockingIOError:
                continue
            if not chunk:
                continue
            if source is self.process.stdout:
                self.trace.extend(chunk)
            else:
                self.terminal.extend(chunk)
    def wait_for(self, needle: bytes, timeout: float = WATCHDOG, start: int = 0) -> None:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            self.pump(0.025)
            if self.terminal.find(needle, start) >= 0:
                return
            if self.process.poll() is not None:
                break
        raise AssertionError(f"output {needle!r} did not arrive: exited={self.process.poll()} terminal_tail={bytes(self.terminal[-1200:])!r}")

    def wait_prompt(self, timeout: float = WATCHDOG) -> None:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            self.pump(0.025)
            visible = ANSI.sub(b"", self.terminal)
            if visible.endswith(b"> "):
                return
            if self.process.poll() is not None:
                break
        raise AssertionError(f"terminal did not return to an empty prompt: exited={self.process.poll()} terminal_tail={bytes(self.terminal[-1200:])!r}")

    def send(self, value: bytes) -> None:
        os.write(self.master, value)

    def finish(self, timeout: float = WATCHDOG) -> tuple[int, bytes, bytes]:
        deadline = time.monotonic() + timeout
        while self.process.poll() is None and time.monotonic() < deadline:
            self.pump(0.025)
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait(timeout=1)
            raise AssertionError(f"PTY child timed out; terminal_tail={bytes(self.terminal[-1200:])!r}")
        self.pump(0.05)
        return self.process.returncode, bytes(self.terminal), bytes(self.trace)

    def close(self) -> None:
        if self.process.poll() is None:
            try:
                os.killpg(self.process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            except PermissionError:
                for pid, ppid, command in process_rows():
                    if ppid == self.process.pid and "--editor-worker" in command:
                        try:
                            os.kill(pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                self.process.kill()
            try:
                self.process.wait(timeout=1)
            except subprocess.TimeoutExpired:
                pass
        os.close(self.master)


def assert_midi_only(trace: bytes, *, nonempty: bool) -> int:
    require(MIDI_TRACE.fullmatch(trace) is not None, f"parent stdout contained non-MIDI bytes or an incomplete row: {trace[:256]!r}")
    rows = trace.count(b"\n")
    require(bool(rows) == nonempty, f"expected nonempty={nonempty} MIDI trace, got {rows} rows")
    return rows


def run_pipe_cases() -> None:
    final_line = launch_pipe(b"status")
    require(final_line.returncode == 0, f"unterminated final pipe line exited {final_line.returncode}: {final_line.stderr[-1000:]!r}")
    require(b"patch=" in final_line.stderr, "valid unterminated final pipe line was not delivered")
    assert_midi_only(final_line.stdout, nonempty=False)

    long_lines = b"\n".join([b"x" * 8192] * 12) + b"\n"
    large_eof = launch_pipe(long_lines)
    require(large_eof.returncode == 0, f"large ordered pipe EOF exited {large_eof.returncode}: {large_eof.stderr[-1000:]!r}")
    require(large_eof.stderr.count(b"unknown command") == 12, f"expected all 12 maximum lines across the 64 KiB pump, saw {large_eof.stderr.count(b'unknown command')} outcomes")
    assert_midi_only(large_eof.stdout, nonempty=False)
    print("pipe EOF: final unterminated status delivered; 12/12 ordered 8192-byte requests completed across the 64 KiB pump; stdout empty")


def run_note_save_fresh_load() -> None:
    with tempfile.TemporaryDirectory(prefix="oxurack-live-cli-") as directory:
        saved_patch = pathlib.Path(directory) / "saved.ron"
        commands = (
            "set tm_main inversion_probability 0.75\n"
            'note add ("interactive note", Some("Duncan"))\n'
            f"save {saved_patch}\n"
        ).encode()
        saved = launch_pipe(commands)
        require(saved.returncode == 0, f"interactive set/note/save exited {saved.returncode}: {saved.stderr[-1200:]!r}")
        require(saved_patch.is_file(), "public rack-live save command did not create its patch")
        require(b"inversion_probability" in saved.stderr and b"0.75" in saved.stderr, "public set result was not delivered")
        require(b"note added" in saved.stderr and b"saved" in saved.stderr, "public note/save results were not delivered")
        assert_midi_only(saved.stdout, nonempty=False)

        replayed = launch_pipe(b"get tm_main inversion_probability\nnote list\n", patch=saved_patch)
        require(replayed.returncode == 0, f"fresh-process load of saved interactive patch exited {replayed.returncode}: {replayed.stderr[-1200:]!r}")
        require(b"inversion_probability=0.75" in replayed.stderr, "fresh process did not recover the saved parameter")
        require(b"interactive note" in replayed.stderr and b"Duncan" in replayed.stderr, "fresh process did not recover the saved authored note")
        assert_midi_only(replayed.stdout, nonempty=False)
    print("pipe persistence: public set + authored note + save, then fresh process get + note list; exit=0; stdout empty")


def run_ordinary_tty_and_completion() -> None:
    run = PtyRun()
    try:
        run.wait_prompt()
        run.send(b"help\r")
        run.wait_for(b"help | play")
        run.wait_prompt()
        completion_start = len(run.terminal)
        run.send(b"get tm_main inv")
        run.send(b"\t")
        run.wait_for(b"INVERSION_PROBABILITY", start=completion_start)
        run.send(b"\r")
        run.send(b"\r")
        run.wait_for(b"0.25", start=completion_start)
        run.wait_prompt()
        run.send(b"quit\r")
        code, terminal, trace = run.finish()
        require(code == 0, f"ordinary PTY quit exited {code}: {terminal[-1500:]!r}")
        assert_midi_only(trace, nonempty=False)
        require(b"rack-live: command completed" in terminal, "quit result did not reach the TTY sink")
        print("TTY: valid `get tm_main inversion_probability` completed via owned module/parameter menu; protected getter and quit reached terminal; exit=0; stdout empty")
    finally:
        run.close()


def process_rows() -> list[tuple[int, int, str]]:
    result = subprocess.run(["ps", "-axo", "pid=,ppid=,command="], stdout=subprocess.PIPE, check=True, text=True)
    rows = []
    for line in result.stdout.splitlines():
        fields = line.strip().split(None, 2)
        if len(fields) == 3:
            rows.append((int(fields[0]), int(fields[1]), fields[2]))
    return rows


def queued_tty_bytes(fd: int) -> int:
    value = array.array("i", [0])
    fcntl.ioctl(fd, termios.TIOCOUTQ, value, True)
    return value[0]


def run_reap_restore_witness() -> None:
    run = PtyRun(OXURACK_RACK_LIVE_TEST_POST_REAP_MS="150")
    try:
        run.wait_prompt()
        parent_pid = run.process.pid
        children = [pid for pid, ppid, command in process_rows() if ppid == parent_pid and "--editor-worker" in command]
        require(len(children) == 1, f"expected one actual helper child under parent {parent_pid}, found {children}")
        child_pid = children[0]
        run.send(b"quit\r")
        deadline = time.monotonic() + WATCHDOG
        socket_paths = list(pathlib.Path(tempfile.gettempdir()).glob(f"oxurack-ui-{parent_pid}-*"))
        require(bool(socket_paths), "supervisor private directory was not observable while helper was alive")
        directory = socket_paths[0]
        while directory.exists() and time.monotonic() < deadline:
            run.pump(0.005)
        require(not directory.exists(), "owned directory remained after helper exit/restore cleanup")
        reap_observed_at = time.monotonic()
        require(run.process.poll() is None, "parent had exited before the post-reap witness could be sampled")
        remaining = [pid for pid, _, _ in process_rows()]
        require(child_pid not in remaining, f"helper PID {child_pid} remained after owned directory cleanup")
        restored = termios.tcgetattr(run.master)
        require(restored == run.baseline, "full master termios state was not restored while rack-live parent remained alive")
        parent_alive = run.process.poll() is None
        require(parent_alive, "parent did not remain alive after helper reap and termios restoration")
        while run.process.poll() is None and time.monotonic() - reap_observed_at < 1.0:
            run.pump(0.005)
        parent_linger_ms = (time.monotonic() - reap_observed_at) * 1000
        require(parent_linger_ms >= 80, f"parent-live post-reap witness was too short: {parent_linger_ms:.1f}ms")
        code, terminal, trace = run.finish()
        require(code == 0, f"post-reap ordinary quit exited {code}: {terminal[-1200:]!r}")
        assert_midi_only(trace, nonempty=False)
        print(f"cleanup witness: helper pid={child_pid} absent after reap; parent pid={parent_pid} alive after socket-directory removal; full master termios equality=True; parent linger after cleanup={parent_linger_ms:.1f}ms; exit=0")
    finally:
        run.close()


def run_blocked_frontend_recovery() -> None:
    run = PtyRun()
    try:
        run.wait_prompt()
        parent_pid = run.process.pid
        children = [pid for pid, ppid, command in process_rows() if ppid == parent_pid and "--editor-worker" in command]
        require(len(children) == 1, f"expected one helper before blocked-output case, found {children}")
        child_pid = children[0]
        run.send(b"help\r")
        pressure_deadline = time.monotonic() + 0.5
        while queued_tty_bytes(run.master) < 1024 and time.monotonic() < pressure_deadline:
            time.sleep(0.01)
        queue_full = queued_tty_bytes(run.master)
        time.sleep(0.1)
        queue_stable = queued_tty_bytes(run.master)
        require(queue_full >= 1024 and queue_stable == queue_full, f"PTY output queue did not reach and hold its observed 1024-byte capacity: before={queue_full} after={queue_stable}")
        require(run.process.poll() is None and child_pid in [pid for pid, _, _ in process_rows()], "helper exited before the explicit parent-cancel stimulus")
        # This is parent cancellation while the helper's inherited stderr PTY
        # stays unread and its output queue is demonstrably full. The signal goes
        # only to the parent; it is not a terminal Ctrl-C key event.
        time.sleep(0.8)
        os.kill(parent_pid, signal.SIGINT)
        deadline = time.monotonic() + 4.0
        while run.process.poll() is None and time.monotonic() < deadline:
            time.sleep(0.02)
        require(run.process.poll() is not None, "rack-live did not exit within the finite blocked-stderr parent-cancel recovery window")
        code, terminal, trace = run.finish()
        require(code != 0, "blocked editor was reported as graceful success")
        require(child_pid not in [pid for pid, _, _ in process_rows()], f"forced-recovery helper pid {child_pid} remained after parent exit")
        require(termios.tcgetattr(run.master) == run.baseline, "forced editor recovery did not restore the full terminal state")
        assert_midi_only(trace, nonempty=False)
        print(f"blocked stderr + parent cancel: helper pid={child_pid} absent after recovery; parent pid={parent_pid} exit={code} nonzero; PTY TIOCOUTQ remained full at {queue_stable} bytes; full master termios equality=True; no external watchdog or harness drain")
    finally:
        run.close()


def run_partial_eof_and_interrupt() -> None:
    eof = PtyRun()
    try:
        eof.wait_prompt()
        eof.send(b"\x04")
        code, terminal, trace = eof.finish()
        require(code == 0, f"TTY Ctrl-D exited {code}: {terminal[-1200:]!r}")
        require(b"patch=" not in terminal, "empty-buffer TTY Ctrl-D unexpectedly ran a command")
        assert_midi_only(trace, nonempty=False)
        print("TTY EOF: empty-buffer Ctrl-D exited cleanly; stdout empty")
    finally:
        eof.close()

    interrupted = PtyRun()
    try:
        interrupted.wait_prompt()
        interrupted.send(b"set tm_main inversion_probability 0.9")
        interrupted.send(b"\x03")
        code, terminal, trace = interrupted.finish()
        require(code == 0, f"TTY Ctrl-C cleanup exited {code}: {terminal[-1200:]!r}")
        require(b"= 0.9" not in terminal, "TTY Ctrl-C executed an unsubmitted partial mutation")
        assert_midi_only(trace, nonempty=False)
        print("TTY interrupt: Ctrl-C with an unsubmitted set command exited cleanly without mutation; stdout empty")
    finally:
        interrupted.close()


def run_sample_fixture() -> None:
    run = PtyRun(OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE="300")
    try:
        run.wait_prompt()
        run.send(b"watch on\r")
        run.wait_for(b"observation watch on")
        run.wait_prompt()
        run.send(b"play\r")
        run.wait_for(b"playing from sample")
        run.wait_prompt()
        run.send(b"sta")
        deadline = time.monotonic() + WATCHDOG
        while b"sample=300" not in run.terminal and time.monotonic() < deadline:
            run.pump(0.01)
        require(b"sample=300" in run.terminal, "sample-300 actual-handler fixture did not run")
        require(b"change=Core(ParameterChanged" in run.terminal, "sample-300 watch page did not carry the actual ParameterChanged journal record")
        require(b"inversion_probability" in run.terminal and b"0.5" in run.terminal, f"sample-300 actual set handler result did not reach TTY: {bytes(run.terminal[-1800:])!r}")
        journal_end = run.terminal.find(b"change=Core(ParameterChanged")
        journal_end = run.terminal.find(b"\r\n", journal_end)
        run.wait_for(b"sta", start=journal_end + 2)
        redrawn = ANSI.sub(b"", run.terminal[journal_end + 2 :])
        require(b"> sta" in redrawn, f"watch redraw did not repaint the user's partial TTY input: {redrawn[-1200:]!r}")
        run.send(b"tus\r")
        run.wait_for(b"patch=")
        run.wait_prompt()
        require(b"inversion_probability=0.5" in run.terminal, "status after sample 300 did not show the live mutation")
        midi_deadline = time.monotonic() + 4.0
        while not run.trace and time.monotonic() < midi_deadline:
            run.pump(0.01)
        run.send(b"quit\r")
        code, terminal, trace = run.finish()
        require(code == 0, f"sample fixture TTY quit exited {code}: {terminal[-1200:]!r}")
        count = assert_midi_only(trace, nonempty=True)
        require(count > 0, "playing produced no nonempty MIDI rows")
        print(f"sample fixture: watch carried ParameterChanged at sample=300; redraw retained `sta`; completed status showed 0.5; stdout={count} strict MIDI rows; exit=0")
    finally:
        run.close()


def main() -> None:
    require(BINARY.is_file(), f"build rack-live first: {BINARY} is missing")
    run_pipe_cases()
    run_note_save_fresh_load()
    run_ordinary_tty_and_completion()
    run_partial_eof_and_interrupt()
    run_reap_restore_witness()
    run_blocked_frontend_recovery()
    run_sample_fixture()
    print("rack-live supervised editor PTY regressions passed")


if __name__ == "__main__":
    main()
