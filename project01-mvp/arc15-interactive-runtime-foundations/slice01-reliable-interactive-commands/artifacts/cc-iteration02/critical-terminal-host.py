#!/usr/bin/env python3
"""One source-pinned foreground-host recovery check for rack-live."""

import fcntl
import hashlib
import json
import os
import pathlib
import pty
import select
import signal
import subprocess
import termios
import time
import re


ROOT = pathlib.Path("/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations")
BINARY = ROOT / "target/debug/examples/rack-live"
PATCH = ROOT / "crates/oxurack/examples/patches/turing-machine-lfo.ron"
ANSI = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]")


def emit(event, **fields):
    print(json.dumps({"event": event, "at_monotonic": time.monotonic(), **fields}), flush=True)


def process_rows(pids):
    result = subprocess.run(
        ["ps", "-p", ",".join(str(pid) for pid in pids), "-o", "pid=,ppid=,pgid=,stat=,wchan=,comm="],
        capture_output=True,
        text=True,
        timeout=2,
        check=False,
    )
    groups = {}
    for pid in pids:
        try:
            groups[str(pid)] = {"sid": os.getsid(pid), "pgid": os.getpgid(pid)}
        except ProcessLookupError:
            groups[str(pid)] = "absent"
    return {"stdout": result.stdout, "stderr": result.stderr, "exit": result.returncode, "os_groups": groups}


def helper_pids(parent):
    result = subprocess.run(["ps", "-axo", "pid=,ppid=,command="], capture_output=True, text=True, timeout=2, check=True)
    found = []
    for line in result.stdout.splitlines():
        fields = line.strip().split(None, 2)
        if len(fields) == 3 and int(fields[1]) == parent and "--editor-worker" in fields[2]:
            found.append(int(fields[0]))
    return found


def queue_bytes(fd):
    import array
    value = array.array("i", [0])
    fcntl.ioctl(fd, termios.TIOCOUTQ, value, True)
    return value[0]


def host_attempt():
    master, slave = pty.openpty()
    baseline = termios.tcgetattr(master)
    os.setsid()
    fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
    host_pid = os.getpid()
    host_sid = os.getsid(0)
    host_pgid = os.getpgrp()
    foreground = os.tcgetpgrp(master)
    env = os.environ.copy()
    env["TERM"] = "xterm-256color"
    env.pop("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE", None)
    env["OXURACK_RACK_LIVE_TEST_POST_REAP_MS"] = "150"
    process = subprocess.Popen(
        [str(BINARY), "--patch", str(PATCH)],
        stdin=slave,
        stdout=subprocess.PIPE,
        stderr=slave,
        env=env,
        close_fds=True,
    )
    os.close(slave)
    signal.signal(signal.SIGHUP, signal.SIG_IGN)
    os.set_blocking(master, False)
    assert process.stdout is not None
    os.set_blocking(process.stdout.fileno(), False)
    terminal = bytearray()
    midi_stdout = bytearray()
    baseline_fields = {
        "host_pid": host_pid,
        "host_sid": host_sid,
        "host_pgid": host_pgid,
        "rack_pid": process.pid,
        "rack_sid": os.getsid(process.pid),
        "rack_pgid": os.getpgid(process.pid),
        "foreground_pgid": foreground,
        "rack_is_session_leader": os.getsid(process.pid) == process.pid,
        "baseline_termios": repr(baseline),
        "binary_sha256": hashlib.sha256(BINARY.read_bytes()).hexdigest(),
        "source": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip(),
    }
    emit("host_ready", **baseline_fields)
    emit("process_groups_before_stimulus", ps=process_rows([host_pid, process.pid]))
    assert baseline_fields["rack_sid"] == host_sid
    assert baseline_fields["rack_pgid"] == foreground
    assert foreground == host_pgid
    assert not baseline_fields["rack_is_session_leader"]

    def pump_midi_stdout():
        try:
            chunk = os.read(process.stdout.fileno(), 65_536)
        except BlockingIOError:
            return
        if chunk:
            midi_stdout.extend(chunk)

    try:
        prompt_deadline = time.monotonic() + 8
        while time.monotonic() < prompt_deadline:
            ready, _, _ = select.select([master, process.stdout], [], [], 0.02)
            for fd in ready:
                if fd == process.stdout:
                    pump_midi_stdout()
                else:
                    try:
                        terminal.extend(os.read(master, 65_536))
                    except BlockingIOError:
                        pass
            if process.poll() is not None:
                raise RuntimeError(f"rack exited before prompt: {process.returncode}")
            if ANSI.sub(b"", terminal).endswith(b"[ready]> "):
                break
        else:
            raise RuntimeError(f"empty ready prompt missing: {bytes(terminal[-500:])!r}")

        helper = helper_pids(process.pid)
        assert len(helper) == 1, f"expected one editor helper, found {helper}"
        helper_pid = helper[0]
        emit("helper_ready", helper_pid=helper_pid, ps=process_rows([host_pid, process.pid, helper_pid]))
        os.write(master, b"help\r")
        deadline = time.monotonic() + 0.8
        queued = 0
        while time.monotonic() < deadline and queued < 1024:
            queued = queue_bytes(master)
            pump_midi_stdout()
            time.sleep(0.01)
        queued_before = queue_bytes(master)
        time.sleep(0.1)
        queued_after = queue_bytes(master)
        emit("unread_output_precondition", queue_before=queued_before, queue_after=queued_after, ps=process_rows([host_pid, process.pid, helper_pid]))
        assert queued_before >= 1024 and queued_after == queued_before
        assert process.poll() is None and helper_pid in helper_pids(process.pid)

        time.sleep(0.8)
        cancel_at = time.monotonic()
        os.kill(process.pid, signal.SIGINT)
        emit("direct_parent_sigint", parent_pid=process.pid, at_monotonic=cancel_at)
        parent_live_witness = None
        while process.poll() is None and time.monotonic() - cancel_at < 8:
            pump_midi_stdout()
            current_dirs = [str(path) for path in pathlib.Path("/tmp").glob(f"oxurack-ui-{process.pid}-*")]
            if not current_dirs and parent_live_witness is None:
                current_helpers = helper_pids(process.pid)
                current_master = termios.tcgetattr(master)
                parent_live_witness = {
                    "at_monotonic": time.monotonic(),
                    "parent_alive": process.poll() is None,
                    "helper_pids": current_helpers,
                    "owned_dirs": current_dirs,
                    "full_termios_equal": current_master == baseline,
                    "master_termios": repr(current_master),
                    "ps": process_rows([host_pid, process.pid, helper_pid]),
                }
                emit("post_reap_parent_live_witness", **parent_live_witness)
            time.sleep(0.01)
        exit_seen = time.monotonic()
        actual_status = process.poll()
        remaining_helpers = helper_pids(process.pid)
        owned_dirs = [str(path) for path in pathlib.Path("/tmp").glob(f"oxurack-ui-{process.pid}-*")]
        actual_master = termios.tcgetattr(master)
        emit(
            "unread_exit_observation",
            elapsed_ms=(exit_seen - cancel_at) * 1000,
            parent_status=actual_status,
            remaining_helpers=remaining_helpers,
            owned_dirs=owned_dirs,
            master_termios=repr(actual_master),
            full_termios_equal=actual_master == baseline,
            midi_stdout_bytes=len(midi_stdout),
            ps=process_rows([host_pid, process.pid, helper_pid]),
            external_reader_release=False,
            external_kill=False,
        )
        assert actual_status is not None and actual_status != 0
        assert not remaining_helpers
        assert not owned_dirs
        assert actual_master == baseline
        assert parent_live_witness is not None, "did not observe cleanup while rack parent remained alive"
        assert parent_live_witness["parent_alive"]
        assert not parent_live_witness["helper_pids"]
        assert not parent_live_witness["owned_dirs"]
        assert parent_live_witness["full_termios_equal"]
        emit("critical_recovery_pass", parent_status=actual_status, helper_reaped=True, full_termios_equal=True, external_reader_release=False, external_kill=False)
        return True
    finally:
        if process.poll() is None:
            release_at = time.monotonic()
            emit("failed_attempt_cleanup_reader_release", at_monotonic=release_at)
            while process.poll() is None and time.monotonic() - release_at < 1:
                try:
                    ready, _, _ = select.select([master, process.stdout], [], [], 0.01)
                    for fd in ready:
                        if fd == process.stdout:
                            pump_midi_stdout()
                        else:
                            try:
                                terminal.extend(os.read(master, 65_536))
                            except BlockingIOError:
                                pass
                except OSError:
                    break
            if process.poll() is None:
                kill_used = True
                try:
                    os.kill(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                try:
                    process.wait(timeout=1)
                except subprocess.TimeoutExpired:
                    pass
                emit("failed_attempt_external_kill", kill_used=kill_used, parent_status=process.poll(), helper_pids=helper_pids(process.pid))
        if process.poll() is not None:
            final_termios = termios.tcgetattr(master)
            emit("terminal_host_final_state", parent_status=process.poll(), full_termios_equal=final_termios == baseline, helper_pids=helper_pids(process.pid), terminal_tail=bytes(terminal[-1200:]).decode("utf8", "backslashreplace"), midi_stdout_bytes=len(midi_stdout))
        os.close(master)
        if process.stdout:
            process.stdout.close()


if __name__ == "__main__":
    if os.fork() == 0:
        try:
            result = host_attempt()
        except Exception as error:
            emit("critical_attempt_failed", exception=type(error).__name__, message=str(error))
            os._exit(1)
        os._exit(0 if result else 1)
    _, status = os.wait()
    raise SystemExit(os.waitstatus_to_exitcode(status))
