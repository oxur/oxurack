#!/usr/bin/env python3
"""Tiny stdout-file adaptation of the existing canonical PTY workflow."""
from __future__ import annotations

import hashlib
import json
import os
import pathlib
import re
import select
import stat
import subprocess
import sys
import termios

ROOT = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
RACK_LIVE = ROOT / 'crates/oxurack/examples/rack_live'
sys.path.insert(0, str(RACK_LIVE))
import pty_regression as canonical


class RegularFileTraceRun(canonical.PtyRun):
    """Reuse canonical prompt/send/wait/finish/close with only stdout redirected."""

    def __init__(self, args: list[str], trace_path: pathlib.Path, **extra: str) -> None:
        import fcntl
        import pty

        self.master, slave = pty.openpty()
        self.baseline = termios.tcgetattr(self.master)

        def attach_controlling_terminal() -> None:
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        if trace_path.exists():
            raise AssertionError(f'trace path must be new: {trace_path}')
        trace_file = trace_path.open('xb', buffering=0)
        self.fd_substrate = {
            'stdin_is_tty': os.isatty(slave),
            'stdout_is_regular': stat.S_ISREG(os.fstat(trace_file.fileno()).st_mode),
            'stdout_is_tty': os.isatty(trace_file.fileno()),
            'stderr_is_tty': os.isatty(slave),
            'stdout_mode': oct(stat.S_IMODE(os.fstat(trace_file.fileno()).st_mode)),
        }
        try:
            if not (self.fd_substrate['stdin_is_tty'] and self.fd_substrate['stdout_is_regular']
                    and not self.fd_substrate['stdout_is_tty'] and self.fd_substrate['stderr_is_tty']):
                raise AssertionError(f'wrong child stdio substrate: {self.fd_substrate}')
            self.process = subprocess.Popen(
                [str(canonical.BINARY), *args],
                stdin=slave,
                stdout=trace_file,
                stderr=slave,
                env=canonical.base_env(**extra),
                close_fds=True,
                preexec_fn=attach_controlling_terminal,
                cwd=ROOT,
            )
        finally:
            trace_file.close()
        os.close(slave)
        os.set_blocking(self.master, False)
        self.terminal = bytearray()
        self.trace = bytearray()
        self.trace_path = trace_path

    def pump(self, timeout: float = 0.05) -> None:
        ready, _, _ = select.select([self.master], [], [], timeout)
        if self.master in ready:
            try:
                chunk = os.read(self.master, 65_536)
            except BlockingIOError:
                return
            except OSError as error:
                if error.errno == 5:  # PTY master reports EIO after slave close on Unix.
                    return
                raise
            if chunk:
                self.terminal.extend(chunk)

    def finish(self, timeout: float = canonical.WATCHDOG) -> tuple[int, bytes, bytes]:
        code, terminal, _ = super().finish(timeout)
        return code, terminal, self.trace_path.read_bytes()

    def assert_restored(self) -> None:
        actual = termios.tcgetattr(self.master)
        if actual != self.baseline:
            raise AssertionError(f'full terminal state differs after exit: {actual!r} != {self.baseline!r}')
        self.restored_termios = actual


def capture_rehearsal_shell() -> tuple[pathlib.Path, str, str]:
    shell_recipe = (
        'REHEARSAL_DIR="$(mktemp -d)"\n'
        "printf 'At the rack-live prompt, paste this save command:\\nsave %s/session.ron\\n' \"$REHEARSAL_DIR\"\n"
        "printf '__REHEARSAL_DIR__%s\\n' \"$REHEARSAL_DIR\"\n"
    )
    result = subprocess.run(['bash', '-c', shell_recipe], cwd=ROOT, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, check=True, text=True)
    marker = next(line for line in result.stdout.splitlines() if line.startswith('__REHEARSAL_DIR__'))
    directory = pathlib.Path(marker.removeprefix('__REHEARSAL_DIR__'))
    save_command = next(line for line in result.stdout.splitlines() if line.startswith('save '))
    if not directory.is_absolute() or save_command != f'save {directory}/session.ron':
        raise AssertionError(f'shell expansion did not print the expected concrete save command: {result.stdout!r}')
    return directory, save_command, result.stdout


def main() -> int:
    directory, save_command, shell_output = capture_rehearsal_shell()
    patch = ROOT / 'crates/oxurack/examples/patches/turing-machine-midi.ron'
    live_trace = directory / 'live-midi.txt'
    saved_patch = directory / 'session.ron'
    fresh_trace = directory / 'fresh-midi.txt'
    fixture_env = {'OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE': '300'}
    live_args = ['--patch', 'crates/oxurack/examples/patches/turing-machine-midi.ron',
                 '--trace-capacity', '4096']
    run = RegularFileTraceRun(live_args, live_trace, **fixture_env)
    try:
        run.wait_prompt()
        for command, expected in (
            (b'set clock_main bpm 1000\r', b'1000'),
            (b'set clock_main ppqn 30\r', b'30'),
            (b'set tm_main inversion_probability 0.5\r', b'0.5'),
            (b'watch on\r', b'observation watch on'),
            (b'play\r', b'playing from sample'),
        ):
            run.send(command)
            run.wait_for(expected)
            run.wait_prompt()
        samples: list[int] = []
        for _ in range(2):
            start = len(run.terminal)
            run.send(b'status\r')
            run.wait_for(b'sample=', start=start)
            match = re.search(rb'sample=(\d+)', run.terminal[start:])
            if match is None:
                raise AssertionError('live status omitted sample number')
            samples.append(int(match.group(1)))
            run.wait_prompt()
        if samples[1] <= samples[0]:
            raise AssertionError(f'live sample statuses did not increase: {samples!r}')

        partial_start = len(run.terminal)
        run.send(b'sta')
        canonical.wait_visible_suffix(run, b'sta', start=partial_start)
        run.wait_for(b'change=Core(ParameterChanged', start=partial_start)
        canonical.wait_visible_suffix(run, b'sta', start=partial_start)
        run.send(b'tus\r')
        run.wait_for(b'patch=', start=partial_start)
        run.wait_for(b'inversion_probability=0.5', start=partial_start)
        run.wait_prompt()
        run.send(b'pause\r')
        run.wait_prompt()
        run.send(b'note add ("foundation witness", Some("Duncan"))\r')
        run.wait_for(b'note added')
        run.wait_prompt()
        run.send((save_command + '\r').encode())
        run.wait_for(b'saved')
        run.wait_prompt()
        if not saved_patch.is_file():
            raise AssertionError(f'documented save did not create {saved_patch}')
        run.send(b'quit\r')
        live_exit, live_terminal, live_bytes = run.finish()
        run.assert_restored()
        if live_exit != 0:
            raise AssertionError(f'live process exit {live_exit}: {live_terminal[-1600:]!r}')
        live_rows = canonical.assert_midi_only(live_bytes, nonempty=True)
        live_pid = run.process.pid
        live_fd_substrate = run.fd_substrate
    finally:
        run.close()

    fresh_args = ['--patch', str(saved_patch), '--trace-capacity', '4096']
    fresh = RegularFileTraceRun(fresh_args, fresh_trace)
    try:
        fresh.wait_prompt()
        for command, expected in (
            (b'get clock_main bpm\r', b'clock_main.bpm=1000'),
            (b'get tm_main inversion_probability\r', b'inversion_probability=0.5'),
            (b'note list\r', b'foundation witness'),
            (b'status\r', b'sample=0'),
        ):
            fresh.send(command)
            fresh.wait_for(expected)
            fresh.wait_prompt()
        fresh.send(b'quit\r')
        fresh_exit, fresh_terminal, fresh_bytes = fresh.finish()
        fresh.assert_restored()
        if fresh_exit != 0:
            raise AssertionError(f'fresh process exit {fresh_exit}: {fresh_terminal[-1600:]!r}')
        fresh_rows = canonical.assert_midi_only(fresh_bytes, nonempty=False)
        fresh_pid = fresh.process.pid
        fresh_fd_substrate = fresh.fd_substrate
    finally:
        fresh.close()

    if not fresh_trace.is_file() or fresh_trace.stat().st_size != 0:
        raise AssertionError(f'fresh trace should be a newly created empty regular file: {fresh_trace}')
    evidence_dir = pathlib.Path(__file__).parent
    (evidence_dir / 'literal-live-midi.txt').write_bytes(live_bytes)
    (evidence_dir / 'literal-fresh-midi.txt').write_bytes(fresh_bytes)
    (evidence_dir / 'literal-live-terminal.bin').write_bytes(live_terminal)
    (evidence_dir / 'literal-fresh-terminal.bin').write_bytes(fresh_terminal)
    result = {
        'source_head': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        'binary_sha256': hashlib.sha256(canonical.BINARY.read_bytes()).hexdigest(),
        'shell_recipe_output': shell_output,
        'rehearsal_directory': str(directory),
        'save_command_pasted_verbatim': save_command,
        'live_display_argv': 'target/debug/examples/rack-live --patch crates/oxurack/examples/patches/turing-machine-midi.ron --trace-capacity 4096 >"$REHEARSAL_DIR/live-midi.txt"',
        'fresh_display_argv': 'target/debug/examples/rack-live --patch "$REHEARSAL_DIR/session.ron" --trace-capacity 4096 >"$REHEARSAL_DIR/fresh-midi.txt"',
        'actual_live_argv': [str(canonical.BINARY), *live_args],
        'actual_fresh_argv': [str(canonical.BINARY), *fresh_args],
        'stdout_fd_substrate_live': live_fd_substrate,
        'stdout_fd_substrate_fresh': fresh_fd_substrate,
        'stdin_stderr_were_same_actual_pty': True,
        'live_pid_exit': [live_pid, live_exit],
        'fresh_pid_exit': [fresh_pid, fresh_exit],
        'live_status_samples': samples,
        'partial_sta_survived_existing_sample300_watch_fixture': True,
        'saved_patch_exists_bytes': saved_patch.stat().st_size,
        'live_trace_regular_mode': oct(stat.S_IMODE(live_trace.stat().st_mode)),
        'live_trace_bytes_sha256_rows': [len(live_bytes), hashlib.sha256(live_bytes).hexdigest(), live_rows],
        'fresh_trace_regular_mode': oct(stat.S_IMODE(fresh_trace.stat().st_mode)),
        'fresh_trace_bytes_sha256_rows': [len(fresh_bytes), hashlib.sha256(fresh_bytes).hexdigest(), fresh_rows],
        'full_termios_baseline_live': repr(run.baseline),
        'full_termios_after_live': repr(run.restored_termios),
        'full_termios_baseline_fresh': repr(fresh.baseline),
        'full_termios_after_fresh': repr(fresh.restored_termios),
        'full_termios_restored_after_each_process': True,
        'fresh_terminal_contains_saved_values': all(token in fresh_terminal for token in
            (b'clock_main.bpm=1000', b'inversion_probability=0.5', b'foundation witness', b'sample=0')),
        'native_output_requested': False,
        'fixture_note': 'Reused the existing positive workflow sample300 debug fixture solely to make the watch redraw while sta is held deterministic; it is not part of the documented command or shell redirection.',
    }
    out = pathlib.Path(__file__).with_name('literal-smoke-result.json')
    out.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
