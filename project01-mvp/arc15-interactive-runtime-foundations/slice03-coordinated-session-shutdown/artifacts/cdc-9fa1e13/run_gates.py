import subprocess,json,time,os,re
from pathlib import Path
root=Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations');out=Path(__file__).parent
pin='9fa1e13e41d04df4770d6212eb698ea53b307f2d'
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()==pin
assert not subprocess.check_output(['git','status','--porcelain'],cwd=root,text=True).strip()
commands=[('core',['cargo','test','--locked','-p','oxurack-core','--all-features']),('graph',['cargo','test','--locked','-p','oxurack-graph']),('facade-default',['cargo','test','--locked','-p','oxurack','--all-targets']),('facade-no-default',['cargo','test','--locked','-p','oxurack','--no-default-features','--all-targets']),('facade-doc',['cargo','test','--locked','-p','oxurack','--doc']),('rack-no-default',['cargo','build','--locked','-p','oxurack','--example','rack-live','--no-default-features']),('midi-build',['cargo','build','--locked','-p','oxurack','--example','turing-machine-midi']),('lint',['make','lint']),('clippy',['cargo','clippy','--locked','--all-features','--workspace','--all-targets','--','-D','warnings']),('docs',['cargo','doc','--locked','--workspace','--all-features','--no-deps']),('diff-check',['git','diff','--check'])]
for name,argv in commands[2:]:
 env=os.environ.copy()
 if name=='docs':env['RUSTDOCFLAGS']='-D warnings'
 start=time.time()
 with (out/(name+'.log')).open('w') as f:r=subprocess.run(argv,cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT)
 raw=(out/(name+'.log')).read_text();record=dict(name=name,argv=argv,exit=r.returncode,elapsed=time.time()-start,source=pin,populations=re.findall(r'test result:.*',raw))
 with (out/'gates.jsonl').open('a') as f:f.write(json.dumps(record)+'\n')
 print(name,r.returncode,record['populations'],flush=True)
 if r.returncode:break
