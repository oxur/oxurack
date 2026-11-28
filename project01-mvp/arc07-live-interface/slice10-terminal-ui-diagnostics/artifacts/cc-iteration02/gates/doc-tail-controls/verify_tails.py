import json
import re
import subprocess
from pathlib import Path

DOC = Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/docs/rack-live-ui-diagnostics.md')
OUT = Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc07-live-interface/slice10-terminal-ui-diagnostics/artifacts/cc-iteration02/gates/doc-tail-controls')
text = DOC.read_text()
blocks = re.findall(r'\x60\x60\x60sh\n(.*?)\n\x60\x60\x60', text, re.S)
blocks = [block for block in blocks if '--ui-diagnostics ' in block]
assert len(blocks) == 2, f'expected two documented diagnostics launch blocks, got {len(blocks)}'
manifest = []
for number, block in enumerate(blocks, start=1):
    lines = block.splitlines()
    index = lines.index('run_status=$?')
    tail = '\n'.join(lines[index:]) + '\n'
    log_path = '/tmp/diagnostic-tail-control/run' if number == 1 else '/tmp/diagnostic-tail-control/offline'
    expected_tail = (
        'run_status=$?\n'
        f"printf 'Logs: %s\\n' \"$ui_diag_parent/{'run' if number == 1 else 'offline'}\"\n"
        'printf \'rack-live exit status: %s\\n\' "$run_status"\n'
    )
    assert tail == expected_tail, f'tail {number} differs from required literal tail: {tail!r}'
    (OUT / f'tail-{number}.sh').write_text(tail)
    for label, prior in (('success', 'true'), ('failure', 'false')):
        script = OUT / f'tail-{number}-{label}.sh'
        script.write_text(
            'ui_diag_parent=/tmp/diagnostic-tail-control\n'
            f'{prior}\n'
            + tail
            + "printf 'RETURNED_TO_CALLER\\n'\n"
        )
        argv = ['/bin/sh', str(script)]
        (OUT / f'tail-{number}-{label}.argv.json').write_text(json.dumps(argv) + '\n')
        result = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
        (OUT / f'tail-{number}-{label}.stdout').write_bytes(result.stdout)
        (OUT / f'tail-{number}-{label}.stderr').write_bytes(result.stderr)
        (OUT / f'tail-{number}-{label}.exit').write_text(f'{result.returncode}\n')
        output = result.stdout.decode()
        expected_status = '0' if label == 'success' else '1'
        assert result.returncode == 0, (number, label, result.returncode, result.stderr)
        assert f'Logs: {log_path}\n' in output, (number, label, output)
        assert f'rack-live exit status: {expected_status}\n' in output, (number, label, output)
        assert 'RETURNED_TO_CALLER\n' in output, (number, label, output)
        manifest.append({'block': number, 'input': label, 'status_printed': expected_status,
                         'shell_exit': result.returncode, 'returned_to_caller': True,
                         'logs_path': log_path})
(OUT / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
print(json.dumps(manifest, indent=2))
