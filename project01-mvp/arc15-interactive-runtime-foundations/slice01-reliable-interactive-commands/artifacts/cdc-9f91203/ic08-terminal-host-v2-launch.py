import os,sys
pid=os.fork()
if pid==0: os.execv(sys.executable,[sys.executable,'/tmp/oxurack-arc15-cdc-ic08-9f91203-terminal-host-v2.py'])
_,status=os.waitpid(pid,0)
raise SystemExit(os.waitstatus_to_exitcode(status))
