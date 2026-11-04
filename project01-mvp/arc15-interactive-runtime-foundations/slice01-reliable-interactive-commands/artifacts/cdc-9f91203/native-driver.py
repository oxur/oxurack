from pathlib import Path
import subprocess,os,time,json,re,datetime
root=Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
logs=Path('/tmp/oxurack-arc15-cdc-native-9f91203'); logs.mkdir(exist_ok=False)
gates=[('core',['cargo','test','-p','oxurack-core','--all-features']),('graph',['cargo','test','-p','oxurack-graph']),('facade-default',['cargo','test','-p','oxurack','--all-targets']),('facade-no-default',['cargo','test','-p','oxurack','--all-targets','--no-default-features']),('rack-default',['cargo','build','-p','oxurack','--example','rack-live']),('rack-no-default',['cargo','build','-p','oxurack','--example','rack-live','--no-default-features']),('midi-example',['cargo','build','-p','oxurack','--example','turing-machine-midi']),('lint',['make','lint']),('strict-clippy',['cargo','clippy','--all-features','--workspace','--all-targets','--','-D','warnings']),('docs',['cargo','doc','--workspace','--all-features','--no-deps']),('make-test-restricted',['make','test']),('diff',['git','diff','--check']),('python-syntax',['python3','-m','py_compile','crates/oxurack/examples/rack_live/pty_regression.py']),('normal-final',['cargo','build','-p','oxurack','--example','rack-live'])]
with (logs/'receipts.jsonl').open('w') as receipt:
    for name,cmd in gates:
        env=os.environ.copy()
        if name=='docs': env['RUSTDOCFLAGS']='-D warnings'
        start=time.monotonic(); utc=datetime.datetime.now(datetime.timezone.utc).isoformat()
        with (logs/(name+'.log')).open('w') as out: run=subprocess.run(cmd,cwd=root,env=env,stdout=out,stderr=subprocess.STDOUT)
        content=(logs/(name+'.log')).read_text(errors='replace')
        record=dict(name=name,command=cmd,source='9f91203134eaa570761e39ce53c942fc2f19869f',utc=utc,elapsed=time.monotonic()-start,exit=run.returncode,permission='use_default',results=re.findall(r'^test result:.*$',content,re.M),tail=content[-500:] if run.returncode else '')
        receipt.write(json.dumps(record)+'\n'); receipt.flush(); print(json.dumps(record),flush=True)
cache=root/'crates/oxurack/examples/rack_live/__pycache__/pty_regression.cpython-311.pyc'
if cache.exists(): cache.unlink()
if cache.parent.is_dir() and not any(cache.parent.iterdir()): cache.parent.rmdir()
