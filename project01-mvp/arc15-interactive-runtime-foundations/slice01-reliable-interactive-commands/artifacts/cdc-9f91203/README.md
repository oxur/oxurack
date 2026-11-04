# Independent CDC evidence at 9f91203

Author: `/root/cdc_slice02`, configured gpt-6.1-sol/high; CC implementation is
`/root/cdc_slice02/arc15_slice01_cc`, configured gpt-6-luna/high. Actual backend
beyond selected settings is unknown. These are CDC-executed checks,2026-11-03
America/Chicago /2026-11-04 UTC. Parent is coordination only. No product repair,
endpoint, main mutation or source-index edit occurred during review.

Source:9f91203134eaa570761e39ce53c942fc2f19869f, dedicated Arc15 worktree/branch.
Planning input:dd29dfa9fbc7bd3d168ddf01a8096362fa9ff563. Initial and correction01
prompts remain unchanged. `inventory.json` records original temporary paths,
byte counts and SHA256s for all17 retained original files. This README is an
interpretive index, not a replacement for the original observations.

## Commands and exact coverage

`native-driver.py` retains the actual command/environment driver, including
RUSTDOCFLAGS=-D warnings. `native-receipts.jsonl` preserves actual argv, source, UTC start, elapsed,
permission, exit and every test-result population for the required native matrix.
Core all-features479 total including docs; graph69; facade all-targets270 default
and268 no-default. Both rack-live builds, MIDI example build, make lint, strict
all-feature/all-target Clippy, warning-denying docs, diff and Python syntax pass.
The generated Python cache was removed exactly after use.

`make-test-restricted.log` is the actual use_default `make test`: exit2,
RT146 passed/4 CoreMIDI initialization failures/3 ignored. `make-test-host.log`
is the unchanged `make test` invocation with actual require_escalated: exit0,
1129 passed/0 failed/3 ignored across workspace tests/docs, RT150/0/3. No hardware
endpoint was selected. The old no-default unused_mut and block0.1.6 warning are
not suppressed. Raw remaining gate logs remain under the named temporary native
folder; their complete command/result projections are retained here.

`positive-driver.py` invoked the existing seven positive functions, not a new
product mode. `positive-runtime.log` records all seven passing on normal binary
SHA25612ef4c01e507d27851013ccaac735f2601b962db3dcdefff3b8b4568274a0081,
rebuilt after the native matrix. Actual host access was requested because local
socket bind restrictions were already established. It proves final-line EOF,
12 maximum lines,64 short lines, final watch, note/save/fresh process, ordinary
TTY/completion, empty Ctrl-D, partial Ctrl-C, real reap/full-termios/parent-live
witness, sample300 mutation/redraw/four MIDI rows, and full-book controlled peer.
It does not prove recovery, hardware timing or all future Arc07 completion.
The pipe64 case counts help/status responses; exact typed ID/payload order is
separately checked by the real controller and controlled-peer cases, not inferred
solely from those counts.

## IC08 failed observations and diagnostic controls

The pressure drivers used the earlier normal binary
ac40ed150cd198da69e23ad3a9c1e6a9f0c46e7f5018ef913350fecd6f0fc145 at the SAME
source/lock. Neither binary's receipt is relabeled as the other's. Rebuilding the
same source is not asserted to produce byte-identical executable bytes.

`ic08-driver.py` follows the existing pressure/cancel stimulus, adding only phase
observations after the4s unread deadline and bounded failure cleanup. The first
restricted command also printed its log with trailing cat, so the aggregate
shell exit0 is NOT a verifier pass: startup failed at socket bind EPERM before
the intended case. The host invocation ran the identical Python driver directly
and returned1. Its actual parent5676/helper5677, queued1024→1024, direct-parent
SIGINT,4.025s unread deadline, parent `?Es`, helper absent, directory absent and
full-termios inequality remain in `ic08-host.jsonl`. Only after declaring failure
did the harness drain the master: parent then exited1 and equality returned,
without external kill. Reader release is diagnostic cleanup, not recovery proof.
1024 is an observed queued count, not a proven universal capacity or stack-level
proof of where the painter blocked.

`ic08-observer-driver.py` retained a non-reading slave observer; its host run
also failed after4.013s with `?Es`, no owned directory and unequal termios.
Reader release then permitted exit1/equality. This rejects the specific
last-observer-descriptor hypothesis; no unchanged pressure loop followed.

The terminal-host controls create a separate Python controlling session host;
rack-live is its child rather than the session leader. Baseline termios is
captured before rack-live starts. First host5919/rack5922/helper5923 (rack SID5919)
exited rack-live1 in1.527s while the master remained unread, but equality still
failed. Outer wrapper exit255 is retained; it is not rack-live's exit status.
The v2 control prospectively changed host SIGHUP handling, cleanup pumping and
field logging; it is NOT an identical retry. Host5999/rack6000/helper6001
(rack SID5999) exited rack-live1 in1.511s, still unread and no external kill.
Every field matches baseline except c_lflag1483→536872395: PENDIN0x20000000.
Both master and retained slave agree. Outer v2 exit1 is preserved. Actual
foreground PGID was NOT measured in these controls; permanent regression must
measure host/rack/helper SID/PGID and tcgetpgrp before accepting that substrate.
Neither terminal-host run passes IC08 or full restoration.

Directory removal alone does NOT prove verified restoration: supervisor Drop
currently ignores a restoration error before removing paths. CDC's earlier
message overclaimed that implication and was corrected before any acceptance.

## Primary semantics and scope limits

Host: macOS15.7.9; Darwin24.6.0,
`xnu-11417.140.69.711.44~1/RELEASE_ARM64_T6000`. Local `man ps` defines E as a
process trying to exit; local `man 2 _exit` documents descriptor-close/output-drain
delays during exit, when the dying process cannot be killed. These manuals do
not identify an exact blocked kernel stack in our processes.

Apple's published [kern_exit.c at xnu-11417.140.69](https://github.com/apple-oss-distributions/xnu/blob/xnu-11417.140.69/bsd/kern/kern_exit.c#L2077-L2124)
shows controlling-session-leader teardown draining its terminal with ttywait.
This published base family is not the exact patched host binary. The observed
session identities/exit state/control support a specific exit-boundary inference,
not a generalized kernel or Reedline defect or an accepted failed case.

Apple's published [tty.c](https://github.com/apple-oss-distributions/xnu/blob/xnu-11417.140.69/bsd/kern/tty.c#L1313-L1345)
sets/preserves PENDIN during canonical-mode transitions; its
[input-flush path](https://github.com/apple-oss-distributions/xnu/blob/xnu-11417.140.69/bsd/kern/tty.c#L1768-L1785)
clears that input state. Selected nix0.30.1 `sys/termios.rs:377–384,897–902` exposes
safe `tcflush(AsFd,FlushArg::TCIFLUSH)`. It discards received/unread input;
it does not flush output. Current guard merely sets attributes then compares.
The prescribed correction will discard only canceled unsubmitted terminal input
after actual helper reap and preserve exact full-state verification. No shared
output/MIDI flush, inherited O_NONBLOCK change, raw-worker detach or guarantee
amendment is authorized. The self-session-leader exit failures remain visible
OS-boundary evidence; supported foreground recovery still needs a fresh pass.
