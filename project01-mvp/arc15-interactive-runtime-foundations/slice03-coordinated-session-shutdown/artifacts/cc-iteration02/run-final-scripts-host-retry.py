import hashlib
import json
import pathlib
import subprocess
import time

repo = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
artifacts = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc15-interactive-runtime-foundations/slice03-coordinated-session-shutdown/artifacts/cc-iteration02')
binary = repo / 'target/debug/examples/rack-live'
scripts = [
    ('pty-regression-host-retry', ['python3', 'crates/oxurack/examples/rack_live/pty_regression.py']),
    ('trace-regression-host-retry', ['python3', 'crates/oxurack/examples/rack_live/trace_regression.py']),
    ('shutdown-regression-host-retry', ['python3', 'crates/oxurack/examples/rack_live/shutdown_regression.py']),
]
records = []
for name, argv in scripts:
    build = subprocess.run(['cargo', 'build', '--locked', '-p', 'oxurack', '--example', 'rack-live'], cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    binary_hash = hashlib.sha256(binary.read_bytes()).hexdigest() if binary.exists() else 'missing'
    (artifacts / f'{name}-fresh-build.log').write_text(f"mode: authorized host-access retry\ncommand: cargo build --locked -p oxurack --example rack-live\nexit: {build.returncode}\nsource-head: {subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip()}\nworking-paths: {subprocess.check_output(['git', 'diff', '--name-only'], cwd=repo, text=True)}\nbinary-sha256: {binary_hash}\n" + build.stdout)
    if build.returncode:
        records.append({'name': name, 'build_exit': build.returncode, 'script_exit': None, 'binary_sha256': binary_hash})
        (artifacts / 'script-host-retries.json').write_text(json.dumps(records, indent=2) + '\n')
        print(f'{name}: fresh default build failed {build.returncode}', flush=True)
        continue
    start = time.monotonic()
    result = subprocess.run(argv, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    elapsed = time.monotonic() - start
    (artifacts / f'{name}.log').write_text(f"mode: authorized host-access retry\ncommand: {' '.join(argv)}\nexit: {result.returncode}\nactual-elapsed-seconds: {elapsed:.6f}\nbinary-sha256: {binary_hash}\n" + result.stdout)
    records.append({'name': name, 'build_exit': build.returncode, 'script_exit': result.returncode, 'elapsed_seconds': elapsed, 'binary_sha256': binary_hash})
    (artifacts / 'script-host-retries.json').write_text(json.dumps(records, indent=2) + '\n')
    print(f'{name}: build 0, script {result.returncode}, {elapsed:.3f}s', flush=True)
print('host retry runner complete', flush=True)
