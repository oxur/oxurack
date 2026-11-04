import importlib.util,pathlib,hashlib,time,json
p=pathlib.Path('/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/crates/oxurack/examples/rack_live/pty_regression.py')
s=importlib.util.spec_from_file_location('livepty',p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
print(json.dumps({'source':'9f91203134eaa570761e39ce53c942fc2f19869f','binary_sha256':hashlib.sha256(m.BINARY.read_bytes()).hexdigest()}),flush=True)
for name in ['run_pipe_cases','run_note_save_fresh_load','run_ordinary_tty_and_completion','run_partial_eof_and_interrupt','run_reap_restore_witness','run_sample_fixture','run_controlled_full_book_tty']:
 t=time.monotonic();print('BEGIN '+name,flush=True);getattr(m,name)();print(json.dumps({'case':name,'elapsed':time.monotonic()-t,'result':'pass'}),flush=True)
