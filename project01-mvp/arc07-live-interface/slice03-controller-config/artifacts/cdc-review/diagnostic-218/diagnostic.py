import sys
sys.dont_write_bytecode = True
import pathlib, os, json, fcntl, struct, termios, hashlib, time
X = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
A = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc07-live-interface/slice03-controller-config/artifacts/cdc-review/diagnostic-218')
sys.path.insert(0, str(X / 'crates/oxurack/examples/rack_live'))
from pty_regression import PtyRun, BINARY, base_env, assert_midi_only
from scope_live_regression import SELECTORS, command, wait_for_sample, PANEL, visible
for label, size in [('inherited', None), ('explicit100x100', (100,100))]:
    out = A / label
    out.mkdir()
    run = PtyRun('--config', str(X / 'crates/oxurack/examples/rack-live-controller.ron'), OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE='300')
    commands=[]
    child_env=base_env(OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE='300')
    record={'source':'21805a823295ad514fef8b630535df2d6dcf6944','binary_sha256': hashlib.sha256(BINARY.read_bytes()).hexdigest(), 'dimensions_before':list(struct.unpack('HHHH', fcntl.ioctl(run.master,termios.TIOCGWINSZ,b'\0'*8))), 'env':{k:child_env.get(k) for k in ('TERM','NO_COLOR','OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE','OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE','OXURACK_RACK_LIVE_TEST_POST_REAP_MS')}}
    try:
        if size:
            fcntl.ioctl(run.master,termios.TIOCSWINSZ,struct.pack('HHHH',*size,0,0))
        record['dimensions_used']=list(struct.unpack('HHHH',fcntl.ioctl(run.master,termios.TIOCGWINSZ,b'\0'*8)))
        run.wait_prompt()
        command(run,SELECTORS,b'Scope selectors updated',commands)
        command(run,'set lfo_main frequency_hz 1',b'lfo_main.frequency_hz=1',commands)
        command(run,'watch on',b'observation watch on',commands)
        command(run,'scope live',b'Scope live',commands)
        command(run,'play',b'playing from sample',commands)
        record['sample_barrier']=wait_for_sample(run,450,commands)
        command(run,'scope status',b'scope mode=',commands)
        command(run,'pause',b'paused at sample',commands)
        command(run,'scope text',b'capacity=',commands)
        command(run,f'scope-save {out / "current.csv"}',b'Scope',commands)
        command(run,'controller status',b'accepted=1 applied=1 ignored=1',commands)
        command(run,'quit',b'',commands) if False else run.send(b'quit\r')
        code,terminal,midi=run.finish()
        record['exit']=code
        record['termios_restored']=termios.tcgetattr(run.master)==run.baseline
        record['midi_rows']=assert_midi_only(midi,nonempty=False)
        record['panels']=[list(map(lambda b:b.decode(),m.groups()[:6])) for m in PANEL.finditer(visible(terminal))]
        print(label,json.dumps({k:v for k,v in record.items() if k not in ('env','panels')}), 'unique_panel_headers',sorted(set(tuple(x) for x in record['panels'])))
    except BaseException as e:
        record['failure']=repr(e)
        print(label,repr(e))
        if run.process.poll() is None:
            run.send(b'\x15quit\r')
            try:run.finish(timeout=5)
            except BaseException as cleanup:record['cleanup_failure']=repr(cleanup)
    finally:
        (out/'terminal.raw').write_bytes(bytes(run.terminal))
        (out/'midi.stdout').write_bytes(bytes(run.trace))
        (out/'commands.txt').write_text('\n'.join(commands)+'\n')
        (out/'receipt.json').write_text(json.dumps(record,indent=2)+'\n')
        run.close()
