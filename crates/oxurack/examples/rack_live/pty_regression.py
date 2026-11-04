#!/usr/bin/env python3
"""Finite public-entrypoint regressions for rack-live's supervised editor."""

from __future__ import annotations

import fcntl
import array
import json
import os
import pathlib
import pty
import re
import select
import signal
import socket
import struct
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
            if visible.endswith(b"[ready]> "):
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

    burst = launch_pipe(b"help\nstatus\n" * 32)
    require(burst.returncode == 0, f"single-write 64-line request burst exited {burst.returncode}: {burst.stderr[-1200:]!r}")
    require(burst.stderr.count(b"help | play") == 32, f"expected 32 ordered help outcomes from one 384-byte write, saw {burst.stderr.count(b'help | play')}")
    require(burst.stderr.count(b"patch=") == 32, f"expected 32 ordered status outcomes from one 384-byte write, saw {burst.stderr.count(b'patch=')}")
    assert_midi_only(burst.stdout, nonempty=False)
    print("pipe burst: 64/64 alternating help/status lines from one 384-byte write completed in order; stdout empty")

    final_watch = launch_pipe(b"watch on\nset tm_main inversion_probability 0.75\n")
    require(final_watch.returncode == 0, f"final watch mutation before pipe EOF exited {final_watch.returncode}: {final_watch.stderr[-1200:]!r}")
    require(b"change=Core(ParameterChanged" in final_watch.stderr and b"inversion_probability" in final_watch.stderr and b"0.75" in final_watch.stderr, "final watched parameter mutation was not delivered before pipe EOF cleanup")
    assert_midi_only(final_watch.stdout, nonempty=False)
    print("pipe watch: final parameter mutation reached the child watch sink before EOF cleanup; stdout empty")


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
        socket_paths = list(pathlib.Path("/tmp").glob(f"oxurack-ui-{parent_pid}-*"))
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


def send_frame(stream: socket.socket, message: dict[str, object]) -> None:
    payload = json.dumps(message, separators=(",", ":")).encode()
    stream.sendall(struct.pack(">I", len(payload)) + payload)


class FrameReader:
    def __init__(self, stream: socket.socket) -> None:
        self.stream = stream
        self.stream.setblocking(False)
        self.buffer = bytearray()

    def receive(self, timeout: float = WATCHDOG) -> dict[str, object] | None:
        deadline = time.monotonic() + timeout
        while True:
            if len(self.buffer) >= 4:
                length = struct.unpack(">I", self.buffer[:4])[0]
                require(0 < length <= 131_072, f"controlled peer frame length outside protocol limit: {length}")
                if len(self.buffer) >= 4 + length:
                    payload = bytes(self.buffer[4 : 4 + length])
                    del self.buffer[: 4 + length]
                    value = json.loads(payload)
                    require(isinstance(value, dict), f"controlled peer expected a JSON object, got {value!r}")
                    return value
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return None
            ready, _, _ = select.select([self.stream], [], [], remaining)
            if not ready:
                return None
            try:
                chunk = self.stream.recv(65_536)
            except BlockingIOError:
                continue
            if not chunk:
                raise AssertionError("controlled peer observed helper IPC EOF before the expected frame")
            self.buffer.extend(chunk)

    def require_frame(self, label: str, timeout: float = WATCHDOG) -> dict[str, object]:
        message = self.receive(timeout)
        require(message is not None, f"controlled peer timed out waiting for {label}; buffered={bytes(self.buffer)!r}")
        return message


def wait_visible_suffix(run: PtyRun, suffix: bytes, *, start: int, timeout: float = WATCHDOG) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        run.pump(0.02)
        visible = ANSI.sub(b"", bytes(run.terminal[start:]))
        if visible.endswith(suffix):
            return
        if run.process.poll() is not None:
            break
    raise AssertionError(f"terminal did not reach {suffix!r}: exit={run.process.poll()} tail={bytes(run.terminal[-1000:])!r}")


def require_no_ipc_frame(reader: FrameReader, duration: float, label: str) -> None:
    message = reader.receive(duration)
    require(message is None, f"unexpected helper IPC frame while {label}: {message!r}")
    require(not reader.buffer, f"incomplete helper IPC frame while {label}: {bytes(reader.buffer)!r}")


def require_frame_pumping(reader: FrameReader, run: PtyRun, label: str, timeout: float = WATCHDOG) -> dict[str, object]:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        message = reader.receive(min(0.02, deadline - time.monotonic()))
        run.pump(0)
        if message is not None:
            return message
        if run.process.poll() is not None:
            break
    raise AssertionError(f"timed out waiting for {label} while pumping the PTY; exit={run.process.poll()} buffered={bytes(reader.buffer)!r}")


def run_controlled_full_book_tty() -> None:
    directory = pathlib.Path("/tmp") / f"oxurack-ui-{os.getpid()}-{time.monotonic_ns()}"
    directory.mkdir(mode=0o700)
    data_listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    control_listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    data_listener.bind(str(directory / "d"))
    control_listener.bind(str(directory / "c"))
    data_listener.listen(1)
    control_listener.listen(1)
    data_listener.settimeout(3)
    control_listener.settimeout(3)

    master, slave = pty.openpty()
    baseline = termios.tcgetattr(master)

    def attach_controlling_terminal() -> None:
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    env = base_env()
    env["TERM"] = "dumb"
    process = subprocess.Popen(
        [str(BINARY), "--editor-worker", str(directory), "--editor-mode", "tty"],
        stdin=slave,
        stdout=subprocess.PIPE,
        stderr=slave,
        env=env,
        close_fds=True,
        preexec_fn=attach_controlling_terminal,
    )
    os.close(slave)
    os.set_blocking(master, False)
    assert process.stdout is not None
    os.set_blocking(process.stdout.fileno(), False)
    terminal = bytearray()
    trace = bytearray()
    data = None
    control = None
    data_reader = None
    control_reader = None

    def pump(timeout: float = 0.02) -> None:
        ready, _, _ = select.select([master, process.stdout], [], [], timeout)
        for source in ready:
            try:
                chunk = os.read(source.fileno() if source is process.stdout else master, 65_536)
            except BlockingIOError:
                continue
            if source is process.stdout:
                trace.extend(chunk)
            else:
                terminal.extend(chunk)

    run = PtyRun.__new__(PtyRun)
    run.master = master
    run.process = process
    run.terminal = terminal
    run.trace = trace
    peer_kill_used = False
    cleanup_unreaped = False
    try:
        data, _ = data_listener.accept()
        control, _ = control_listener.accept()
        data_reader = FrameReader(data)
        control_reader = FrameReader(control)
        ready = data_reader.require_frame("Ready")
        hello = control_reader.require_frame("Hello")
        require(ready == {"type": "ready", "version": 1, "process_id": process.pid, "mode": "tty"}, f"unexpected helper Ready: {ready!r}")
        require(hello == {"type": "hello", "version": 1, "process_id": process.pid, "mode": "tty"}, f"unexpected helper Hello: {hello!r}")
        send_frame(control, {"type": "initial_credits", "count": 32})
        wait_visible_suffix(run, b"[ready]> ", start=0)

        for request_id in range(1, 33):
            line = f"get tm_main parameter_{request_id:02d}"
            start = len(terminal)
            os.write(master, line.encode() + b"\r")
            request = data_reader.require_frame(f"Request {request_id}")
            require(request == {"type": "request", "id": request_id, "line": line}, f"request {request_id} did not preserve its ordered ID/payload: {request!r}")
            expected_prompt = b"[busy; edit retained]> " if request_id == 32 else b"[ready]> "
            wait_visible_suffix(run, expected_prompt, start=start)

        start = len(terminal)
        os.write(master, b"status\r")
        wait_visible_suffix(run, b"[busy; edit retained]> status", start=start)
        require_no_ipc_frame(data_reader, 0.15, "the 33rd line was held at full admission")

        send_frame(data, {"type": "protected", "id": 1, "status": "ok", "disposition": "completed", "text": "rack-live: controlled protected result 1"})
        deadline = time.monotonic() + WATCHDOG
        while b"controlled protected result 1" not in ANSI.sub(b"", bytes(terminal)) and time.monotonic() < deadline:
            pump()
        require(b"controlled protected result 1" in ANSI.sub(b"", bytes(terminal)), "protected result 1 did not reach the TTY sink")
        paint_ack = control_reader.require_frame("child PaintAck 1")
        require(paint_ack == {"type": "paint_ack", "id": 1}, f"child did not acknowledge painted result 1: {paint_ack!r}")
        os.write(master, b"\r")
        require_no_ipc_frame(data_reader, 0.15, "child paint ACK alone must not restore parent-owned credit")

        send_frame(control, {"type": "paint_ack", "id": 1})
        start = len(terminal)
        wait_visible_suffix(run, b"[ready]> status", start=start)
        os.write(master, b"\r")
        request33 = data_reader.require_frame("retry Request 33")
        require(request33 == {"type": "request", "id": 33, "line": "status"}, f"retained line did not retry exactly once as request 33: {request33!r}")
        require_no_ipc_frame(data_reader, 0.15, "request 33 was admitted exactly once")

        start = len(terminal)
        os.write(master, b"get tm_main inversion_probability")
        wait_visible_suffix(run, b"[busy; edit retained]> get tm_main inversion_probability", start=start)
        os.write(master, b"\x03")
        cancelled = control_reader.require_frame("raw Ctrl-C Cancel")
        require(cancelled == {"type": "cancel", "reason": "frontend_ctrl_c"}, f"full-book raw Ctrl-C did not send immediate Cancel: {cancelled!r}")
        require_no_ipc_frame(data_reader, 0.15, "full-book Ctrl-C cancelled the partial line before request 34")
        send_frame(control, {"type": "stop_admission"})

        for request_id in range(2, 34):
            send_frame(data, {
                "type": "protected",
                "id": request_id,
                "status": "cancelled_before_execution",
                "disposition": "not_started",
                "text": f"rack-live: controlled cancellation {request_id}",
            })
            ack = require_frame_pumping(control_reader, run, f"child PaintAck {request_id}")
            require(ack == {"type": "paint_ack", "id": request_id}, f"cancelled outcome {request_id} was not painted/ACKed: {ack!r}")
            send_frame(control, {"type": "paint_ack", "id": request_id})

        send_frame(control, {"type": "shutdown"})
        deadline = time.monotonic() + WATCHDOG
        while process.poll() is None and time.monotonic() < deadline:
            pump()
        require(process.poll() is not None, "controlled full-book helper did not exit within its bounded cleanup deadline")
        pump(0.05)
        require(process.returncode == 0, f"controlled full-book helper exited {process.returncode}; terminal_tail={bytes(terminal[-1200:])!r}")
        require(bytes(trace) == b"", f"controlled TTY helper wrote to stdout: {bytes(trace[:256])!r}")
        require(termios.tcgetattr(master) == baseline, "controlled helper did not restore the full master termios state")
        print("controlled TTY helper: 32 ordered requests; busy line 33 retained without ID advance; paint ACK alone did not release credit; parent ACK enabled exactly one retry; full-book Ctrl-C cancelled partial line; 32 remaining outcomes ACKed; helper exit=0; stdout empty; full termios equality=True")
    finally:
        if process.poll() is None:
            peer_kill_used = True
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            try:
                process.wait(timeout=1)
            except subprocess.TimeoutExpired:
                cleanup_unreaped = True
        if data is not None:
            data.close()
        if control is not None:
            control.close()
        data_listener.close()
        control_listener.close()
        if process.poll() is not None:
            (directory / "d").unlink(missing_ok=True)
            (directory / "c").unlink(missing_ok=True)
            directory.rmdir()
        os.close(master)
        if peer_kill_used:
            print(f"controlled TTY helper required external test SIGKILL; actual_reap_status={process.poll()!r}; wait_timeout={cleanup_unreaped}; attempt_failed")


def run_failed_paint_has_no_ack() -> None:
    directory = pathlib.Path("/tmp") / f"oxurack-ui-{os.getpid()}-{time.monotonic_ns()}"
    directory.mkdir(mode=0o700)
    data_listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    control_listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    data_listener.bind(str(directory / "d"))
    control_listener.bind(str(directory / "c"))
    data_listener.listen(1)
    control_listener.listen(1)
    data_listener.settimeout(3)
    control_listener.settimeout(3)

    master, slave = pty.openpty()
    baseline = termios.tcgetattr(master)

    def attach_controlling_terminal() -> None:
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    env = base_env()
    env["TERM"] = "dumb"
    process = subprocess.Popen(
        [str(BINARY), "--editor-worker", str(directory), "--editor-mode", "tty"],
        stdin=slave,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=env,
        close_fds=True,
        preexec_fn=attach_controlling_terminal,
    )
    os.close(slave)
    os.set_blocking(master, False)
    assert process.stdout is not None and process.stderr is not None
    os.set_blocking(process.stdout.fileno(), False)
    os.set_blocking(process.stderr.fileno(), False)
    terminal = bytearray()
    trace = bytearray()
    data = None
    control = None
    stderr_open = True
    external_cleanup = False
    try:
        data, _ = data_listener.accept()
        control, _ = control_listener.accept()
        data_reader = FrameReader(data)
        control_reader = FrameReader(control)
        ready = data_reader.require_frame("Ready")
        hello = control_reader.require_frame("Hello")
        require(ready == {"type": "ready", "version": 1, "process_id": process.pid, "mode": "tty"}, f"unexpected failed-paint Ready: {ready!r}")
        require(hello == {"type": "hello", "version": 1, "process_id": process.pid, "mode": "tty"}, f"unexpected failed-paint Hello: {hello!r}")
        send_frame(control, {"type": "initial_credits", "count": 32})

        def pump(timeout: float = 0.02) -> None:
            sources = [master, process.stdout]
            if stderr_open:
                sources.append(process.stderr)
            ready_sources, _, _ = select.select(sources, [], [], timeout)
            for source in ready_sources:
                try:
                    if source is master:
                        chunk = os.read(master, 65_536)
                        terminal.extend(chunk)
                    elif source is process.stdout:
                        chunk = os.read(process.stdout.fileno(), 65_536)
                        trace.extend(chunk)
                    else:
                        chunk = os.read(process.stderr.fileno(), 65_536)
                        terminal.extend(chunk)
                except BlockingIOError:
                    continue

        prompt_deadline = time.monotonic() + WATCHDOG
        while time.monotonic() < prompt_deadline:
            pump()
            if ANSI.sub(b"", bytes(terminal)).endswith(b"[ready]> "):
                break
            require(process.poll() is None, f"failed-paint helper exited before Ready prompt: {process.returncode}")
        else:
            raise AssertionError(f"failed-paint helper did not render the initial prompt: {bytes(terminal[-500:])!r}")

        os.write(master, b"status\r")
        request = None
        request_deadline = time.monotonic() + WATCHDOG
        while time.monotonic() < request_deadline and request is None:
            request = data_reader.receive(0.02)
            pump(0)
        require(request == {"type": "request", "id": 1, "line": "status"}, f"failed-paint fixture did not admit actual Request 1: {request!r}")

        # The sink is deliberately broken only after Ready and Request 1; the
        # child must fail that presentation and must not acknowledge it.
        process.stderr.close()
        stderr_open = False
        send_frame(data, {
            "type": "protected",
            "id": 1,
            "status": "ok",
            "disposition": "completed",
            "text": "rack-live: controlled failed-paint outcome",
        })
        control_messages: list[dict[str, object]] = []
        exit_deadline = time.monotonic() + 3.0
        while process.poll() is None and time.monotonic() < exit_deadline:
            try:
                message = control_reader.receive(0.02)
            except AssertionError as error:
                if "IPC EOF" in str(error):
                    message = None
                else:
                    raise
            if message is not None:
                control_messages.append(message)
            pump(0)
        require(process.poll() is not None, "failed-paint helper did not exit within 3 seconds")
        returncode = process.wait(timeout=0.1)
        require(returncode == 1, f"failed-paint helper should exit 1, not panic/signal: {returncode}; controls={control_messages!r}")
        require(not any(message == {"type": "paint_ack", "id": 1} for message in control_messages), f"failed paint incorrectly produced PaintAck 1: {control_messages!r}")
        require(bytes(trace) == b"", f"failed-paint helper wrote to stdout: {bytes(trace[:256])!r}")
        require(termios.tcgetattr(master) == baseline, "failed-paint helper did not restore full termios state")
        print(f"controlled failed paint: Ready/Hello and Request1 observed; stderr reader closed before Protected1; helper exit={returncode}; PaintAck1 absent; stdout empty; full termios equality=True; control_frames={control_messages!r}")
    finally:
        if process.poll() is None:
            external_cleanup = True
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            try:
                process.wait(timeout=1)
            except subprocess.TimeoutExpired:
                pass
        if data is not None:
            data.close()
        if control is not None:
            control.close()
        data_listener.close()
        control_listener.close()
        if process.poll() is not None:
            (directory / "d").unlink(missing_ok=True)
            (directory / "c").unlink(missing_ok=True)
            directory.rmdir()
        os.close(master)
        if external_cleanup:
            print(f"failed-paint helper required external test SIGKILL; actual_reap_status={process.poll()!r}; attempt_failed")


def run_child_sigint_uses_urgent_cancel() -> None:
    directory = pathlib.Path("/tmp") / f"oxurack-ui-{os.getpid()}-{time.monotonic_ns()}"
    directory.mkdir(mode=0o700)
    data_listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    control_listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    data_listener.bind(str(directory / "d"))
    control_listener.bind(str(directory / "c"))
    data_listener.listen(1)
    control_listener.listen(1)
    data_listener.settimeout(3)
    control_listener.settimeout(3)
    master, slave = pty.openpty()
    baseline = termios.tcgetattr(master)

    def attach_controlling_terminal() -> None:
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    env = base_env()
    env["TERM"] = "dumb"
    process = subprocess.Popen(
        [str(BINARY), "--editor-worker", str(directory), "--editor-mode", "tty"],
        stdin=slave,
        stdout=subprocess.PIPE,
        stderr=slave,
        env=env,
        close_fds=True,
        preexec_fn=attach_controlling_terminal,
    )
    os.close(slave)
    os.set_blocking(master, False)
    assert process.stdout is not None
    os.set_blocking(process.stdout.fileno(), False)
    terminal = bytearray()
    trace = bytearray()
    data = None
    control = None
    external_cleanup = False
    try:
        data, _ = data_listener.accept()
        control, _ = control_listener.accept()
        data_reader = FrameReader(data)
        control_reader = FrameReader(control)
        ready = data_reader.require_frame("SIGINT Ready")
        hello = control_reader.require_frame("SIGINT Hello")
        require(ready == {"type": "ready", "version": 1, "process_id": process.pid, "mode": "tty"}, f"unexpected SIGINT Ready: {ready!r}")
        require(hello == {"type": "hello", "version": 1, "process_id": process.pid, "mode": "tty"}, f"unexpected SIGINT Hello: {hello!r}")
        send_frame(control, {"type": "initial_credits", "count": 32})
        run = PtyRun.__new__(PtyRun)
        run.master = master
        run.process = process
        run.terminal = terminal
        run.trace = trace
        run.wait_prompt()
        os.write(master, b"status")
        os.kill(process.pid, signal.SIGINT)
        cancel = control_reader.require_frame("child SIGINT urgent Cancel")
        require(cancel == {"type": "cancel", "reason": "frontend_sigint"}, f"child SIGINT did not use its persistent urgent cancel: {cancel!r}")
        require_no_ipc_frame(data_reader, 0.15, "child SIGINT discarded the unsubmitted partial line")
        send_frame(control, {"type": "shutdown"})
        deadline = time.monotonic() + WATCHDOG
        while process.poll() is None and time.monotonic() < deadline:
            run.pump(0.02)
        require(process.poll() is not None, "SIGINT-controlled helper did not exit before watchdog")
        run.pump(0.05)
        require(process.returncode == 0, f"SIGINT-controlled helper exit was not graceful after parent Shutdown: {process.returncode}")
        require(bytes(trace) == b"", f"SIGINT-controlled helper wrote to stdout: {bytes(trace[:256])!r}")
        require(termios.tcgetattr(master) == baseline, "SIGINT-controlled helper did not restore the full termios state")
        print("controlled child SIGINT: Ready/Hello established, partial line discarded, urgent Cancel observed before parent Shutdown, helper exit=0, stdout empty, full termios equality=True")
    finally:
        if process.poll() is None:
            external_cleanup = True
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            try:
                process.wait(timeout=1)
            except subprocess.TimeoutExpired:
                pass
        if data is not None:
            data.close()
        if control is not None:
            control.close()
        data_listener.close()
        control_listener.close()
        if process.poll() is not None:
            (directory / "d").unlink(missing_ok=True)
            (directory / "c").unlink(missing_ok=True)
            directory.rmdir()
        os.close(master)
        if external_cleanup:
            print(f"SIGINT helper required external test SIGKILL; actual_reap_status={process.poll()!r}; attempt_failed")


def main() -> None:
    require(BINARY.is_file(), f"build rack-live first: {BINARY} is missing")
    run_pipe_cases()
    run_note_save_fresh_load()
    run_ordinary_tty_and_completion()
    run_partial_eof_and_interrupt()
    run_reap_restore_witness()
    run_blocked_frontend_recovery()
    run_sample_fixture()
    run_controlled_full_book_tty()
    run_failed_paint_has_no_ack()
    run_child_sigint_uses_urgent_cancel()
    print("rack-live supervised editor PTY regressions passed")


if __name__ == "__main__":
    main()
