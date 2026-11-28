#!/usr/bin/env python3
"""One authorized current legacy trace run; observe only, never repair or clean."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import time

SOURCE_ROOT = Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
STREAM_LIMIT = 16 * 1024 * 1024
MAX_CAPTURE_CALLS = 4


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--artifacts', type=Path, required=True)
    parser.add_argument('--expected-head', required=True)
    args = parser.parse_args()
    assert Path.cwd() == SOURCE_ROOT
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
    assert head == args.expected_head
    assert subprocess.check_output(['git', 'branch', '--show-current'], text=True).strip() == 'codex/arc07-terminal-ui-diagnostics'
    destination = args.artifacts
    destination.mkdir(parents=True, exist_ok=False)
    legacy = SOURCE_ROOT / 'crates/oxurack/examples/rack_live/trace_regression.py'
    binary = SOURCE_ROOT / 'target/debug/examples/rack-live'
    paths = [legacy, binary, Path(__file__), SOURCE_ROOT / 'crates/oxurack/examples/rack_live/pty_regression.py', SOURCE_ROOT / 'crates/oxurack/examples/rack_live/trace.rs', SOURCE_ROOT / 'crates/oxurack/examples/rack_live/supervisor.rs', SOURCE_ROOT / 'crates/oxurack/examples/rack-live.rs', SOURCE_ROOT / 'crates/oxurack/examples/rack_live/ui_diagnostics.rs', SOURCE_ROOT / 'crates/oxurack/examples/rack_live/editor.rs']
    metadata = {
        'source': head,
        'cwd': str(SOURCE_ROOT),
        'caller_declared_mode': 'HOST; enclosing tool receipt is authoritative',
        'method': 'run unchanged full legacy main; subclass Popen only to retain direct-product PID and communicate results in memory before assertions; persist after legacy cleanup',
        'legacy_argv': [str(legacy)],
        'input_hashes': {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths},
        'outer_hooks': {name: os.environ.get(name) for name in ['OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE', 'OXURACK_RACK_LIVE_TEST_POST_REAP_MS', 'OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE']},
        'protected_readme_sha256': hashlib.sha256((SOURCE_ROOT / 'README.md').read_bytes()).hexdigest(),
        'stream_limit_bytes': STREAM_LIMIT,
        'historical_failed_flood_pid_or_buffers_reconstructed': False,
        'historical_cause_established': False,
    }
    assert all(value is None for value in metadata['outer_hooks'].values())
    assert metadata['protected_readme_sha256'] == 'c4792be4619bb84f9ee86fb6340a6236a53b0fbaf889eca9c5222fc9c9750c88'
    metadata['tracked_status_before'] = subprocess.check_output(['git', 'status', '--short', '--untracked-files=no'], text=True)
    assert metadata['tracked_status_before'] == ' M README.md\n'
    receipts = destination / 'legacy-receipts'
    receipts.mkdir()
    os.environ['OXURACK_TRACE_RECEIPT_DIR'] = str(receipts)
    original = subprocess.Popen
    captures = []
    launches = []
    observer_errors = []
    capture_overflow = []
    legacy_outcome = {'status': 'not_started'}

    class CapturePopen(original):
        def __init__(self, *popen_args, **popen_kwargs):
            command = popen_args[0] if popen_args else popen_kwargs.get('args')
            self._capture_this = isinstance(command, (list, tuple)) and bool(command) and os.fspath(command[0]) == str(binary)
            self._capture_number = 0
            before = time.time_ns() if self._capture_this else None
            super().__init__(*popen_args, **popen_kwargs)
            if self._capture_this:
                launches.append({'pid': self.pid, 'argv': [os.fspath(item) for item in self.args], 'before_popen_wall_ns': before, 'after_popen_wall_ns': time.time_ns()})

        def communicate(self, *communicate_args, **communicate_kwargs):
            try:
                output, error = super().communicate(*communicate_args, **communicate_kwargs)
            except BaseException as exc:
                if self._capture_this and self._capture_number < MAX_CAPTURE_CALLS:
                    self._capture_number += 1
                    captures.append({'pid': self.pid, 'call': self._capture_number, 'returncode': self.returncode, 'exception_type': type(exc).__name__, 'exception': str(exc), 'complete': False, 'stdout': getattr(exc, 'output', None), 'stderr': getattr(exc, 'stderr', None), 'observed_wall_ns': time.time_ns()})
                elif self._capture_this and not capture_overflow:
                    capture_overflow.append({'pid': self.pid, 'limit': MAX_CAPTURE_CALLS})
                raise
            if self._capture_this and self._capture_number < MAX_CAPTURE_CALLS:
                self._capture_number += 1
                captures.append({'pid': self.pid, 'call': self._capture_number, 'returncode': self.returncode, 'complete': True, 'stdout': output, 'stderr': error, 'observed_wall_ns': time.time_ns()})
            elif self._capture_this and not capture_overflow:
                capture_overflow.append({'pid': self.pid, 'limit': MAX_CAPTURE_CALLS})
            return output, error

    subprocess.Popen = CapturePopen
    old_argv = sys.argv
    sys.argv = [str(legacy)]
    sys.path.insert(0, str(legacy.parent))
    try:
        legacy_outcome = {'status': 'running'}
        runpy.run_path(str(legacy), run_name='__main__')
        legacy_outcome = {'status': 'returned', 'code': 0}
    except SystemExit as exc:
        legacy_outcome = {'status': 'system_exit', 'code': exc.code}
        raise
    except BaseException as exc:
        legacy_outcome = {'status': 'exception', 'type': type(exc).__name__, 'message': str(exc)}
        raise
    finally:
        subprocess.Popen = original
        sys.argv = old_argv
        reports = []
        for entry in captures:
            report = {key: value for key, value in entry.items() if key not in ('stdout', 'stderr')}
            for stream in ['stdout', 'stderr']:
                value = entry[stream]
                if value is None:
                    report[stream] = {'present': False}
                    continue
                data = value if isinstance(value, bytes) else value.encode()
                kept = data[:STREAM_LIMIT]
                filename = f"product-{entry['pid']}-communicate-{entry['call']}.{stream}.raw"
                (destination / filename).write_bytes(kept)
                report[stream] = {'present': True, 'original_bytes': len(data), 'retained_bytes': len(kept), 'truncated': len(kept) != len(data), 'original_sha256': hashlib.sha256(data).hexdigest(), 'path': filename}
            error = entry['stderr']
            if entry['complete'] and entry['returncode'] and isinstance(error, bytes) and b'File exists' in error:
                candidate = Path('/tmp') / f"oxurack-trace-{entry['pid']}-1"
                observation = {'path': str(candidate), 'source_derivation': 'unchanged trace.rs create_private_directory, actual own-product PID, first nonce1', 'observed_after_failure_wall_ns': time.time_ns(), 'body_read': False, 'ownership_established': False, 'cause_established': False}
                try:
                    stat = candidate.lstat()
                    observation['lstat'] = {'mode': stat.st_mode, 'uid': stat.st_uid, 'gid': stat.st_gid, 'size': stat.st_size, 'mtime_ns': stat.st_mtime_ns, 'ctime_ns': stat.st_ctime_ns, 'birthtime': getattr(stat, 'st_birthtime', None)}
                except OSError as exc:
                    observation['lstat_error'] = {'errno': exc.errno, 'kind': type(exc).__name__, 'message': str(exc)}
                report['source_derived_candidate_metadata'] = observation
            reports.append(report)
        metadata['legacy_outcome'] = legacy_outcome
        metadata['direct_product_launches'] = launches
        metadata['communicate_captures'] = reports
        metadata['expected_single_direct_flood_launch_observed'] = len(launches) == 1
        metadata['observer_errors'] = observer_errors
        metadata['capture_overflow'] = capture_overflow
        metadata['source_after'] = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
        metadata['tracked_status_after'] = subprocess.check_output(['git', 'status', '--short', '--untracked-files=no'], text=True)
        metadata['protected_readme_sha256_after'] = hashlib.sha256((SOURCE_ROOT / 'README.md').read_bytes()).hexdigest()
        (destination / 'observer-receipt.json').write_text(json.dumps(metadata, indent=2) + '\n')


if __name__ == '__main__':
    main()
