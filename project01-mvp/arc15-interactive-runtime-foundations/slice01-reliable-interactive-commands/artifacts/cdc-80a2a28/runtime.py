import sys,importlib.util,pathlib,hashlib,json,time,inspect
sys.dont_write_bytecode=True
root=pathlib.Path("/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations")
p=root/"crates/oxurack/examples/rack_live/pty_regression.py"
s=importlib.util.spec_from_file_location("livepty",p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
print(json.dumps({"source":"80a2a284d2e79b769fc4c7525d0c3f26c64ff6b2","binary_sha256":hashlib.sha256(m.BINARY.read_bytes()).hexdigest(),"script_sha256":hashlib.sha256(p.read_bytes()).hexdigest()}),flush=True)
for name in ["run_pipe_cases","run_note_save_fresh_load","run_ordinary_tty_and_completion","run_partial_eof_and_interrupt","run_reap_restore_witness","run_sample_fixture","run_controlled_full_book_tty","run_failed_paint_has_no_ack","run_child_sigint_uses_urgent_cancel"]:
 start=time.monotonic();print("BEGIN "+name,flush=True);getattr(m,name)();print(json.dumps({"case":name,"result":"pass","seconds":time.monotonic()-start}),flush=True)
