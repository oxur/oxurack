# Correction03 final runtime receipt — 2026-11-03 local

Source before commit: X branch `codex/arc15-interactive-runtime-foundations`,
base `80a2a284d2e79b769fc4c7525d0c3f26c64ff6b2`, final tracked delta exactly
the five paths allowed by `cc-prompt-iteration03.md`. Normal default
`target/debug/examples/rack-live` SHA256:
`79754c06187993a798133aa39060b280660f6b33f75fa90f17e5f8eb279616b6`.
Final command: `python3 crates/oxurack/examples/rack_live/pty_regression.py`
from X, unchanged bytes from the final harness edit, executed through the
already authorized actual-host retry because restricted Unix socket binds
return EPERM. Exit0.

## Final supported default case set

- Pipe EOF: valid unterminated final `status` delivered; 12/12 ordered 8192-byte
  requests completed across the64KiB pump; stdout empty.
- Pipe burst: 64/64 alternating `help`/`status` requests from one write.
- Pipe watch: final `ParameterChanged`, then cleanup `Reset { source: DirectApi }`
  delivered before EOF.
- Public persistence: set, authored note, save, then fresh-process get/list.
- TTY completion: actual `get tm_main inversion_probability` submitted by the
  existing module/parameter menu; result and quit rendered.
- Empty-buffer Ctrl-D and raw Ctrl-C with a partial mutation both exited
  cleanly; the interrupted mutation was not submitted.
- Ordinary cleanup: helper PID34469 absent after reap, parent PID34468 remained
  alive, full master termios equality true, measured parent linger154.0ms, exit0.
- Supported unread-output host: host/rack/helper PIDs34472/34473/34475 shared
  SID/PGID/foreground34472; rack was not session leader. This host's observed
  TIOCOUTQ was1024 before and after. Direct parent SIGINT with PTY output
  unread returned parent exit1 in1701.1ms including the separate150ms hook.
  Helper and owned directory were absent; full termios matched while the parent
  remained alive and after exit. No PTY drain or external kill counted as
  success. The queue observation is local to this host.
- Sample300 fixture: real `ParameterChanged` at sample300 repainted while `sta`
  remained partial, exact `status` returned0.5, stdout contained four strict
  MIDI rows.
- Controlled helper: 32 ordered requests; line33 remained pending without ID
  advance; child paint ACK alone returned no parent credit; parent ACK permitted
  exactly one retry; full-book Ctrl-C canceled the partial line; remaining32
  outcomes were painted/ACKed; helper exit0, stdout empty, full termios equal.
- Failed paint: actual Request1, then stderr closed before Protected1; helper
  exit1, no PaintAck1, stdout empty, full state restored. IPC controls were
  Cancel `editor_error: Broken pipe (os error 32)` then Fatal with the same
  reason.
- Child SIGINT: Request1 retained, partial mutation not admitted, urgent Cancel
  observed, repeated raw Ctrl-C did not admit the partial line, unique
  `CDC-CORRECTION03-PAINTED-PROTECTED-1` marker was visible before PaintAck1,
  parent credit was returned, Shutdown then helper exit0, stdout empty and full
  termios equal.
- Healthy Fatal: Ready/Hello/credits established, bounded unique reason was
  visible on the TTY after cleanup, helper exit1, stdout empty and full state
  restored. This is helper presentation evidence, not a rack-execution or
  human-receipt claim.

The default command intentionally does not run the historical self-session-
leader blocked-output boundary. It remains available only through
`--session-leader-boundary`; the earlier failed attempt remains in prior
iteration artifacts and was not repeated. IC08 is not accepted by this receipt.

## Preserved execution chronology

1. First correction03 focused compile failed with Rust `E0382`: `break_signal`
   was moved into the Reedline callback and then read by the outer TTY loop.
   Applied the compiler-prescribed `Arc::clone` for callback ownership. The
   next `cargo test --locked -p oxurack --example rack-live` passed74/74.
2. First restricted canonical regression stopped before its first pipe case:
   data-socket bind returned `Operation not permitted (os error 1)`. The
   unchanged actual-host retry passed the ordinary cases but stopped at
   `os.setsid()` with `PermissionError` because the harness process was already
   a process-group leader. This was fixture setup, before hosted rack launch.
3. Moved the existing hosted fixture into a private fork child. Its next full
   run passed ordinary pipe/TTY/sample/credit/failure cases and stopped in the
   new Fatal fixture's readiness matcher: Reedline's completed empty prompt
   included terminal cursor-save/restore bytes `ESC 7`/`ESC 8` that the old CSI
   matcher did not remove. The prompt itself was present; no Fatal was sent.
4. After narrowing the prompt matcher, an isolated healthy-Fatal run found
   `\x1b[6n` cursor-position queries in stdout under `TERM=xterm-256color`.
   The fixture now uses the same `TERM=dumb` setup as existing controlled
   helpers. The next isolated Fatal proof passed with the exact reason on the
   TTY, exit1, stdout empty and full termios equality.
5. The first coherent default script then passed all cases; fork-child
   `os._exit` discarded its buffered host-success line, while the wrapper did
   observe host exit0. Added a stdout flush immediately before fork, without
   changing the scenario or product. The final coherent run above captures all
   host identities and results and exits0.

Earlier correction01/02 failures remain byte-preserved in their original
artifacts. None of the failed attempts above is counted as a product pass or
silently removed from chronology.
