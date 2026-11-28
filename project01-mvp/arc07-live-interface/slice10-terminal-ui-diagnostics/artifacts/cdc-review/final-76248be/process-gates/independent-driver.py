#!/usr/bin/env python3
"""Sequential independent Slice10 gates; no product changes or endpoint selection."""
import argparse, hashlib, json, os, shutil, subprocess, sys, time
from pathlib import Path
X=Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
W=Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning')
README='c4792be4619bb84f9ee86fb6340a6236a53b0fbaf889eca9c5222fc9c9750c88'
HOOKS=['OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE','OXURACK_RACK_LIVE_TEST_POST_REAP_MS','OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE']
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def git(root,*args): return subprocess.check_output(['git','-C',str(root),*args],text=True).strip()
def main():
 p=argparse.ArgumentParser();p.add_argument('--expected-head',required=True);p.add_argument('--artifacts',type=Path,required=True);p.add_argument('--observer',type=Path,required=True);a=p.parse_args()
 assert Path.cwd()==X and git(X,'branch','--show-current')=='codex/arc07-terminal-ui-diagnostics' and git(X,'rev-parse','HEAD')==a.expected_head
 assert git(W,'branch','--show-current')=='planning' and sha(X/'README.md')==README
 assert git(X,'status','--short','--untracked-files=no')=='M README.md'
 a.artifacts.mkdir(parents=True,exist_ok=False)
 shutil.copyfile(__file__,a.artifacts/'independent-driver.py');shutil.copyfile(a.observer,a.artifacts/'trace-observer.py')
 env=os.environ.copy()
 for name in HOOKS: env.pop(name,None)
 env['PYTHONDONTWRITEBYTECODE']='1'
 folder=X/'crates/oxurack/examples/rack_live';binary=X/'target/debug/examples/rack-live'
 metadata={'source':a.expected_head,'cwd':str(X),'mode':'HOST; enclosing tool receipt authoritative','driver_sha256':sha(Path(__file__)),'observer_sha256':sha(a.observer),'hooks':{n:env.get(n) for n in HOOKS},'readme_before':sha(X/'README.md'),'gates':[],'trace_runs_requested':1,'historical_trace_failure_reconstructed':False}
 (a.artifacts/'run-start.json').write_text(json.dumps(metadata,indent=2)+'\n')
 gates=[('diagnostics',[sys.executable,'-B',str(folder/'ui_diagnostics_regression.py'),'--artifacts',str(a.artifacts/'diagnostics'/'evidence')]),('controller',[sys.executable,'-B',str(folder/'controller_config_regression.py'),'--artifact-dir',str(a.artifacts/'controller'/'evidence'),'--execution-mode','host']),('scope',[sys.executable,'-B',str(folder/'scope_regression.py'),'--artifact-dir',str(a.artifacts/'scope'/'evidence')]),('scope-live',[sys.executable,'-B',str(folder/'scope_live_regression.py'),'--artifact-dir',str(a.artifacts/'scope-live'/'evidence')]),('completion',[sys.executable,'-B',str(folder/'completion_regression.py')]),('pty',[sys.executable,'-B',str(folder/'pty_regression.py')]),('shutdown',[sys.executable,'-B',str(folder/'shutdown_regression.py')]),('trace',[sys.executable,'-B',str(a.artifacts/'trace-observer.py'),'--expected-head',a.expected_head,'--artifacts',str(a.artifacts/'trace'/'evidence')])]
 def execute(home,label,argv):
  started=time.time_ns()
  with (home/(label+'.stdout.raw')).open('wb') as out,(home/(label+'.stderr.raw')).open('wb') as err: result=subprocess.run(argv,cwd=X,env=env,stdout=out,stderr=err)
  receipt={'argv':argv,'source':a.expected_head,'cwd':str(X),'mode':'HOST; enclosing tool authoritative','exit':result.returncode,'started_wall_ns':started,'ended_wall_ns':time.time_ns(),'binary_sha256':sha(binary) if binary.exists() else None}
  (home/(label+'.receipt.json')).write_text(json.dumps(receipt,indent=2)+'\n')
  return receipt
 try:
  for name,argv in gates:
   home=a.artifacts/name;home.mkdir()
   assert git(X,'rev-parse','HEAD')==a.expected_head and sha(X/'README.md')==README
   build=execute(home,'build',['cargo','build','--locked','-p','oxurack','--example','rack-live'])
   print(name,'fresh-default-build',build['exit'],flush=True)
   if build['exit']: raise SystemExit(build['exit'])
   result=execute(home,'process',argv);metadata['gates'].append({'gate':name,'build':build,'process':result})
   print(name,'full-main',result['exit'],flush=True)
   if result['exit']: raise SystemExit(result['exit'])
 finally:
  metadata['source_after']=git(X,'rev-parse','HEAD');metadata['readme_after']=sha(X/'README.md');metadata['tracked_status_after']=git(X,'status','--short','--untracked-files=no')
  (a.artifacts/'run-result.json').write_text(json.dumps(metadata,indent=2)+'\n')
if __name__=='__main__': main()
