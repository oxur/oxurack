import sys
sys.dont_write_bytecode=True
import pathlib, json, hashlib, termios, os, csv
X=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
A=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc07-live-interface/slice03-controller-config/artifacts/cdc-review/review-c6a/effective-controls')
sys.path.insert(0,str(X/'crates/oxurack/examples/rack_live'))
from pty_regression import PtyRun,BINARY,assert_midi_only,require,base_env
from scope_live_regression import command,wait_for_sample,set_pty_size
selectors='scope-select [("lfo_main","bipolar_out"),("tm_main","inversion_probability"),("tm_main","note"),("tm_main","note_valid")]'
results={}
for name,q,freq in [('slider-low','0.25','0.5'),('slider-high','0.75','0.5'),('knob-slow','0.5','0.1'),('knob-fast','0.5','5')]:
    out=A/name
    out.mkdir(parents=True)
    run=PtyRun()
    commands=[]
    record={'source':'c6a4c6e06eb37c91e7e5dcee1cc82718c9178fb1','binary_sha256':hashlib.sha256(BINARY.read_bytes()).hexdigest(),'q':q,'frequency_hz':freq,'mode':'host, hook-free existing CLI, no native input/output flags','hooks_absent':all(k not in base_env() for k in ('OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE','OXURACK_RACK_LIVE_TEST_POST_REAP_MS','OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE'))}
    try:
        set_pty_size(run)
        run.wait_prompt()
        command(run,selectors,b'Scope selectors updated',commands)
        command(run,f'set tm_main inversion_probability {q}',f'inversion_probability={q}'.encode(),commands)
        command(run,f'set lfo_main frequency_hz {freq}',f'frequency_hz={freq}'.encode(),commands)
        command(run,'play',b'playing from sample',commands)
        record['status_barrier']=wait_for_sample(run,1000,commands)
        command(run,'pause',b'paused at sample',commands)
        command(run,f'scope-save {out / "capture.csv"}',b'saved Scope CSV',commands)
        run.send(b'quit\r')
        commands.append('quit')
        code,terminal,midi=run.finish()
        record['exit']=code
        record['termios_restored']=termios.tcgetattr(run.master)==run.baseline
        record['midi_rows']=assert_midi_only(midi,nonempty=True)
        require(code==0 and record['termios_restored'],'exit/termios failure')
        rows=list(csv.DictReader((out/'capture.csv').open()))
        qrows=[r for r in rows if r['record']=='signal' and r['module']=='tm_main' and r['port']=='inversion_probability' and int(r['sample'])<1000]
        require([int(r['sample']) for r in qrows]==list(range(1000)),'incomplete effective-q sample population')
        qvalues=[r['value'] for r in qrows]
        events=[line.decode() for line in midi.splitlines() if int(line.split(b'|',1)[0])<1000]
        record['first1000_q_range']=[min(map(float,qvalues)),max(map(float,qvalues))]
        record['first1000_q_unique']=len(set(qvalues))
        record['first1000_midi']=events
        results[name]={'q':qvalues,'midi':events}
        print(name,json.dumps({k:record[k] for k in ('status_barrier','exit','termios_restored','first1000_q_range','first1000_q_unique','first1000_midi')}),flush=True)
    except BaseException as e:
        record['failure']=repr(e)
        raise
    finally:
        if run.process.poll() is None:
            run.send(b'\x15quit\r')
            try:run.finish(timeout=5)
            except BaseException as e:record['cleanup_failure']=repr(e)
        (out/'terminal.raw').write_bytes(bytes(run.terminal))
        (out/'midi.stdout').write_bytes(bytes(run.trace))
        (out/'commands.txt').write_text('\n'.join(commands)+'\n')
        (out/'receipt.json').write_text(json.dumps(record,indent=2)+'\n')
        run.close()
comparisons={}
for label,left,right in [('slider','slider-low','slider-high'),('knob','knob-slow','knob-fast')]:
    comparisons[label]={'effective_q_differs':results[left]['q']!=results[right]['q'],'midi_differs':results[left]['midi']!=results[right]['midi']}
    require(all(comparisons[label].values()),f'{label} did not affect both effective q and MIDI')
(A/'comparisons.json').write_text(json.dumps(comparisons,indent=2)+'\n')
print(json.dumps(comparisons),flush=True)
