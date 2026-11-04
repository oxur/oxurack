import hashlib
import json
import pathlib
import subprocess
import time

repo = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
artifacts = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc15-interactive-runtime-foundations/slice03-coordinated-session-shutdown/artifacts/cc-iteration02')
binary = repo / 'target/debug/examples/rack-live'
scripts = [
    ('pty-regression', ['python3', 'crates/oxurack/examples/rack_live/pty_regression.py']),
    ('trace-regression', ['python3', 'crates/oxurack/examples/rack_live/trace_regression.py']),
    ('shutdown-regression', ['python3', 'crates/oxurack/examples/rack_live/shutdown_regression.py']),
]
records = []
for name, argv in scripts:
    build = subprocess.run(['cargo', 'build', '--locked', '-p', 'oxurack', '--example', 'rack-live'], cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (artifacts / f'{name}-fresh-build.log').write_text(f"command: cargo build --locked -p oxurack --example rack-live\nexit: {build.returncode}\nsource-head: {subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip()}\nworking-paths: {subprocess.check_output(['git', 'diff', '--name-only'], cwd=repo, text=True)}\nbinary-sha256: {hashlib.sha256(binary.read_bytes()).hexdigest() if binary.exists() else 'missing'}\n" + build.stdout)
    if build.returncode:
        records.append({'name': name, 'build_exit': build.returncode, 'script_exit': None})
        (artifacts / 'script-runs.json').write_text(json.dumps(records, indent=2) + '\n')
        print(f'{name}: fresh default build failed {build.returncode}', flush=True)
        continue
    start = time.monotonic()
    result = subprocess.run(argv, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    elapsed = time.monotonic() - start
    (artifacts / f'{name}.log').write_text(f"command: {' '.join(argv)}\nexit: {result.returncode}\nactual-elapsed-seconds: {elapsed:.6f}\nbinary-sha256: {hashlib.sha256(binary.read_bytes()).hexdigest()}\n" + result.stdout)
    records.append({'name': name, 'build_exit': build.returncode, 'script_exit': result.returncode, 'elapsed_seconds': elapsed, 'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest()})
    (artifacts / 'script-runs.json').write_text(json.dumps(records, indent=2) + '\n')
    print(f'{name}: build 0, script {result.returncode}, {elapsed:.3f}s', flush=True)
print('script runner complete', flush=True)
