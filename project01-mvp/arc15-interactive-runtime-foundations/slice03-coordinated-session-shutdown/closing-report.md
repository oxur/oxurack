# CC proposed close — coordinated session shutdown

Date: 2026-11-04 local. Initial Slice03 assignment from accepted source
`ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca`; immutable prompt SHA256
`953648a0228390bbc6a502fcf5d284f173e9ccddd0ceea0374a995263e8e0843`.
This is the CC implementation return, not CDC acceptance. All eight CS rows
are proposed-done below; all seven Arc15 composition rows remain open. CDC must
independently review the stable handback, decide the ledger, perform fresh Arc15
composition, retrospective and project bubble-up. Stop remains before Arc07/06.

## Source change and contract

The candidate implements renderer-owned 100ms coalesced progress and strict
positive epoch handling, UI private protocol v2, a 1500ms parent observed-service
deadline, bounded frame coalescing without partial-frame corruption, control /
ACK /publication /progress-before-deadline ordering, and native → trace → editor
failure cleanup. Renderer health is not a paint ACK, credit release, key receipt,
execution or human receipt. Admission stop alone does not suppress actual
renderer progress. Ordinary command errors continue as protected outcomes.
Trace protocol, public API, manifests, dependencies, playback and native sender
ownership are unchanged. README records limits and the actual no-device user
workflow; the new finite `shutdown_regression.py` covers actual process faults.

## Per-row CC proposed dispositions

| Row | CC disposition | Evidence and remaining interpretation |
| --- | --- | --- |
| CS-01 | Proposed-done | Actual renderer slot/rate/exhaustion/credit gate, worker forwarding, positive/zero/stale/deadline tests; focused example gate 95 passed. No claim health proves paint or delivery. |
| CS-02 | Proposed-done | Actual parent ordering and original framed Cancel; full-book32 + retained33, paint ACK non-release, ordered12 requests/64KiB EOF and burst64 preserved in canonical PTY run. |
| CS-03 | Proposed-done | `run_supervised` RecordingSession dirty-held-note proof for renderer expiry with peer alive/progress stopped; separately preserved framed Cancel path; first cleanup NoteOff error retained while later NoteOff/CC attempts happen; repeat finish returns same error without sends. |
| CS-04 | Proposed-done | Untouched accepted binary SHA `9ab7fb042838370af1fae2800b28930a751bce0be3b93e52bb866153ae6fddc1` remains alive/no-result through 4100ms. Repaired no-result exits1 at2229.8ms and2257ms; partial/raw case exits1 at3180.6ms under the 4s bound. Actual host/rack/editor/trace identities, actual worker reaps, rack-parent `S+` bracket around full termios reads, final state equality, unread terminal barrier and no parent signal/watchdog are recorded. Raw key receipt is not asserted. |
| CS-05 | Proposed-done | Actual current candidate editor-only and trace-only worker death; public `run_supervised` pipe closed-stderr with stdin still open/stdout read active; combined held stdout65536 + PTY1024 unread to rack exit. Canonical PTY and all six trace routes also pass. Child-only controlled closed-stderr is retained as a distinct complementary route. |
| CS-06 | Proposed-done | Real pipe command sequence: q=.375 unchanged across invalid set, missing load/save, note/label errors; missing file absent; later q=.5 succeeds, status/getters continue, exit0, stdout strict. |
| CS-07 | Proposed-done | All prescribed core, graph, facade all-target/no-default, doc, example builds, lint, strict Clippy/rustdoc and focused gates passed. Restricted `make test` 146 pass/4 CoreMIDI-initialization failures/3 ignored; one unchanged authorized host retry passed. Keep those outcomes distinct. |
| CS-08 | Proposed-done | README no-device save/fresh literal succeeded on the one authorized host retry. New actual foreground workflow reports increasing samples `[31,54]`, 52 MIDI rows, authored note, saved/fresh getters and status, fresh exit0. This is software evidence, not human musical attestation or native endpoint evidence. |

## D1–D4, five recommendations and bubble-up

D1 retained protected outcomes, explicit delivery/ACK distinction, bounded
admission and IDs; no health-as-credit or audit-as-delivery shortcut. D2 retains
full-session Cancel, no partial-input execution, owned foreground editor and
actual joins/restoration. D3 keeps ordered finite trace behavior, strict
MIDI-only stdout and explicit failure/accounting without changing trace code or
native sender ownership. D4 is implemented as issued: renderer-only health,
100ms cadence, 1500ms observed-service deadline, UI v2, event/deadline ordering,
ordered EOF, cleanup ordering and explicit failed recovery.

The five Arc15 capability recommendations remain the composition frame:
(1) single Reedline owner and single rack/native owner with bounded owned
messages; (2) protected typed outcomes versus coalescible watch presentation;
(3) reserve outcome capacity and reject/stop visibly without silent accepted
command loss; (4) coordinated full-session cancellation, MIDI cleanup, editor
interruption/join and terminal restoration with aggregated errors; (5) finite
ordered trace buffering and explicit stall failure while retaining MIDI order
and retry semantics. This slice adds renderer-liveness detection and shutdown
proof without expanding those recommendations into a new async runtime or
hard-realtime guarantee.

Bubble-up to Arc15: this usable current candidate covers the final planned
increment. CDC still owns all seven arc rows and must review against accepted01
and02, verify exact tree/populations independently, fresh-compose all three
usable increments, retain silent-drop accounting, and write retrospective and
project-level bubble-up. The renderer health signal proves only loop progress;
no OS-wide write-interruptibility, physical timing, hardware, Windows, endpoint
or human-receipt claims are made. No new defect, dependency, public API change,
resequence or Arc07/06 scope was found.

## Gates, failures and limits

The fresh default binary used by the final canonical runtime scripts was
`ad334629b025d521e6e10a39d08c60c1cd4268c4d7cd6ddfadd0b601d030368f`, source
`ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca`, dirty only for scoped Slice03
changes. `pty_regression.py`, `trace_regression.py` (six cases), and
`shutdown_regression.py` all passed. Final focused rack-live tests:95/95. The
core, graph, facade all-target, no-default, docs, example build, make lint,
strict workspace Clippy and strict rustdoc results are logged under
`artifacts/cc-initial/gates/`. `make test` restricted failed only four MIDI
initialization tests (146 pass,4 fail,3 ignored); the single unchanged authorized
host retry passed all workspace tests/doctests. Existing `block 0.1.6`
future-incompatibility warning remains.

Failed and recovered setup attempts are not relabeled as product behavior:
integer-vs-bytes prefill TypeError; restricted Unix socket / `Operation not
permitted`; initial SIGHUP/host and helper-discovery phase attempts; a 2300ms old
alive observation short of the >4s oracle; initial progress-frame reader failure;
initial harness command-accounting assertion. Exact existing logs/receipts stay
in `artifacts/cc-initial/`, together with the accepted old 4100ms negative. Its JSON
`wait_without_external_stimulus_ms` is4100 and adjacent log exit is0; the inherited
`harness_cleanup` sentence still says2300ms from the prior receipt and remains an
explicit preserved metadata erratum, not a second duration claim. The accepted old 4100ms negative,
current script output and native/feature/static gates. The README literal run
was restricted once and failed at startup, then passed on its single authorized
unchanged host retry. The summary log states that its temporary process streams
were not separately retained; no stream detail is reconstructed after the run.

## Artifact inventory

`artifacts/cc-initial/old-no-result-stall-4100.{json,log}` is the final
old-source negative. The original initial setup/retry logs remain beside it.
`artifacts/cc-initial/trace-*.json`, `.stdout.bin`, `.terminal.bin` are the six
trace receipts. `artifacts/cc-initial/gates/` contains core/graph/facade/doc/
build/lint/strict/gate logs, final PTY/trace/shutdown outputs and prior failed
attempt logs, including restricted `make test`. `readme-no-device-literal.log`
retains its restricted and host-run summary. No executable/binary dependency
payload or unrelated audit is included.

## Exact handback

Source commit: `0a6ec83033901b596a3be79def08b922c9e52253` on
`codex/arc15-interactive-runtime-foundations`, parent `ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca`, exactly the seven X paths named above. W is committed separately with only `slice-plan.md`, `ledger.md`, this report and `artifacts/cc-initial/`; its hash is returned in the handback message. Both worktrees are verified clean with empty indexes after commit. The sole original untracked audit remains untouched. I explicitly relinquish X and W/index ownership to CDC for independent review.

No push, merge, release, endpoint or unrelated worktree cleanup occurred.

## Correction01 — CC proposed return — 2026-11-04

This dated addendum records the same authorized Slice03 candidate after the
immutable correction01 packet (SHA256
`92a9ecb83df249614c8780c7772026fa2294f95dd2a45f4f5c935f8001a2f3b`). It does
not rewrite the original source commit, initial close, CDC verdict, prompts or
raw receipts. Source changes are exactly the four assigned paths: `control.rs`,
`supervisor.rs`, `shutdown_regression.py`, and `README.md`. New correction
receipts are in `artifacts/cc-iteration01/`.

### Correction01 results and row proposals

| CS row | CC proposal | Current correction evidence and limit |
| --- | --- | --- |
| CS-01 | Retain prior CDC-supported | No renderer-health semantics changed. Existing positive/zero/stale/deadline, initialized-credit, partial-frame and actual worker forwarding checks remain applicable. Health still proves renderer progress only. |
| CS-02 | Proposed-done | One `UiTurnBudget` spans initial/per-command/control-only work. Actual eight-reply/nine-prepass peer test observes combined data ingress+egress exactly65536, keeps all8 decoded requests through exhaustion, and proves the follow-up is inert. Separate bounded control test, three-request EOF tail regression and original one-byte data test pass. Canonical EOF12/12, burst64/64, full32/retained33 and urgent Cancel/native cleanup remain. CDC must reproduce. |
| CS-03 | Retain prior CDC-supported | Original `supervised_cancel_cleans_dirty_session_before_held_watch_and_paint_acks` remains, and the separate `supervised_renderer_timeout_cleans_dirty_session_before_held_watch_and_paint_acks` passes. First native cleanup-send failure still retains its cause, attempts later cleanup sends, and repeat finish makes no duplicate sends; this remains direct `finish_owner_core` evidence, not an expanded full-run claim. |
| CS-04 | Proposed-done | Fresh host-access current script has initial/combined no-result exits1 at2211.1/2214.0ms and partial/raw exit1 at3197.0ms, each measured within4000ms. Both actual editor/trace PIDs are absent before termios reads; actual rack states S+ bracket full baseline/during reads; final arrays equal baseline. Host/rack/helper IDs and SID/PGID/foreground are logged. Raw key receipt is not claimed. Independent old ae13 4012.1ms observation remains CDC evidence; no old trial repeated. |
| CS-05 | Retain prior CDC-supported | Fresh current host script again passes actual editor-only and trace-only death and public pipe closed-stderr with stdin held/stdout reader active; combined65536-byte stdout and1024-byte PTY prefills remain unread through rack reap. Closed-stderr exit1 has both children gone and owned paths removed; no broken-pipe human reason is inferred. Canonical PTY and six trace paths pass. |
| CS-06 | Retain prior CDC-supported | Fresh full shutdown script's rejected-command prelude passes: q=.375 survives invalid set/missing load/save, note/label mutations do not land, later q=.5 succeeds, stdout is empty, exit0. |
| CS-07 | Retain prior CDC-supported | Fresh required facade/gate commands pass as detailed below. The no-default unused-mut warning and `block 0.1.6` future-incompatibility notice remain pre-existing. Independent core/graph/workspace and restricted/host `make test` populations remain source/date-retained, not claimed newly run. |
| CS-08 | Proposed-done | README now gives literal endpoint-free built-binary launch, a unique shell save directory and an absolute path to paste, and prose to hold `sta` without Enter through watch redraw before appending `tus`. Automated existing sample300 fixture witnesses actual ParameterChanged redraw with the partial line, new status q=.5, BPM1000, authored note/author, save/fresh sample0, both exits0, empty fresh strict stdout and nonempty strict MIDI trace. CDC owns acceptance and Arc15 composition. |

### Actual gates, scripts and preserved chronology

After the final source edits, facade `cargo test -p oxurack --all-targets` and
`cargo test -p oxurack --all-targets --no-default-features` exit0; all98 rack-live
example tests pass. Default and no-default rack-live builds, default MIDI
example build, warning-denying facade docs, `make lint`, strict workspace
all-features/all-targets Clippy (`-D warnings`), warning-denying workspace
docs, Python AST parse and `git diff --check` pass. Current whole-workspace
core479/graph69/workspace1129 populations are retained from the accepted
0a/date execution, not rerun as part of this correction; restricted1115/4/3
including RT146/4/3 and its single authorized host retry are also retained with
their original distinctions.

Each final full PTY, trace and shutdown script was preceded immediately by a
successful fresh default build of rack-live. Full current outputs are
`artifacts/cc-iteration01/pty-regression.log`, `trace-regression.log`, and
`shutdown-regression.log`. The final default binary SHA256 is
`544269de77e6284e1982e795044c5ea6ce7d132e88b36c635e9b11a1ef7d9128`; scripts
identify source base `0a6ec83033901b596a3be79def08b922c9e52253` and scoped dirty
state. The exact terminal outcomes, PIDs, full termios arrays, state strings,
prefill hashes, process exits and elapsed witnesses remain in those files.

Preserved first failures are enumerated in the correction artifact index:
incorrect `--exact` filter ran0 tests before correction; initial EOF test
mistakenly required first-pass delivery instead of the packet's first defer and
second-pass marker; a65-frame fixture exceeded the existing64 receive queue;
an additional outgoing frame hit the existing outbox including InitialCredits;
initial budget assertions omitted actual incoming bytes; the first complete
rack-live run was97/98 due to expecting an empty queue rather than retained
requests; and restricted host `os.setsid` failed EPERM before product spawn.
Each was retained as setup/assertion history and corrected within the issued
finite recipe. The unchanged full shutdown command passed with the authorized
host-access retry. None is misreported as a current product failure.

The original rack-live95 tests were preserved; three permanent regressions were
added (F01 combined nine-prepass data bound, F01 control bound, F02 fetched
three-request EOF tail), yielding98/98. The original one-byte pump test and both
the framed Cancel/native-cleanup and renderer-timeout/native-cleanup
`run_supervised` cases remain separately named and passing. No extra source
path, dependency, runtime, public API, hook, endpoint or platform claim was
added. No push, merge or external action occurred.

All eight CS rows remain CC proposed-done/support only as described; none is
CDC acceptance. All seven Arc15 rows remain open. CDC owns independent
reproduction, final ledger dispositions, complete fresh Arc15 composition,
retrospective and project bubble-up. Stop remains before Arc07/06 and main.

### Correction01 exact commits and release

The exact four-path X correction commit is
`5779685f0eea37d4a1da65ceccf74eaf0f398104`, parent
`0a6ec83033901b596a3be79def08b922c9e52253`. X is clean on the assigned branch
with an empty index. W correction records are committed separately using
`git commit --only` for this plan, `ledger.md`, this report, and
`artifacts/cc-iteration01/`; the exact W hash is returned in the handback. W
retains only the original untracked audit after commit, untouched; its index is
empty. CC now explicitly relinquishes assigned X and W/index mutation ownership
to CDC for independent review. No merge, push or release occurred.

## Correction02 — CC proposed return — 2026-11-04

This dated addendum follows the immutable correction02 packet (SHA256
`adbd9e2cce0eb49cb51aaa50701c06718e3f301c3bfd8255bf78533b423783e1`). It
preserves all earlier prompts, CDC verdicts, close reports, scratch probes and
raw receipts. The assigned source paths were exactly `control.rs`, the
`supervisor.rs` test fixture only, and `shutdown_regression.py` for the single
issued predicate. The three-path source commit is
`9fa1e13e41d04df4770d6212eb698ea53b307f2d`, directly based on clean
`5779685f0eea37d4a1da65ceccf74eaf0f398104`.

### CS-02 repair and evidence

Both `Request` and `InputRejected` now evaluate urgent stop, deadline and
persistent cancellation before budget deferral. The production owner uses the
private `account_cancelled_request` helper for already-stopping events and
`account_stopped_tail` for any deferred fetched tail before shutdown wait/break
processing. These helpers reserve the existing expected IDs, retain protected
`CancelledBeforeExecution`/`NotStarted` outcomes and enqueue through the existing
supervisor. Admission/retention/publication errors remain explicit; only
publication plus valid ACK releases credit. The graceful exit also checks that
the pending fetched tail is empty. EOF stays ordered and is not converted to
cancellation. Native cleanup order, UI budgets, trace policy and public
protocol remain unchanged.

The new test
`stopping_accounts_exhausted_fetched_tail_once_before_credit_release` obtains
Request ID1 and InputRejected ID2 through the existing real-peer supervisor,
marks the budget exhausted, observes actual urgent Cancel through
`service_control_events`, and invokes the production stop-tail transition. It
verifies ordered protected outcomes exactly once, no mutation or sample side
effects, credit retention until the actual publish/ACK steps, and no duplicate
on repeated stop accounting. This is a deterministic real-peer production
helper/state proof. It does not claim an end-to-end pristine yielded-tail
`run_supervised` negative. The correction02 packet's invalid scratch trials
remain qualified as non-evidence; CDC's independent old-source4012.1ms
observation is not repeated or relabeled.

### Row proposals and gates

CS-02 is proposed-done by CC only. CS-01/03/04/05/06/07/08 retain their
CDC-supported disposition. The complete eight proposals and precise evidence
limits are recorded in this addendum's companion ledger entry and plan section.
All seven Arc15 rows remain open; CDC retains fresh composition, independent
acceptance, retrospective and project bubble-up.

The final stable source passes the rack-live suite99/99, preserving all98
original assertions and adding only the bounded state test. Facade default
all-targets totals301/0/0 across22 populations; no-default totals299/0/0 across22;
facade doctests4/0/0. Default/no-default rack-live builds, MIDI example build,
`make lint`, strict workspace Clippy, warning-denying docs, format, Python AST
and diff check pass. The full workspace core479/0/0, graph69/0/0, make1129/0/3,
restricted make1115/4/3 (including RT146/4/3) and separate host make150/0/3
remain prior source/date-retained populations, not correction02 reruns.

Each stable-source full PTY, trace and shutdown script followed a fresh default
build and passed under the already-authorized host-access mode at10.375s,
10.043s and16.203s. Each build and script exited0 with binary SHA256
`8345ad35b1589a427b51fc65a06543b7c299174ebcb9c4c1f18c5efb21764817`.
The shutdown script exercises the one F04 empty fresh-stdout assertion within
the already-issued positive workflow. The earlier restricted attempts each
failed before meaningful product behavior with rack startup
`Operation not permitted (os error 1)`; each used its own fresh build and those
receipts remain separate. An earlier authorized host run overlapped final
helper/test refinement and is labeled intermediate. All first warning/format
attempts and corrected outcomes are preserved in `artifacts/cc-iteration02/`.

### Proposed handback

The exact source commit above contains only the three assigned paths and X has
been verified clean on `codex/arc15-interactive-runtime-foundations` with an
empty index. W is separately committed with `--only` for `slice-plan.md`,
`ledger.md`, this `closing-report.md` and the new `artifacts/cc-iteration02/`;
the original sole untracked audit is untouched. After confirming W's exact
commit and clean authorized-path inventory, CC releases exclusive X/W/index
ownership to CDC. No push, merge, release, endpoint, main, Arc07/06 or unrelated
work was performed.

## Correction03 — CC proposed return — 2026-11-04

This dated addendum follows immutable correction03 packet SHA256
`790a8a2ca8a676f8f3136e5592e762f8b07d4208fc7444dd376db40bee335c20`. The
source change is only root `README.md`, commit
`bcb56c5cb1f6c36128b10445227842faa0e14788`, parent
`9fa1e13e41d04df4770d6212eb698ea53b307f2d`. Final README SHA256 is
`21cfca47c0faaefe90d348054205521552b3c7eb187246994f8d0b040b1637e0`.

The interactive rehearsal now uses one kept-open shell for a unique
`REHEARSAL_DIR`, printed concrete save command, and two explicit stdout
redirections to new regular text MIDI trace files. Stderr remains on the UI
terminal; the command does not use `2>&1` or select native output. The existing
interactive command sequence remains; the stale fixed `/tmp` save example is
gone. No-device heredoc and unrelated documentation remain unchanged.

The literal smoke reuses canonical PTY prompt/send/wait/finish and controlling
terminal behavior, changing only child stdout from pipe to newly created regular
file. Both process stdin/stderr used the same actual PTY; both stdout FDs were
mode0644 regular files. It executed the shell mktemp/printf recipe, pasted its
actual unique save command, ran both documented argument sets, and exited0 for
both. Full termios matched baseline after each process. Status samples rose37→60;
the existing sample300 test fixture made the held `sta` watch redraw
reproducible, then `tus` completed. Save was3797 bytes. Fresh process confirmed
BPM1000, q=.5, authored note, sample0. Live trace is strict MIDI with178 rows
and2259 bytes; fresh trace is strict and empty. The existing test-only fixture
setting is explicitly not in the manual README commands. This proves the
requested stream/file/PTY substrate and workflow, not native MIDI or human
musical experience. Detailed script, raw terminal/trace bytes, exact argv,
FDs, process/termios fields and hashes are under `artifacts/cc-iteration03/`.

Fresh default rack-live build, `make lint`, README relevant-target check and
`git diff --check` passed. Facade doctests and warning-denying workspace docs
remain 9fa/date retained because Rust source does not include the root README;
no unrelated runtime/native/full-script gates were repeated. Existing source/date
populations and failure chronology remain intact.

CS-08 is proposed-done by CC only. CS-01–07 retain current CDC support, and all
seven Arc15 rows remain open for CDC's independent review, acceptance and fresh
composition. This is correction03,3/5; no parent row is self-accepted. X is
clean on the assigned branch and contains only the README commit. W is separately
committed with `--only` for the authorized Slice03 plan note, ledger proposal,
this dated report and `artifacts/cc-iteration03/`; the original audit remains
untouched. CC then explicitly relinquishes X/W/index ownership to CDC. No
source code, runtime, endpoint, main, Arc07/06 or unrelated changes occurred.
