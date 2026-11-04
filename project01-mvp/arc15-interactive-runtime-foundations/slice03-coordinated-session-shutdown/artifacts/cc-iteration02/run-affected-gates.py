import os
import pathlib
import subprocess
import sys

repo = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
artifacts = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc15-interactive-runtime-foundations/slice03-coordinated-session-shutdown/artifacts/cc-iteration02')
commands = [
    ('facade-default', ['cargo', 'test', '--locked', '-p', 'oxurack', '--all-targets']),
    ('facade-no-default', ['cargo', 'test', '--locked', '-p', 'oxurack', '--no-default-features', '--all-targets']),
    ('facade-doc', ['cargo', 'test', '--locked', '-p', 'oxurack', '--doc']),
    ('rack-default-build', ['cargo', 'build', '--locked', '-p', 'oxurack', '--example', 'rack-live']),
    ('rack-no-default-build', ['cargo', 'build', '--locked', '-p', 'oxurack', '--example', 'rack-live', '--no-default-features']),
    ('midi-build', ['cargo', 'build', '--locked', '-p', 'oxurack', '--example', 'turing-machine-midi']),
    ('lint', ['make', 'lint']),
    ('workspace-clippy', ['cargo', 'clippy', '--locked', '--all-features', '--workspace', '--all-targets', '--', '-D', 'warnings']),
    ('workspace-doc', ['cargo', 'doc', '--locked', '--workspace', '--all-features', '--no-deps']),
    ('format-check', ['cargo', 'fmt', '--all', '--', '--check']),
    ('python-ast', [sys.executable, '-c', "import ast, pathlib; ast.parse(pathlib.Path('crates/oxurack/examples/rack_live/shutdown_regression.py').read_text())"]),
    ('diff-check', ['git', 'diff', '--check']),
]
failures = []
for name, argv in commands:
    env = os.environ.copy()
    if name == 'workspace-doc':
        env['RUSTDOCFLAGS'] = '-D warnings'
    result = subprocess.run(argv, cwd=repo, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    header = f"command: {' '.join(argv)}\nexit: {result.returncode}\n"
    if name == 'workspace-doc':
        header += 'environment: RUSTDOCFLAGS=-D warnings\n'
    (artifacts / f'{name}.log').write_text(header + result.stdout)
    print(f'{name}: exit {result.returncode}', flush=True)
    if result.returncode:
        failures.append(name)
if failures:
    print('failed gates: ' + ', '.join(failures), flush=True)
    raise SystemExit(1)
print('all affected gates passed', flush=True)
