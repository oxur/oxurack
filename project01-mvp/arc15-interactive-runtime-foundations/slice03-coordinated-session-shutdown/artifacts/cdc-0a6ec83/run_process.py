import subprocess,json,time,os,hashlib
from pathlib import Path
root=Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations');out=Path(__file__).parent
for name,script in [('canonical','pty_regression.py'),('trace','trace_regression.py'),('shutdown','shutdown_regression.py')]:
 with (out/(name+'-build.log')).open('w') as f:b=subprocess.run(['cargo','build','--locked','-p','oxurack','--example','rack-live'],cwd=root,stdout=f,stderr=subprocess.STDOUT)
 assert b.returncode==0
 digest=hashlib.sha256((root/'target/debug/examples/rack-live').read_bytes()).hexdigest()
 env=os.environ.copy();env['PYTHONDONTWRITEBYTECODE']='1';env['OXURACK_TRACE_RECEIPT_DIR']=str(out/'trace-cases')
 argv=['python3','crates/oxurack/examples/rack_live/'+script];start=time.time()
 with (out/(name+'.log')).open('w') as f:r=subprocess.run(argv,cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT)
 record=dict(name=name,argv=argv,exit=r.returncode,elapsed=time.time()-start,binary_sha256=digest,source='0a6ec83033901b596a3be79def08b922c9e52253')
 with (out/'process.jsonl').open('a') as f:f.write(json.dumps(record)+'\n')
 print(json.dumps(record),flush=True)
 if r.returncode:break
