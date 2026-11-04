import importlib.util, pathlib, hashlib, json, time, os, signal, subprocess, termios, datetime
script = pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/crates/oxurack/examples/rack_live/pty_regression.py')
spec=importlib.util.spec_from_file_location('livepty',script); m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
def emit(event, **fields): print(json.dumps({'event':event,'at':time.monotonic(),**fields}), flush=True)
def phases(run, child):
    state=subprocess.run(['ps','-p',f'{run.process.pid},{child}','-o','pid=,ppid=,stat=,wchan=,comm='],capture_output=True,text=True,timeout=2)
    return dict(baseline=repr(run.baseline),actual_master=repr(termios.tcgetattr(run.master)),actual_slave=repr(termios.tcgetattr(run.observer_slave)),parent_code=run.process.poll(),processes=state.stdout,ps_stderr=state.stderr,owned_dirs=[str(p) for p in pathlib.Path('/tmp').glob(f'oxurack-ui-{run.process.pid}-*')],termios_equal=termios.tcgetattr(run.master)==run.baseline,queued=m.queued_tty_bytes(run.master))
emit('identity',utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),observer_slave_retained=True,terminal_host_control=True,source='9f91203134eaa570761e39ce53c942fc2f19869f',binary_sha256=hashlib.sha256(m.BINARY.read_bytes()).hexdigest())

class ObserverPtyRun(m.PtyRun):
    def __init__(self, **extra):
        import fcntl, pty
        self.master, self.observer_slave = pty.openpty()
        self.baseline = termios.tcgetattr(self.master)
        os.setsid()
        fcntl.ioctl(self.observer_slave, termios.TIOCSCTTY, 0)
        self.process = subprocess.Popen([str(m.BINARY), '--patch', str(m.PATCH)], stdin=self.observer_slave, stdout=subprocess.PIPE, stderr=self.observer_slave, env=m.base_env(**extra), close_fds=True)
        signal.signal(signal.SIGHUP,signal.SIG_IGN)
        os.set_blocking(self.master,False)
        os.set_blocking(self.process.stdout.fileno(),False)
        self.terminal=bytearray(); self.trace=bytearray()
m.PtyRun=ObserverPtyRun

run=None; child=None; external_kill=False; passed=False
try:
    run=m.PtyRun(); run.wait_prompt()
    children=[pid for pid,ppid,cmd in m.process_rows() if ppid==run.process.pid and '--editor-worker' in cmd]
    m.require(len(children)==1,f'expected one helper: {children}'); child=children[0]
    emit('ready',parent=run.process.pid,helper=child,host_pid=os.getpid(),rack_session=os.getsid(run.process.pid))
    run.send(b'help\r'); end=time.monotonic()+0.5
    while m.queued_tty_bytes(run.master)<1024 and time.monotonic()<end: time.sleep(.01)
    before=m.queued_tty_bytes(run.master); time.sleep(.1); after=m.queued_tty_bytes(run.master)
    emit('queued_observation',before=before,after=after)
    m.require(before>=1024 and after==before,'did not reproduce issued queued-output precondition')
    m.require(run.process.poll() is None and child in [pid for pid,_,_ in m.process_rows()],'helper exited before parent cancel')
    time.sleep(.8); cancel_at=time.monotonic(); os.kill(run.process.pid,signal.SIGINT); emit('parent_sigint',parent=run.process.pid)
    while run.process.poll() is None and time.monotonic()-cancel_at<4: time.sleep(.02)
    emit('unread_deadline',elapsed=time.monotonic()-cancel_at,**phases(run,child))
    passed=run.process.poll() is not None and run.process.returncode!=0 and child not in [pid for pid,_,_ in m.process_rows()] and termios.tcgetattr(run.master)==run.baseline
    emit('issued_recovery_verdict',passed=passed,external_reader_release=False,external_kill=False)
except Exception as exc:
    emit('attempt_error',type=type(exc).__name__,message=str(exc))
finally:
    if run is not None:
        if run.process.poll() is None:
            release_at=time.monotonic(); emit('failure_cleanup_reader_release')
            while run.process.poll() is None and time.monotonic()-release_at<1:
                run.pump(.01)
            emit('after_reader_release',elapsed=time.monotonic()-release_at,**phases(run,child))
        if run.process.poll() is None:
            external_kill=True; emit('external_cleanup_sigkill',group=run.process.pid)
            try: os.kill(run.process.pid,signal.SIGKILL); os.kill(child,signal.SIGKILL)
            except ProcessLookupError: pass
            end=time.monotonic()+1
            while run.process.poll() is None and time.monotonic()<end: run.pump(.01)
        for _ in range(20): run.pump(.01)
        emit('final_cleanup',parent_code=run.process.poll(),external_kill=external_kill,termios_equal=termios.tcgetattr(run.master)==run.baseline,trace_bytes=len(run.trace),trace_is_midi=m.MIDI_TRACE.fullmatch(run.trace) is not None,terminal_tail=bytes(run.terminal[-1600:]).decode('utf8','backslashreplace'))
        os.close(run.observer_slave)
        os.close(run.master)
raise SystemExit(0 if passed else 1)
