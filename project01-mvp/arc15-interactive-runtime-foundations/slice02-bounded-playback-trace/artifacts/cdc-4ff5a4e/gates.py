import subprocess,os,pathlib,time,json,re,hashlib
root=pathlib.Path("/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations")
out=pathlib.Path(__file__).parent
commands=[("core",["cargo","test","--locked","-p","oxurack-core","--all-features"]),("graph",["cargo","test","--locked","-p","oxurack-graph"]),("workspace-restricted",["make","test"]),("facade-default",["cargo","test","--locked","-p","oxurack","--all-targets"]),("facade-no-default",["cargo","test","--locked","-p","oxurack","--no-default-features","--all-targets"]),("doctests",["cargo","test","--locked","-p","oxurack","--doc"]),("rack-no-default",["cargo","build","--locked","-p","oxurack","--no-default-features","--example","rack-live"]),("midi-build",["cargo","build","--locked","-p","oxurack","--example","turing-machine-midi"]),("lint",["make","lint"]),("strict-clippy",["cargo","clippy","--locked","--all-features","--workspace","--all-targets","--","-D","warnings"]),("strict-docs",["cargo","doc","--locked","--workspace","--all-features","--no-deps"]),("rack-default-final",["cargo","build","--locked","-p","oxurack","--example","rack-live"]),("diff-check",["git","diff","--check"])]
for name,argv in commands:
 env=os.environ.copy()
 if name=="strict-docs":env["RUSTDOCFLAGS"]="-D warnings"
 start=time.monotonic();log=out/(name+".log")
 with log.open("w") as f:r=subprocess.run(argv,cwd=root,env=env,stdin=subprocess.DEVNULL,stdout=f,stderr=subprocess.STDOUT)
 raw=log.read_text();rows=re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored",raw)
 receipt={"source":subprocess.check_output(["git","rev-parse","HEAD"],cwd=root,text=True).strip(),"name":name,"argv":argv,"exit":r.returncode,"seconds":round(time.monotonic()-start,3),"test_rows":rows,"log":str(log),"log_sha256":hashlib.sha256(log.read_bytes()).hexdigest()}
 with (out/"gates.jsonl").open("a") as f:f.write(json.dumps(receipt)+"\n")
 print(json.dumps(receipt),flush=True)
 if r.returncode:print(raw[-5000:],flush=True)
