import subprocess,json,time,datetime
from pathlib import Path
I=Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-main-integration-2026-10-31')
D=Path(__file__).parent
commands=[('fmt',['cargo','fmt','--manifest-path','tools/reedline-poc/Cargo.toml','--check']),('test',['cargo','test','--quiet','--manifest-path','tools/reedline-poc/Cargo.toml','--locked','--offline']),('clippy',['cargo','clippy','--manifest-path','tools/reedline-poc/Cargo.toml','--all-targets','--locked','--offline','--','-D','warnings']),('build',['cargo','build','--manifest-path','tools/reedline-poc/Cargo.toml','--locked','--offline']),('python-syntax',['python3','-c',"import ast,pathlib; ast.parse(pathlib.Path('tools/reedline-poc/pty_probe.py').read_text()); print('syntax OK')"]),('diff-check',['git','diff','--check','5bca1aa..HEAD'])]
pin=subprocess.check_output(['git','rev-parse','HEAD'],cwd=I,text=True).strip();results=[]
for name,cmd in commands:
 start=datetime.datetime.now(datetime.timezone.utc).isoformat();t=time.monotonic();r=subprocess.run(cmd,cwd=I,capture_output=True,text=True,timeout=120);(D/(name+'.log')).write_text(r.stdout+r.stderr);results.append(dict(name=name,argv=cmd,cwd=str(I),source=pin,started_utc=start,elapsed_seconds=time.monotonic()-t,exit=r.returncode)); print(name,r.returncode,flush=True)
(D/'focused-gates.json').write_text(json.dumps(results,indent=2)+'\n')
