import sys,os,signal,time,json,pathlib,subprocess,termios,hashlib
sys.dont_write_bytecode=True
root=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations')
sys.path.insert(0,str(root/'crates/oxurack/examples/rack_live'))
import trace_regression as tr
out=pathlib.Path(__file__).parent
run=tr.TraceRun(prefill=True)
report={}
def state():
 p=subprocess.run(['ps','-p',str(run.rack_pid),'-o','stat='],capture_output=True,text=True)
 return p.stdout.strip() if p.returncode==0 else ''
def alive(s):return bool(s) and s[0] not in 'ZEX'
def strict_cleanup():
 end=time.monotonic()+3.0;helpers={p for p,_,_ in run.children}
 while time.monotonic()<end and run.process.poll() is None:
  pids={p for p,_,_ in tr.process_rows()};before=state()
  if helpers.isdisjoint(pids) and alive(before):
   equal=termios.tcgetattr(run.master)==run.baseline;after=state()
   if equal and alive(after):
    return {'rack_pid':run.rack_pid,'state_before_termios':before,'state_after_termios':after,'helpers_absent':sorted(helpers),'full_termios_equal':True,'seconds_since_parent_sigint':time.monotonic()-run.shutdown_started}
  run.pump(0.005,drain_stdout=False)
 raise AssertionError('no non-zombie/non-exiting parent-live full-state witness')
try:
 start=run.set_fast_clock_and_play(drain_stdout=False)
 a,_=run.status_sample(drain_stdout=False);b,_=run.status_sample(drain_stdout=False)
 tr.require(b>a,'no playing progress under full stdout')
 run.shutdown_started=time.monotonic()
 witness=strict_cleanup();report=run.finish(drain_stdout=False,expected_exit=1)
 tr.require(not run.stdout,'stdout barrier violated')
 summary=report['trace_failure_witness']['summary']
 tr.require('oldest committed trace row exceeded 500ms observed-service deadline' in summary,'automatic age failure not visible')
 run.pump(0.05,drain_stdout=True)
 tr.require(bytes(run.stdout)==bytes(run.prefilled),'product wrote beyond prefill')
 report.update({'source':'4ff5a4e3136c6c4146d7262c09048c7de49ca908','scope':'automatic trace-stall stop without quit or signal','sample_witnesses':[a,b],'quit_or_cancel_sent':False,'stdout_unread_through_exit':True,'strict_parent_live_cleanup':witness,'binary_sha256':hashlib.sha256(tr.BINARY.read_bytes()).hexdigest()})
 print(json.dumps(report,sort_keys=True))
except BaseException as e:
 report.update({'failure':repr(e),'rack_pid':run.rack_pid,'rack_state_at_failure':state(),'exit_at_capture':run.process.poll(),'terminal_tail':bytes(run.terminal[-2000:]).decode('ascii','backslashreplace')});print(json.dumps(report,sort_keys=True));raise
finally:
 (out/'automatic-stall.json').write_text(json.dumps(report,indent=2))
 (out/'automatic-stall.terminal.bin').write_bytes(run.terminal)
 (out/'automatic-stall.stdout.bin').write_bytes(run.stdout)
 run.close()
