# CC correction01 — decouple admission, rendering and cancellation

This is an implementation correction within Arc15/01, not a new investigation.
Source checkpoint: 189edb9ba54b7c694b1f4036a93c0cd8b3e80ee2 on
codex/arc15-interactive-runtime-foundations in
/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations (X).
The checkpoint is incomplete and unaccepted. All ten IC rows and seven arc rows
remain open. This correction becomes 1/5 when executed; no earlier attempt,
failure, context recovery or correction budget is erased.

CDC /root/cdc_slice02 authors and independently reviews, selected gpt-6.1-sol/high.
Resume the SAME CC /root/cdc_slice02/arc15_slice01_cc, selected
gpt-6-luna/high, initially fork_none. Parent coordinates only. Actual backend
identity beyond tool settings is unknown. No fallback or additional contributor.
Duncan's whole-Arc15 authority and supervised-process Option A remain approved.
No model question, main/PoC merge, push, PR, endpoint, release, Arc07 work or
new inquiry is authorized. The old research timer is closed, not reset.

## Current contract and reading before dependent edits

The initial cc-prompt.md is immutable historical authority except for the
explicit D1/D2 refinement below and in the dated current section of slice-plan.md.
All its unchanged preservation, byte limits, ten-row criteria, source allowlist,
native gates, lifecycle deadlines and return requirements still bind.

Read in bounded chunks, inspect each output and recover omitted portions before
dependent work. Record actual extents and a source-cited readback in the existing
slice-plan execution notes. Hashes and old summaries do not establish reading.

| Order | Required material | Exact scope and purpose |
| --- | --- | --- |
| 1 | This prompt, sibling slice-plan.md and ledger.md | Required-full, including current refinement and preserved execution history. |
| 2 | Sibling cc-prompt.md; cdc-verification.md | Required-full. Distinguish original recipe, current amendment, source findings, attested runs and open verdict. |
| 3 | Parent arc-plan.md | Required-sections: Autonomous execution authorization; D2 Option A approved; Current D1/D2 correction01; Decisions required; Ownership transfer and return; Acceptance and composition. |
| 4 | W/AGENTS.md; P/project-plan.md | Required-sections: current Arc15 continuation; current direction and delivery roadmap. Revalidate exact W/X ownership and protected main/S/I/audit. |
| 5 | X source at 189edb9 | editor.rs and protocol.rs required-full; supervisor.rs SocketPump, spawn, send/pump/take_events, terminal guard, graceful/forced/startup cleanup and Drop in full; control.rs run_supervised, completion_snapshot, finish_owner, take_watch_page and actual typed handler/retention tests in full; rack-live.rs run/main and cfg wiring in full; input.rs fallback parser/Reader/shutdown in full. Read changed integration callers before edits. |
| 6 | Pinned Reedline 0.52.1 source under /tmp/oxurack-reedline-research-20261102-df0rhu0q/reedline-0.52.1 | Required-full src/edit_mode/base.rs; required-sections emacs.rs default bindings and complete EditMode implementation; enums.rs1008–end complete event/raw-event definitions and implementations; prompt/base.rs268–305 trait and prompt/default.rs complete Prompt/Default implementations; engine.rs283–301,883–889,1040–1066 and1086–1200 repaint/barrier; lib.rs278–324 re-exports. Reload external printer/painter if lost. |
| 7 | Installed skills under /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills | Required-sections engineering-methods/guides/07-implementation-prompt-authoring.md current intake/correction/readiness contract; rust-guidelines/guides/07-concurrency-async.md CA-01–CA-10, guides/04-ownership-borrowing.md OB-17, guides/03-error-handling.md EH-01; retain original CLI-27/43 and contextual BrokenPipe exception. Testing/work-verification/PM iteration and closing guides still apply; reload lost required context before use. |
| 8 | X turing_machine_midi/playback.rs | Required-sections1–168 (actual Session send/finish/cleanup), complete finish_orders_cleanup_attempts_continues_and_is_idempotent test444–488. Earlier intake's “444–?” is qualified history, not a complete range receipt; recover it now without backdating. |

W is /Users/oubiwann/lab/oxur/oxurack/.worktrees/planning; P=W/project01-mvp.
CDC owns W/index through issue. After dispatch CC solely owns X source/index and
only this slice's execution notes, proposed ledger, closing-report and artifacts.
No simultaneous W writer. Main5bca1aa, S9b593c2 and research I7f0ab22 remain
protected. Preserve the original untracked audit. The declared generated Python
cache is doer-owned, unstaged; remove only that exact generated file if needed
for clean handback, never blanket-clean.

## Source findings and precise decisions

The preliminary CDC record is OPEN, not an acceptance. Earlier 64/64 and positive
PTY runs are doer-attested at their actual pre-correction states. No current
runtime claim is retained as independently accepted.

1. The initial implementation kept parent stderr and final eprintln paths;
   those were repaired before the checkpoint. Preserve that repair, child-only
   successful startup notices and no parent live fallback.
2. The held source had unbounded Child::wait in Drop/startup failure, id0 startup
   entering ACK deadlines, retain mistaken for publication, early cleanup bypasses,
   ambient temp_dir and missing non-Unix fallback. Some checkpoint repairs are
   already present. Verify and complete them; do not recreate fixed defects.
3. The helper owns pipe input in the implementation, contrary to the initial
   parent-reader recipe. CDC NOW selects helper-owned Unix pipe input as an
   ordinary refinement of approved Option A: it shares input/credit behavior with
   TTY and removes a parent reader lifetime. This is a dated post-implementation
   decision, not an Operator answer or original conformance claim. Parent remains
   sole rack/App/Session/native sender. Non-Unix retains the existing line path.
4. That refinement requires nonblocking admission. Current ChildIo::submit/reject
   use blocking sends; run_pipe can parse many lines without rendering results.
   Credit exhaustion can therefore prevent the same thread from painting/ACKing.
   io_worker also performs blocking UI sends for StopAdmission/Shutdown, and its
   thread result can be lost by a failed try_send. Fix those actual interactions.

## Worked implementation spine

Private names may vary; ownership, bounds, ordering and visible behavior may not.
These sketches are design instructions, not claimed compiled drop-in code.

### 1. One child credit book and nonblocking submission

Use one child-local Arc<Mutex<CreditBook>> with initialized/stopped state,
checked next frontend ID and a set of at most 32 submitted IDs. InitialCredits { count: 32 }
initializes it once. Frontend reserves ID/capacity BEFORE nonblocking enqueue of
the owned Request/InputRejected into a bounded 32 queue. Hold the mutex only for
brief field updates and try_send, never for IO, paint, sleep or join.

    try_submit(line_or_rejection):
        validate payload byte bound
        lock child credit book
        if stopped or not initialized or 32 active: return Backpressured, retain input
        form next ID using checked arithmetic
        try_send owned message to bounded 32 queue
        on Full: no ID/count/state advance; retain input
        on success: record ID, advance next ID, return Submitted

Only a valid returned parent PaintAck removes that ID and frees one child credit.
Sending a paint ACK to the parent does NOT free it locally. Worker must not
decrement a second credit or assign a second ID. Preserve parent OutcomeCredits,
actual facade IDs/outcomes and the existing real-handler32/33 test.
Submitted-but-not-parent-admitted and parent-retained states remain distinct.
Unresolved submitted IDs at failed shutdown are explicit unknown delivery,
never successful discarded work.

Pipe parser: keep the 8192-byte line/oversized flag and 512-byte read chunk plus
cursor. Process completed lines only while try_submit can reserve capacity.
On Full retain the one current complete line and unread chunk suffix; stop
reading/parsing more stdin, but continue rendering UI, flushing ACK/control and
checking stop. Resume that same line in order when capacity returns. EOF delivers
the valid unterminated final line before ordered frontend_eof. CRLF, invalid
UTF8 and oversized-line recovery retain the original behavior.

TTY: keep read_line active for painting even when credits are full. Wrap the
existing Emacs EditMode. Delegate parse_event first; when capacity is unavailable,
replace submission events Enter/Submit/SubmitOrNewline (including nested
Multiple/UntilFound) with ReedlineEvent::None. Keep the edit buffer untouched.
Use a Prompt wrapper delegating DefaultPrompt except the indicator: ready is
"[ready]> " and full/not-ready is "[busy; edit retained]> ". This current prompt
state makes refusal visible without inventing another lossy message class.
On a capacity transition request an in-place repaint; do not break/re-enter the
editor or clear its buffer. Enter can be retried after readiness returns.
Pass CtrlC/CtrlD and ordinary edits through unchanged. No new grammar/keybinding,
external library or discarded entered command. Main submits only a successful
line with capacity; an unexpected race/full result retains that line and fails
explicitly, never drops it or invents a successful request.

Verified pinned API: EditMode::parse_event(ReedlineRawEvent)->ReedlineEvent and
edit_mode()->PromptEditMode. Delegate edit_mode to Emacs; leave the optional
mode-specific hook at its default for this single Emacs mode (its EventStatus
return type is not root-re-exported). ReedlineEvent has None, Enter, Submit,
SubmitOrNewline, Multiple and UntilFound. Reedline::repaint_signal() returns a
cloneable handle whose request_repaint() only sets its atomic flag; the input
loop consumes it before external printing without ending the edit.
The handle's type is not root-re-exported. Infer it locally and capture it in
an Arc<dyn Fn() + Send + Sync> stored as the child repaint callback, instead of
guessing a reedline::RepaintSignal import. Clone the callback under the short
book guard and call after releasing it. Install it before first read_line.
No direct crossterm dependency or guessed Signal variant.
This is admission backpressure, not Arc07's full editing/completion project.

### 2. Cancellation and worker completion cannot wait behind UI data

Use child-owned persistent stop-admission/shutdown flags plus bounded owned
first-failure/urgent-cancel state, outside the 32-result queue. Explicit Ctrl-C/
read/editor failure stops local admission immediately and records cancellation
without a blocking channel send. Worker prioritizes its retained cancel slot
over ordinary control backlog, preserving an already partial frame.
EOF remains the ordered drain case; do not weaken immediate interrupt priority.

Receiving StopAdmission/Shutdown/Fatal must set those shared states without
events.send on a full UI queue. Main/callback observes them independently.
Keep ACKs retained on Full; never silently lose a fatal error.
Return the worker's Result through its JoinHandle and aggregate it with frontend
failure at one run_worker epilogue. Stop must let the nonblocking worker exit
without waiting forever for an abandoned UI receiver. Unknown protected delivery
is an error, not a successful drain. Explicitly join normal workers; parent
forced process termination remains failed recovery, not graceful thread join.

Keep protected FIFO storage separate from one pending watch page, one snapshot,
and one bounded notice. Neither snapshots nor watch may consume protected-result
capacity. Preserve partial-frame storage; do not replace bytes already started.
TTY may coalesce only pending watch presentation with exact omitted ranges.
Pipe watch remains ordered: pause journal-page production when its bounded
pending presentation is occupied, rather than silently coalescing pipe records.
Canonical journal overflow still reports its real gap/recovery help.
Apply the 16384 serialized-byte snapshot limit, not just character/item counts;
deterministically remove excess sorted suggestions and set truncated. Never
cut a real ID into a nonexistent candidate: omit an unrepresentable whole token
and mark truncation. Never change stored patch data to satisfy a display budget.

### 3. Finish the existing bounded lifecycle implementation

Notice has no request ID, retained ticket, paint-credit ACK or ACK deadline.
Only complete protected-frame write tags mark parent publication; acknowledge
must reject a retained-but-unpublished slot. Repeated tags do not renew the first
2000ms deadline. Remove all unbounded Child::wait fallbacks, including Drop and
startup failure. Preserve actual reap before explicit TCSANOW/full verification,
the 1500ms outcome drain, 1000ms graceful wait and 500ms kill/reap limit.
Use /tmp/oxurack-ui-PID-NONCE,0700 and owned known-path cleanup.
Every run_supervised failure reaches common owner stop/reset/drain/Session.finish.
Use the SAME cleanup primitive in the legacy/non-Unix/test adapter.

No inherited FD flag changes, global redirection, parent stderr reporting,
raw/IPC thread detach, new fixture or optional runtime. Keep exactly the two
existing debug hooks, disabled by default/release. Trace/native/FS synchronous
limits remain honest Slice02 inputs. Combined raw Ctrl-C during blocked painting
is not proved by direct parent SIGINT; retain its Slice03/D4 obligation.

## Discriminating checks and stopping condition

| Existing rows | Required actual check | Rejects |
| --- | --- | --- |
| IC02–04 | Parent real-handler32/33, retained-unpublished ACK rejection, complete-write publication, one returned credit/replay/future; child book full leaves ID unchanged | Counter-only tests or retain-as-publication |
| IC02–04,07 | At least 64 short piped commands in ONE input chunk, actual ordered typed responses, EOF0 and empty stdout; continue UI/ACK service while input pauses | Current32-credit renderer/input deadlock; counts alone without ordered IDs/payloads |
| IC03,07 | Full child book: Enter keeps actual edit, busy prompt, no new ID; Ctrl-C still cancels. Controlled worker/UI full state cannot block shutdown/fatal propagation | Blocking send or silent lost line/fatal; do not call raw key same as OS signal |
| IC01,06–08 | Fresh existing finite PTY cases, healthy idle beyond2s, actual parent-live reap/full-termios witness, and existing unread-output + direct-parent-SIGINT case | id0 false timeout, false graceful recovery, wrapper/late-state-only proof |
| IC04–05 | Exact serialized snapshot cap with escaped/Unicode candidates; typed queue separation; existing watch gap/coalescing and old21/22 oracles | Character-count cap or watch stealing result slots |
| IC07–10 | Shared cleanup/recording Session with pending note; existing nonempty1000 continuation/2000 fresh+negative control; note/save/new-process route | Green legacy tests that bypass production cleanup or vacuous music |

Concrete pipe specimen: send ("help\nstatus\n" repeated 32 times),384 bytes,
in one input write. Assert 64 results in alternating help/status order and EOF0;
the existing real-handler/book test separately checks typed IDs/payloads. Do not
add IDs to public text just to rescue an oracle. The parser unit also feeds this
single <=512-byte chunk, forces Full, and proves retained suffix resumes in order.

For controlled TTY saturation, add ONE finite case to the existing script using
the actual existing hidden helper and a small controlled parent peer on its two
private Unix sockets. This fills the otherwise unproved helper-admission gap;
it is not a generic verifier or a production debug interface. Use TERM=dumb for
that helper, no patch/App/MIDI, existing version1 framed JSON,0700 short /tmp
directory and bounded reads/deadlines. InitialCredits { count: 32 }; submit 32 distinct normal
command strings one at a time, observing Request IDs1..32 before the next line.
Withhold returned credits. At full capacity type line33 and Enter: busy prompt
retains it, no Request33 and no ID advance. Send Protected1, observe actual
paint text and child PaintAck1: still no local credit. Then return parent
PaintAck1, await the actual repainted ready indicator, retry Enter and receive
Request33 with the retained text exactly once. Keep full-book Ctrl-C available:
press a raw Ctrl-C key with partial line34, observe Cancel, never Request34.
Finish the peer protocol with cancelled outcomes/actual ACKs for its remaining
IDs and Shutdown, and actually reap the helper. Assert strict empty stdout and
terminal cleanup. This proves the helper actor only; it does not pretend the
controlled peer executed a rack command. The real controller/recording tests
and public whole-session harness remain required separately.

The blocked-output failure is STILL OPEN at the checkpoint. Preserve every
short/long watchdog attempt, PID/state/termios result and unresolved cause.
TIOCOUTQ=1024 is an observed count, not proven universal capacity.
Parent SIGINT is not a raw Ctrl-C key. An external watchdog/cleanup kill fails.
The sleep-child unit proves actual kill/wait status for that owned fixture,
not the runtime helper's unobserved exit signal.

After the concrete repairs and coherent normal build, rerun the same finite
blocked-cancel case once with an adequate full-sequence watchdog and no reader
release needed for parent exit. If it still fails, preserve the exact state and
surface the unmet guarantee to CDC; do not start another pressure/inquiry loop,
raise privileges, reinterpret the test, or declare an OS/library cause.
macOS sample's executed exit255 inspection denial is not approval-review rejection.

## Gates, scope and return

All initial allowed source paths and documentation delivery still bind.
No engine/core/graph/RT/public API, playback/oracle/fixture repair or new dependency
is authorized. Complete README ordinary commands and practical failure/admission
limits while preserving the musical/migration runbooks.

After LAST functional/source edit run the exact initial native matrix from X:
core all-features; graph; facade all-targets default and no-default; rack-live
build both variants; turing-machine-midi build; make lint; strict workspace
all-targets Clippy; warning-denying workspace docs; make test; diff check;
Python syntax and finite actual-runtime harness. Record actual commands/exits/
populations and source/binary identity. Restricted CoreMIDI/DNS/socket failures and
actual unchanged authorized require_escalated host retries stay distinct.
Known block0.1.6 warning remains visible. No repeated broad cycles before final
functional edits, no silent gate waiver, no historical receipt relabeled fresh.

Finish the actual ten-row proposed walk, intake/recovery/failed-attempt history,
artifact inventory and bubble-up. No earlier completed return is invented:
189edb9 was an incomplete WIP checkpoint. Commit exact source paths and then exact
allowed W notes/ledger/closing-report/artifact paths; never blanket stage.
Hand back clean stable commits and actual settings, current prompt/hash and
1/5 executed count. CDC independently reviews; no row is accepted by this prompt.
