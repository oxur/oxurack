# Arc15/01 — accepted reliable interactive commands

## Current acceptance and slice-to-arc bubble-up —2026-11-03 local

CC implemented candidate48b565529a8e6282b6ad5befe8e12c3601538bb7 and returned
planningf7dd322bf3ed42c0b9ab6f1c8316196e1541ea25. CDC independently accepts
all10 IC rows,3/5 corrections; [signed current proof](cdc-verification.md#current-independent-review-at-48b5655-2026-11-03-local),
[complete ledger](ledger.md) and [separate retrospective](cdc-retrospective.md).
The CC reports below remain original proposed-return history, superseded only
for acceptance by that CDC verdict. No new implementer return is invented.

**Delivered:** the actual rack-live instrument now has exclusive editor/helper
rendering, typed protected results/errors,32-credit admission, owned snapshots/
watch/partial editing, ordinary coordinated MIDI/editor/terminal cleanup and
an executable supported default regression. Existing commands/notes/save/fresh
process/line/musical/Scope behavior remains. Exact current affected gates and
runtime pass; unchanged native proof stays at9f/date with explicit rationale.
Source is accepted on its feature branch; main5b and other protected worktrees
are unchanged, with no endpoint or merge/push/release.

**What the arc learned:** supervised process choice, actual paint-only ACK and
child error routes, shared formatter cfg, supported-host/OS-exit boundaries,
input-only PENDIN restoration and real final watch coverage needed concrete
source/test refinements. Arc-plan current body/history now reflects them.
The three-delivery decomposition is unchanged; D3 trace policy and D4 full
failure matrix still require source-grounded decisions before dependent code.

**Silent-drop check:** all10 rows accounted for, no deferral/no-op/drop. The
old session-leader failure/oracle remains explicit opt-in and unrun at this
candidate, not a green capability; no universal OS guarantee. Synchronous
stdout/native/file pacing is not fixed here; full completion/history UX stays
Arc07/06, controller/config03 and transport04 remain there, Arc08 physical/
resource/soak/release and Arc13 catalog/checkpoints retain their owners. All
seven Arc15 composition rows stay open; fresh arc-scale independent review
is still required. CDC next resolves D3/prepares only02 under existing whole-
Arc15 authority, then03/composition/retrospective; STOP before Arc07/06.

New CDC evidence: [14 original files plus inventory/index](artifacts/cdc-48b5655/README.md).
Older CDC/CC artifact inventories remain at their actual source/date. The
intake extent qualification and prospective read-only recovery are recorded
in the slice plan/current verdict/retrospective, without backdating.

---

## Historical CC proposed returns

# Arc15/01 correction01 — CC proposed return

Date: 2026-11-03. Implementer: `/root/cdc_slice02/arc15_slice01_cc`, configured `gpt-6-luna/high`; actual backend identity beyond settings is unknown. Current issued prompt: `cc-prompt-iteration01.md`, SHA256 `a78146ef422ae966af8791ff6c8afdf9121fe67536152dd89526345dd12398b0`. Executed correction count: 1/5. Candidate X commit: `9f91203` (`Implement supervised rack-live frontend`) on `codex/arc15-interactive-runtime-foundations`. Current normal binary SHA256: `ac40ed150cd198da69e23ad3a9c1e6a9f0c46e7f5018ef913350fecd6f0fc145`.

## Proposed status

CC proposes returning implementation and evidence for independent CDC review. **No acceptance is claimed. All ten IC rows and all seven Arc15 rows remain open.** IC-08 is specifically unresolved: the blocked-output/parent-cancel attempt did not establish its intended blocked-paint state; it observed the parent alive and helper absent, while external harness SIGKILL cleanup prevented observing actual helper exit status and post-kill full-termios state. The actual bounded macOS `sample` attempt exited 255 with process-inspection denial. Do not infer cause or count external cleanup as product recovery. No repeat of this pressure case was run. CDC's source/lifecycle review remains required.

## Final source and focused gates

All commands below were run from X after the last functional edits unless noted. They exited 0:

- `cargo test -p oxurack --example rack-live --offline` — 68 passed, 0 failed.
- `cargo test -p oxurack-core --all-features --offline` — 463 unit, 5 integration, 9 seeded, 2 doc tests passed.
- `cargo test -p oxurack-graph --all-features --offline` — 68 unit, 1 integration passed.
- `cargo test -p oxurack --all-targets --offline` — passed.
- `cargo test -p oxurack --all-targets --no-default-features --offline` — passed; existing `unused_mut` warning at `crates/oxurack/src/cables.rs:414` remained visible.
- `cargo build -p oxurack --example rack-live --offline` — passed.
- `cargo build -p oxurack --example rack-live --no-default-features --offline` — passed.
- `cargo build -p oxurack --example turing-machine-midi --offline` — passed.
- `make lint` — passed, including formatting and workspace all-feature Clippy with `-D warnings`.
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings` — passed.
- `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --offline` — passed.
- `git diff --check` — passed.
- `python3 -m py_compile crates/oxurack/examples/rack_live/pty_regression.py` — passed; generated `__pycache__` removed.

`make test` first ran in restricted mode and failed four CoreMIDI initialization-dependent tests (`MidiInit("MIDI support could not be initialized")`; 146 passed, 3 ignored in that run). The unchanged authorized host retry of `make test` exited 0 with “All tests passed.” These are separate receipts. The available future-incompatibility warning for `block 0.1.6` remains visible. No dependency warning was suppressed.

## Runtime receipt and restriction history

The final normal rack-live binary above was used for the finite positive PTY script set, invoked through the existing functions in `pty_regression.py` and excluding only `run_blocked_frontend_recovery` (the prohibited pressure rerun). The first restricted invocation stopped at its first case because the helper's data socket bind returned `Operation not permitted (os error 1)`. The unchanged authorized host retry exited 0. It passed:

- pipe: valid unterminated final status line, 12 ordered 8192-byte requests across the 64 KiB pump, 64 alternating help/status lines from one write, final watch mutation delivered before EOF; stdout empty throughout;
- persistence: public set, note, save, then fresh-process get and note listing; exit 0, stdout empty;
- TTY: actual valid `get tm_main inversion_probability` through module/parameter completion, getter response and quit; empty-buffer Ctrl-D; partial input Ctrl-C canceled without mutation;
- cleanup witness: helper PID 4281 absent after reap; actual rack-live parent PID 4280 alive after socket-directory removal; full master termios equality; 147.2 ms parent linger after cleanup; exit 0;
- sample fixture: actual `ParameterChanged` at sample300, redraw preserving `sta`, status showed 0.5, four strict MIDI rows, exit 0;
- controlled helper: 32 ordered requests; line33 retained without ID advance; child PaintAck did not release credit; parent ACK allowed exactly one retry; full-book Ctrl-C canceled the partial line; remaining 32 outcomes ACKed; helper exit 0, stdout empty, full termios equality.

The blocked-output fixture remains separate and unresolved. Earlier failed attempt receipts are retained in the slice plan and CDC verification; the observed `TIOCOUTQ=1024` is a harness observation, not a proven capacity. The earlier actual `sample` command's exit255 is an OS process-inspection failure, not an approval-review rejection. No broader privileges, endpoint selection, new hook, or extra scenario family was attempted.

## History and artifact inventory

The first issued prompt, initial intake, failed compile/runtime/oracle attempts, WIP checkpoint and correction01 intake remain preserved; none is rewritten as a successful return. Specific one-change repairs include Reedline pinned API fixes, correcting the final-line/EOF behavior, one-shot ordered EOF notification, current short `/tmp/oxurack-ui-PID-NONCE` root, prompt matching, byte-strict stdout validation, and strict Clippy repairs without suppression. Rustfmt initially failed and its exact changed source set was then formatted before the final `make lint`; the later strict-lint diagnostics and repairs are part of the execution history.

Committed implementation artifacts are README and the finite regression source, alongside the Rust source in X commit `9f91203`. No binary, logs, or copied research files were added to W. The protected pre-existing untracked `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/` was not read, changed, staged, or removed. Protected main, S and research I were not modified. No MIDI endpoint was selected or connected. The exact ten-row proposed walk and open bubble-up are in `ledger.md`; detailed intake/recovery and source-cited readback are in `slice-plan.md`.

## Handoff

Exact-path source and W commits are listed in the final handback message. X and W are to be returned with clean tracked/index state and only the original protected W untracked audit. CDC independently reviews the source and evidence; all acceptance rows remain open until that review.

## Arc15/01 correction02 — CC proposed return

Date: 2026-11-03. Implementer: `/root/cdc_slice02/arc15_slice01_cc`, configured `gpt-6-luna/high`; actual backend identity beyond settings is unknown. Issued correction02 prompt: `cc-prompt-iteration02.md`, SHA256 `e67b51bdbf42b07ca7938ede8e415f59616b2468e8aba05df350368efc022b58`; planning issue commit `32ed1cc255fa3f4c52b5b0932e3abc1fd1ee0b88`. Correction02 is executed2/5 on this proposed return. The execution intake, complete bounded source readback, source recovery extents, prior failures and correction-specific chronology are recorded in `slice-plan.md`; prior history is retained rather than backdated. No source path beyond the seven issued paths was changed.

### Candidate and proposed status

X is branch `codex/arc15-interactive-runtime-foundations`, exact source commit `80a2a284d2e79b769fc4c7525d0c3f26c64ff6b2` (`feat(oxurack): complete supervised rack-live correction02`), parent `9f91203134eaa570761e39ce53c942fc2f19869f`. The committed scope is exactly `README.md`, `crates/oxurack/examples/rack-live.rs`, and `crates/oxurack/examples/rack_live/{control.rs,editor.rs,protocol.rs,pty_regression.py,supervisor.rs}`. No manifest, lockfile, library, fixture, protected main/S/research worktree, endpoint, merge, push, or release was touched. The final default `rack-live` binary SHA256 is `bd809c934d21057c225d0c0921c06ee3da3b99a7cff007be609ab388fdd2f728`.

CC proposes the exact ten-row evidence walk in `ledger.md` for independent review. No row is accepted by CC: all ten IC and all seven Arc rows remain open. Baseline CDC dispositions IC03/IC06/IC09 at9f91203 are historical and are not current-candidate acceptance. The approved design remains supervised OptionA: helper owns Unix pipe input and terminal rendering; parent remains sole rack/Session/native sender. Credits/outcomes, publication, paint ACK, and human receipt remain distinct.

### Correction work and retained findings

F01's production-loop negative control reproduced the old ordering failure before the repair; owner cleanup now precedes waiting on a blocked paint ACK. F02's full termios restoration uses the selected input-only flush and exact foreground-host witness. F03 formats bounded queries and emits typed overflow without partial successful output or model mutation; ordinary command-level filesystem/domain rejection stays recoverable. F04 separates persistent urgent interrupt from parent Shutdown and preserves bounded startup/error handling. F05 enforces the typed 36-envelope bound with 32 protected outcomes, one watch, one snapshot, one notice, and one current immutable nonprotected frame, alongside the shared data-pump budget. F06 validates the startup handshake and actual frame/ACK failure cases. These proposed claims are backed by the focused receipts and final runtime described in the slice plan; they remain subject to CDC review.

Prior fixture setup mistakes, compile/test failures, initial F04 error-classification regression, failed child-SIGINT lifecycle test, initial strict Clippy failure, and the subsequent narrow repairs are retained in sequence. The first restricted Unix-socket runtime invocation failed before product startup with AF_UNIX bind `PermissionError: [Errno 1] Operation not permitted`; the unchanged authorized host retry passed. The final current-source positive suite and critical supported-host case were run after the last functional edits. No unchanged broad native workspace or `make test` cycle was repeated; baseline independent core/graph/workspace results remain pinned to9f as required. The final gate populations, exits, existing warnings, and scope are in `artifacts/cc-iteration02/final-gates.md`.

IC08 remains the named open boundary. The original self-session-leader blocked-output failure and earlier ambiguous parent-alive/helper-absent observation are retained at their actual earlier source/binary identities. They were not rerun. The separate supported foreground-host attempt04 passed with unread output: parent-only SIGINT, helper/path absent, full terminal state equality while the parent was alive after reap/restore, nonzero rack exit1 at1670.8ms, and no external drain/kill. Attempt04 JSONL SHA256 is `bc679b7fe96ddb1263e939554d1ab8ad4ce3f357eaab28b01e4ad8717baa3cf2`; host21954, rack21955, helper21956 shared SID/PGID/foreground21954, with rack not session leader. `TIOCOUTQ=1024` is only an observation on that host. This supported result does not resolve the session-leader failure, establish its cause, prove a universal OS property, or close IC08. The actual bounded macOS `sample` command failure remains classified by its executed exit255/process-inspection failure; it was not an approval-review denial.

### Final current-candidate verification and artifact inventory

The finite affected runtime functions in `artifacts/cc-iteration02/final-positive-runtime.md` passed against the rebuilt normal binary: pipe final-line/64KiB/64-command/watch behavior, public edit/note/save/fresh-load route, TTY completion/EOF/Ctrl-C, parent-live full-termios cleanup, sample300 repaint/status and strict MIDI stdout, 32/33 ACK flow, failed-paint nonzero/no-ACK, and child SIGINT urgent Cancel followed by parent Shutdown. `artifacts/cc-iteration02/final-gates.md` records passing default and no-default all-targets, doc tests, both rack-live builds, Turing MIDI build, make lint, strict workspace clippy, warnings-as-errors rustdoc, format, Python syntax and diff checks. The existing no-default `cables.rs:414 unused_mut` and upstream `block v0.1.6` future-incompatibility notice remain unsuppressed.

CC artifacts under `artifacts/cc-iteration02/` include the original critical-host script and receipts, attempts02/03/04, final positive runtime, and final gates. SHA256 inventory: `critical-terminal-host.py` `c4392ba068f07617856f3a77636df375ecfd697be341390ba34a316d3c36752d`; `critical-terminal-host.jsonl` `994afc81b32e2edf2813bdbabc4d71fa411bdce47227954f03dbfbda7c69a485`; attempt02 `4fbfcc82dce871b5536cb1cdc223ee8fec8d2179808d5e80765dbc1a344a70e4`; attempt03 `7a8271b94b926cc543d8b508bff2fbbb34de749c2e79428c0540c8a02d531ad4`; attempt04 `bc679b7fe96ddb1263e939554d1ab8ad4ce3f357eaab28b01e4ad8717baa3cf2`; `final-positive-runtime.md` `4f40e5d45ca38e2647224b3f2fa31666115bbbbf3ca5a0435a33fc65ba8b3df4`; `final-gates.md` `5dbc75340b8c7cb7fd517a8057bd1b8ed6cbd0a526884ce2398daadba1389e88`. The pre-existing untracked `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/` was not read, edited, staged, or deleted. No executable binary or endpoint artifact is delivered.

This is a proposed CC return, not CDC acceptance. The exact X commit and scoped W execution-record commit are reported at handback. Both worktrees are returned with clean tracked/index state; the original protected untracked W audit remains present.

## Arc15/01 correction03 — CC proposed return

Date: 2026-11-03 local. Same implementer/context, configured gpt-6-luna/high;
backend identity beyond settings unknown. Issued prompt
`cc-prompt-iteration03.md`, SHA256
`8abf3509532475731f36f8348912c5155d81d61a9691064365dfa0b54effd569`;
planning issue commit `3c5993276a7d63627109ba75bf2433320f1b2977`. Correction03
executed3/5. Source X began at `80a2a284d2e79b769fc4c7525d0c3f26c64ff6b2`
on `codex/arc15-interactive-runtime-foundations`; exact candidate X commit is
`48b565529a8e6282b6ad5befe8e12c3601538bb7`. The scoped planning return commit
is added after its exact-path commit below.

The allowed source delta is exactly five paths: README, `rack-live.rs`,
`rack_live/control.rs`, `rack_live/editor.rs`, and
`rack_live/pty_regression.py`. It implements shared bounded reply definitions
for the retained fallback, paint-only ACK cycles through parent Shutdown,
post-cleanup bounded child-owned failure rendering, the hosted verifier as
default with the old session-leader failure opt-in, and the three issued public
watch/Session assertions. No supervisor/protocol/native/library/manifest/lock/
fixture path, dependency, endpoint, main branch, or PoC changed.

Focused rack-live tests passed74/74. Fresh gates passed: default all-targets
276/0, no-default274/0, doctests1+3, focused74/0, no-default rack-live build,
Turing MIDI example build, `make lint`, strict all-feature/all-target workspace
Clippy, warnings-as-errors docs, formatting, Python syntax, diff check, default
normal binary rebuild and one final canonical supported-default PTY suite. The
current binary is SHA256
`79754c06187993a798133aa39060b280660f6b33f75fa90f17e5f8eb279616b6`.
Complete command/population/log hashes are in
`artifacts/cc-iteration03/final-gates.md`; the final hosted/runtime witness and
preserved failed-attempt chronology are in
`artifacts/cc-iteration03/final-runtime.md`. Existing no-default
`cables.rs:414 unused_mut` and `block v0.1.6` warnings remain visible. Native
core479/graph69/workspace1129/0/3 and restricted RT146/4/3 remain retained at
9f/date; no unchanged broad native cycle was repeated.

The final controlled signal-paint case saw unique Protected1 text before
PaintAck1 after direct child SIGINT, partial mutation and repeated raw Ctrl-C;
no extra request was admitted. Healthy Fatal displayed its unique reason after
cleanup, exited1, wrote no stdout and restored complete termios. Failed paint
remained exit1/noACK. The supported foreground host had host/rack/helper
34472/34473/34475 sharing SID/PGID/foreground34472, observed TIOCOUTQ1024
stable on that host only, and parent-only SIGINT ended the rack nonzero in
1701.1ms including the150ms hook, with helper/directory absent and exact
full-state restoration while the parent remained alive. No PTY drain or
external kill counted as success. The historical self-session-leader failure
was not repeated and remains unresolved; this host pass does not accept IC08,
infer its cause, or claim a universal OS guarantee. The two earlier harness
setup/matcher failures and xterm query discovery remain in the runtime record.

CC proposes the current-candidate ten-row walk in `ledger.md`; no row or slice
is accepted here. All ten IC rows remain open for current-candidate CDC review,
and all seven Arc rows remain open. IC08 is the explicit bubble-up. The complete
new artifact inventory is in the ledger with hashes: `final-runtime.md`
`3130b9d01c4ae5cb14332155a7e8b88bcb4d667a0abed6fbf25aaa897b12ff84` and
`final-gates.md`
`18eccd957ff143c5143876c50ac6741dfaf4ccb7f84b0eed1be4f130c69dd16e`. The
protected audit remains untouched. Exact source and W commits follow.
