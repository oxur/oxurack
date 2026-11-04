import subprocess,sys,json,time,hashlib,os
from pathlib import Path
out=Path(__file__).parent;binary=out/'probe-target/debug/examples/rack-live'
pro=out/'probe-source/crates/oxurack/examples/rack_live'
code=f"import sys,importlib.util,pathlib;sys.path.insert(0,{str(pro)!r});spec=importlib.util.spec_from_file_location('old_negative',{str(out/'old-negative-harness.py')!r});m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m);m.BINARY=pathlib.Path({str(binary)!r});m.PATCH=pathlib.Path({str(out/'old-ae13d66/crates/oxurack/examples/patches/turing-machine-lfo.ron')!r});m.run_foreground_no_result_host()"

start=time.monotonic();env=os.environ.copy();env['PYTHONDONTWRITEBYTECODE']='1'
r=subprocess.run([sys.executable,'-c',code],stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=env,timeout=9)
(out/'old-independent.stdout').write_bytes(r.stdout);(out/'old-independent.stderr').write_bytes(r.stderr)
record=dict(source='ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca',binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),exit=r.returncode,measured_total_seconds=time.monotonic()-start,expected_negative=r.returncode==1 and b'rack remained alive after' in r.stderr,method='current0a no-result oracle on fresh pinned-old source build; test-owned metadata and post-failure cleanup-timeout adaptation; X untouched')
(out/'old-independent.json').write_text(json.dumps(record,indent=2));print(json.dumps(record),flush=True);print(r.stdout.decode(),r.stderr.decode())
