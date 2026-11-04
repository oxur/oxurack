import subprocess,os,pathlib,time,json,re,hashlib
root=pathlib.Path("/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations")
out=pathlib.Path(__file__).parent
commands=[("workspace-host",["make","test"]),("default-before-canonical",["cargo","build","--locked","-p","oxurack","--example","rack-live"]),("canonical-host",["python3","crates/oxurack/examples/rack_live/pty_regression.py"]),("default-before-trace",["cargo","build","--locked","-p","oxurack","--example","rack-live"]),("trace-host",["python3","crates/oxurack/examples/rack_live/trace_regression.py"])]
for name,argv in commands:
 env=os.environ.copy();env["PYTHONDONTWRITEBYTECODE"]="1"
 env["OXURACK_TRACE_RECEIPT_DIR"]=str(out/"trace-host-receipts")
 start=time.monotonic();log=out/(name+".log")
 before=hashlib.sha256((root/"target/debug/examples/rack-live").read_bytes()).hexdigest()
 with log.open("w") as f:r=subprocess.run(argv,cwd=root,env=env,stdin=subprocess.DEVNULL,stdout=f,stderr=subprocess.STDOUT)
 raw=log.read_text();rows=re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored",raw)
 receipt={"source":subprocess.check_output(["git","rev-parse","HEAD"],cwd=root,text=True).strip(),"name":name,"argv":argv,"exit":r.returncode,"seconds":round(time.monotonic()-start,3),"test_rows":rows,"binary_sha256_before":before,"log":str(log),"log_sha256":hashlib.sha256(log.read_bytes()).hexdigest()}
 with (out/"host-gates.jsonl").open("a") as f:f.write(json.dumps(receipt)+"\n")
 print(json.dumps(receipt),flush=True)
 if r.returncode:print(raw[-4000:],flush=True)
