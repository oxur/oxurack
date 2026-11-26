import sys
sys.dont_write_bytecode=True
import subprocess, pathlib, json, os, time, hashlib
X=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
W=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning')
A=W/'project01-mvp/arc07-live-interface/slice03-controller-config/artifacts/cdc-review/final-72'
REF='72bac54b07cf493451a1e11c8f3b2279f490ee32'
def git(*args):return subprocess.check_output(['git','-C',str(X),*args]).decode().strip()
assert pathlib.Path.cwd()==X and git('branch','--show-current')=='codex/arc07-controller-config' and git('rev-parse','HEAD')==REF
assert subprocess.check_output(['git','-C',str(W),'branch','--show-current']).decode().strip()=='planning'
env=os.environ.copy()
for key in ('RUST_TEST_THREADS','RUSTDOCFLAGS','OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE','OXURACK_RACK_LIVE_TEST_POST_REAP_MS','OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE'):env.pop(key,None)
env['PYTHONDONTWRITEBYTECODE']='1'
paths=git('diff','--name-only','77c9d92448862720c3957bce43eec7b28c62bcac',REF).splitlines()
manifest={'source':REF,'branch':git('branch','--show-current'),'tree':git('rev-parse','HEAD^{tree}'),'mode':'authorized host','fmt_check_before_freeze':'cargo fmt --all -- --check exit0 before this manifest','RUST_TEST_THREADS_absent':True,'three_hooks_absent':True,'files':{p:hashlib.sha256((X/p).read_bytes()).hexdigest() for p in paths}}
(A/'source-freeze.json').write_text(json.dumps(manifest,indent=2)+'\n')
steps=[('tests-default',['cargo','test','--locked','-p','oxurack','--all-targets'],{}),('tests-no-default',['cargo','test','--locked','-p','oxurack','--no-default-features','--all-targets'],{}),('doctests-default',['cargo','test','--locked','-p','oxurack','--doc'],{}),('doctests-no-default',['cargo','test','--locked','-p','oxurack','--no-default-features','--doc'],{}),('make-test',['make','test'],{}),('make-lint',['make','lint'],{}),('strict-clippy',['cargo','clippy','--locked','--workspace','--all-features','--all-targets','--','-D','warnings'],{}),('strict-api-docs',['cargo','doc','--locked','--workspace','--all-features','--no-deps'],{'RUSTDOCFLAGS':'-D warnings'})]
for mode,flags in [('default',[]),('no-default',['--no-default-features'])]:
 for example in ('rack-live','turing-machine-midi'):
  steps.append((f'build-{example}-{mode}',['cargo','build','--locked','-p','oxurack',*flags,'--example',example],{}))
for name,script,flags,extra in [('completion','completion_regression.py',[],{}),('pty','pty_regression.py',[],{}),('trace','trace_regression.py',[],{'OXURACK_TRACE_RECEIPT_DIR':str(A/'trace')}),('shutdown','shutdown_regression.py',[],{}),('scope','scope_regression.py',['--artifact-dir',str(A/'scope')],{}),('scope-live','scope_live_regression.py',['--artifact-dir',str(A/'scope-live')],{}),('focused','controller_config_regression.py',['--artifact-dir',str(A/'focused')],{})]:
 steps.append((f'build-before-{name}',['cargo','build','--locked','-p','oxurack','--example','rack-live'],{}))
 steps.append((name,['python3',str(X/'crates/oxurack/examples/rack_live'/script),*flags],extra))
for name,cmd,extra in steps:
 local_env={**env,**extra}
 if 'OXURACK_TRACE_RECEIPT_DIR' in extra:pathlib.Path(extra['OXURACK_TRACE_RECEIPT_DIR']).mkdir()
 start=time.time()
 with (A/f'{name}.stdout').open('xb') as stdout,(A/f'{name}.stderr').open('xb') as stderr:
  result=subprocess.run(cmd,cwd=X,env=local_env,stdout=stdout,stderr=stderr)
 record={'source':REF,'cwd':str(X),'command':cmd,'mode':'authorized host','environment':{'RUST_TEST_THREADS':None,'RUSTDOCFLAGS':local_env.get('RUSTDOCFLAGS'),'PYTHONDONTWRITEBYTECODE':'1',**extra},'exit':result.returncode,'seconds':time.time()-start}
 (A/f'{name}.json').write_text(json.dumps(record,indent=2)+'\n')
 print(json.dumps({'gate':name,'exit':result.returncode,'seconds':round(record['seconds'],2)}),flush=True)
 if result.returncode:
  print((A/f'{name}.stderr').read_text(errors='replace')[-2500:],flush=True)
  raise SystemExit(result.returncode)
assert git('rev-parse','HEAD')==REF and git('branch','--show-current')=='codex/arc07-controller-config' and not git('status','--porcelain')
print('ALL_CURRENT_GATES_PASSED_SOURCE_CLEAN',flush=True)
