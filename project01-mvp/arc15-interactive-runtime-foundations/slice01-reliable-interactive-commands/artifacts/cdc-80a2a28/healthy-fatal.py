import importlib.util,pathlib,inspect,sys,json,hashlib
sys.dont_write_bytecode=True
path=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/crates/oxurack/examples/rack_live/pty_regression.py')
s=importlib.util.spec_from_file_location('livepty',path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
source=inspect.getsource(m.run_child_sigint_uses_urgent_cancel).replace('def run_child_sigint_uses_urgent_cancel()', 'def run_cdc_healthy_fatal()')
start=source.index('        os.write(master, b"status")')
end=source.index('        send_frame(control, {"type": "shutdown"})', start)
source=source[:start]+'''        marker = b"CDC-OWNED-FATAL-RESULT-627"
        send_frame(control, {"type":"fatal", "reason":marker.decode()})
'''+source[end:]
source=source.replace('require(process.returncode == 0,','require(process.returncode == 1,')
needle='        print("controlled child SIGINT:'
assert source.count(needle)==1
source=source.replace(needle,'''        observed = marker in bytes(run.terminal)
        print(json.dumps({"source":"80a2a284d2e79b769fc4c7525d0c3f26c64ff6b2", "binary_sha256":hashlib.sha256(BINARY.read_bytes()).hexdigest(), "event":"healthy-parent-Fatal", "marker_observed":observed, "child_exit":process.returncode, "stdout_bytes":len(trace), "full_termios_equal":termios.tcgetattr(master)==baseline}), flush=True)
        require(observed, "healthy child frontend did not render the parent's owned Fatal reason")
'''+needle)
m.__dict__.update(json=json,hashlib=hashlib)
exec(compile(source,str(path)+' [CDC healthy-Fatal derivative]','exec'),m.__dict__)
m.run_cdc_healthy_fatal()
