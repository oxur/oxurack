import datetime, hashlib, json, os, pathlib, subprocess, time
ROOT=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
OUT=pathlib.Path(__file__).parent
ENV={**os.environ,'PYTHONDONTWRITEBYTECODE':'1','OXURACK_TRACE_RECEIPT_DIR':str(OUT/'trace-cases')}
BINARY=ROOT/'target/debug/examples/rack-live'
def run(name,argv):
    before=datetime.datetime.now(datetime.timezone.utc).isoformat(); start=time.monotonic()
    with (OUT/(name+'.stdout.log')).open('wb') as stdout,(OUT/(name+'.stderr.log')).open('wb') as stderr:
        p=subprocess.run(argv,cwd=ROOT,env=ENV,stdout=stdout,stderr=stderr)
    row={'name':name,'argv':argv,'cwd':str(ROOT),'started_utc':before,'elapsed_seconds':time.monotonic()-start,'exit':p.returncode,'substrate':'actual require_escalated host exec; Unix PTY/socket scenarios; no endpoint','source_head':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),'source_status':subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True),'binary_sha256':hashlib.sha256(BINARY.read_bytes()).hexdigest() if BINARY.exists() else None,'environment_overrides':{'PYTHONDONTWRITEBYTECODE':ENV['PYTHONDONTWRITEBYTECODE'],'OXURACK_TRACE_RECEIPT_DIR':ENV['OXURACK_TRACE_RECEIPT_DIR']}}
    with (OUT/'commands.jsonl').open('a') as log: log.write(json.dumps(row)+'\n')
    print(json.dumps(row),flush=True)
    if p.returncode: raise SystemExit(p.returncode)
for case in ['pty','trace','shutdown','literal']:
    run('build-'+case,['cargo','build','--locked','-p','oxurack','--example','rack-live'])
    argv=['python3',str(OUT/'literal-regularfile-pty-smoke.py')] if case=='literal' else ['python3','crates/oxurack/examples/rack_live/'+case+'_regression.py']
    run(case,argv)
