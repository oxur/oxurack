import importlib.util,pathlib,inspect,sys,json,hashlib
sys.dont_write_bytecode=True
path=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/crates/oxurack/examples/rack_live/pty_regression.py')
spec=importlib.util.spec_from_file_location('livepty',path);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
source=inspect.getsource(m.run_child_sigint_uses_urgent_cancel)
source=source.replace('def run_child_sigint_uses_urgent_cancel()', 'def run_cdc_signal_paint()')
a='        os.write(master, b"status")\n        os.kill(process.pid, signal.SIGINT)'
b='''        os.write(master, b"status\\r")
        request = require_frame_pumping(data_reader, run, "accepted Request1")
        require(request == {"type": "request", "id": 1, "line": "status"}, f"unexpected Request1 {request!r}")
        run.pump(0.05)
        os.write(master, b"status")
        os.kill(process.pid, signal.SIGINT)'''
assert source.count(a)==1;source=source.replace(a,b)
a='        send_frame(control, {"type": "shutdown"})'
b='''        # A repeated raw Ctrl-C returns from read_line after SIGINT stopped admission.
        # Existing retained result1 must still require an actual paint before ACK.
        os.write(master, b"\\x03")
        for _ in range(4):
            run.pump(0.025)
        marker = b"CDC-RETAINED-RESULT-PAINT-219"
        start = len(run.terminal)
        send_frame(data, {"type": "protected", "id": 1, "status": "ok", "disposition": "completed", "text": marker.decode()})
        observed = []
        deadline = time.monotonic() + 0.7
        acked = False
        while time.monotonic() < deadline:
            message = control_reader.receive(0.02)
            run.pump(0)
            if message is not None:
                observed.append(message)
                if message == {"type": "paint_ack", "id": 1}:
                    acked = True
                    break
        painted = marker in bytes(run.terminal[start:])
        print(json.dumps({"source":"80a2a284d2e79b769fc4c7525d0c3f26c64ff6b2", "binary_sha256":hashlib.sha256(BINARY.read_bytes()).hexdigest(), "event":"retained-result-after-interrupt", "acked":acked, "marker_observed":painted, "controls":observed}), flush=True)
        false_ack = acked and not painted
        if acked:
            # Return credit only as owned fixture cleanup after preserving the verdict.
            send_frame(control, {"type":"paint_ack", "id":1})
        send_frame(control, {"type": "shutdown"})'''
assert source.count(a)==1;source=source.replace(a,b)
a='        print("controlled child SIGINT:'
assert source.count(a)==1
source=source.replace(a,'        require(not false_ack, "actual PaintAck1 arrived without rendering its retained result after interrupt")\n'+a)
m.__dict__.update(json=json,hashlib=hashlib)
exec(compile(source,str(path)+' [CDC signal-paint derivative]','exec'),m.__dict__)
m.run_cdc_signal_paint()
