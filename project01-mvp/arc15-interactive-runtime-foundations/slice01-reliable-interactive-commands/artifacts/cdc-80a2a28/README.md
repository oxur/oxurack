# CDC correction02 review evidence — 2026-11-03 local

Independent author: /root/cdc_slice02, selected CDC gpt-6.1-sol/high. CC is
/root/cdc_slice02/arc15_slice01_cc, selected gpt-6-luna/high; backend beyond
settings is unknown. Parent coordinates only. Candidate
80a2a284d2e79b769fc4c7525d0c3f26c64ff6b2, returned planning
8dceb27c07195543f6f38c1971eaa607aae12655. Source remained stable/read-only;
CDC made no product repair. The inventory retains all24 original temporary
files byte-for-byte, with sizes/SHA256; README/inventory are interpretive indexes.
No protected original audit, generated executable or hardware endpoint is included.

## Actual fresh commands and results

`python3 /tmp/oxurack-arc15-cdc-c02-20261103/gates.py` ran from X. Its ten
subprocess commands/env, source identity, actual exits, test populations and
raw log hashes are in gates.py/gates.jsonl and the ten named logs. All exit0:
facade all-targets276 default/274 no-default (rack-live74 in each), executable
and compile-fail doctests1+3, no-default rack build, MIDI build, make lint,
strict all-feature/all-target workspace Clippy, RUSTDOCFLAGS='-D warnings' docs,
normal default rack rebuild, and diff check. The final binary SHA256 is
bd809c934d21057c225d0c0921c06ee3da3b99a7cff007be609ab388fdd2f728.
Existing no-default unused_mut and block0.1.6 notices remain visible.
A separate committed-range `git diff --check 9f91203..80a2a28` also exit0.

`python3 /tmp/oxurack-arc15-cdc-c02-20261103/runtime.py` first exited1:
child data-socket bind EPERM in the restricted environment. The unchanged
actual require_escalated host invocation exited0. Both logs are retained.
Nine current product functions pass, including real pipe/fresh-process/TTY,
sample300 partial repaint with four nonempty strict MIDI rows, 32/33 credits,
failed paint exit1/no ACK and child SIGINT-to-parent-Shutdown. Parent-live
ordinary restoration linger measured150.5ms. These are software/private-PTY
checks, not hardware timing or human-receipt evidence.

The critical command was `python3 project01-mvp/arc15-interactive-runtime-foundations/slice01-reliable-interactive-commands/artifacts/cc-iteration02/critical-terminal-host.py`
from W. Its original script remains in the CC artifact directory (SHA256
c4392ba068f07617856f3a77636df375ecfd697be341390ba34a316d3c36752d).
The restricted run exited1 specifically at `ps` process inspection EPERM,
after the rack launch and before the stimulus. This was not approval-review
rejection. That exact owned rack PID25414 was later confirmed absent with
host `ps -p 25414 -o pid=,ppid=,stat=,command=` (exit1, empty output).
The unchanged actual host invocation exited0. Host25454/rack25455/helper25456
share measured SID/PGID/foreground25454, rack is not session leader, baseline
predates rack startup, queue count1024 stays unread. Direct parent SIGINT is
followed by full state equality while rack lives after helper reap, then
exit1 at1675.779ms including the150ms fixture. No external drain/kill. The
JSONL contains complete original measurements. Original9f session-leader
failures remain historical; this is neither their rerun nor a universal OS claim.
The current shipped regression still defaults to that known failing boundary;
passing this separate artifact does not discharge the required default wiring.

## Reproduced current defects, not expected capability passes

`signal-paint.py` is a small derivative of the CURRENT controlled child-SIGINT
fixture (source is extracted from the pinned product script). It adds actual
Request1 before cancellation, child SIGINT with a partial line, repeated raw
Ctrl-C, then one retained unique Protected1 result. Actual host exit1 is its
assertion AFTER ordinary owned fixture shutdown/full-state checks: PaintAck1
arrives although CDC-RETAINED-RESULT-PAINT-219 never appeared on the drained
TTY. Returned parent credit is fixture cleanup after preserving that verdict,
not delivery proof. The restricted bind failure and unchanged host failure are
separate logs. The source cause is manual TtyCallback::idle outside Reedline's
paint loop after interrupt. No pressure or physical-MIDI claim is made.

`healthy-fatal.py` derives the same existing fixture to send one unique bounded
parent Fatal reason to a healthy frontend. The helper exits1, stdout remains
empty and full termios equals baseline, but CDC-OWNED-FATAL-RESULT-627 is never
rendered; host assertion exits1. Its restricted bind failure is separate.
Source stores Fatal only in urgent.failure, then suppresses all helper main
error diagnostics. These failures are acceptance failures, not green negative
controls or universal library defects.

## Additional source and preservation checks

Unconditional bounded_startup_message/take_watch_page use helpers/caps and
BoundedReply gated to Unix or tests. The non-Unix normal fallback therefore
cannot resolve those names/types. This is source reachability proof; no Windows
cross-build is claimed. Installed targets were aarch64/x86_64 macOS,
x86_64 Linux GNU/musl and wasm; no Windows target was installed or added.

The final public pipe watch command used the actual binary/fixture with
`watch on\nset tm_main inversion_probability 0.75\n`, then EOF, from X via
subprocess.run(input=..., stdout=PIPE, stderr=PIPE, timeout=8). It exited0,
stdout0; final-watch.stderr retains its446 original bytes: ParameterChanged
starts at184, cleanup `change=Reset { source: DirectApi }` at410. The product's
permanent assertion currently checks only ParameterChanged and needs the already
assigned order assertion. The held-ACK Session test and overflow-range test also
need their two already-issued precise finishing assertions; no runtime defect
is inferred from those evidence gaps.

Native core479/graph69/workspace1129/0/3 and restricted RT146/4/3 stay at9f
and their original date in ../cdc-9f91203. Only seven private example/README
paths changed; libraries, RT/modules, manifests/lock/features and fixtures did
not. No broad unchanged host/native cycle was relabeled fresh. Current
cdc-verification.md supplies the actual row disposition; these receipts alone
are not acceptance, arc composition or permission to merge/push.

Planning structural check: initial `git diff --cached --check` exited2 only for
original blank EOF lines in facade-default.log, facade-no-default.log and
final-watch.stderr. Their exact original bytes/hashes are preserved. A normal
whitespace check excluding exactly those three raw witnesses checks every other
staged path; no product gate or evidence byte was changed to make it green.
