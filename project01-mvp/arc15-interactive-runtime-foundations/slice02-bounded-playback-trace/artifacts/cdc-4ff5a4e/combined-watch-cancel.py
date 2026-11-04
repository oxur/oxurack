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
 run.send('watch on');run.wait_for(b'observation watch on',drain_stdout=False)
 partial_start=len(run.terminal);os.write(run.master,b'sta')
 end=time.monotonic()+0.25
 while time.monotonic()<end:
  run.pump(0.005,drain_stdout=False)
  plain=tr.ANSI.sub(b'',run.terminal).replace(b'\x1b7',b'').replace(b'\x1b8',b'')
  if plain.endswith(b'> sta'):break
 else:raise AssertionError('partial sta was not painted before cancellation')
 partial_painted_at=len(run.terminal);elapsed=time.monotonic()-start
 tr.require(elapsed<0.45,'setup missed pre-stall cancellation interval')
 run.shutdown_started=time.monotonic();os.kill(run.rack_pid,signal.SIGINT)
 witness=strict_cleanup();report=run.finish(drain_stdout=False,expected_exit=1)
 tr.require(len(run.stdout)==0,'stdout read barrier violated before exit')
 tail=bytes(run.terminal[partial_painted_at:])
 tr.require(b'change=Reset' in tail,'cleanup Reset watch was not visibly delivered after partial input')
 tr.require(b'watch page remained unacknowledged' not in tail,'final watch ACK debt was not drained')
 run.pump(0.05,drain_stdout=True)
 tr.require(bytes(run.stdout)==bytes(run.prefilled),'product bytes escaped held full pipe')
 report.update({'scope':'independent BT05 combined current-contract witness','source':'4ff5a4e3136c6c4146d7262c09048c7de49ca908','partial':'sta','partial_painted_before_signal':True,'parent_sigint_seconds_after_play':elapsed,'reset_watch_after_partial':True,'stdout_unread_through_exit':True,'strict_parent_live_cleanup':witness,'binary_sha256':hashlib.sha256(tr.BINARY.read_bytes()).hexdigest()})
 print(json.dumps(report,sort_keys=True))
except BaseException as e:
 report.update({'failure':repr(e),'rack_pid':run.rack_pid,'rack_state_at_failure':state(),'exit_at_capture':run.process.poll(),'terminal_tail':bytes(run.terminal[-2000:]).decode('ascii','backslashreplace')});print(json.dumps(report,sort_keys=True));raise
finally:
 (out/'combined-watch-cancel.json').write_text(json.dumps(report,indent=2))
 (out/'combined-watch-cancel.terminal.bin').write_bytes(run.terminal)
 (out/'combined-watch-cancel.stdout.bin').write_bytes(run.stdout)
 run.close()
