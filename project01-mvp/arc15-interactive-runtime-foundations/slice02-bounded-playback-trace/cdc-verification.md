# Independent CDC review — bounded playback trace

<a id="acceptance-ae13d66"></a>

## Current acceptance at ae13d66 — 2026-11-04 local

**ACCEPTED: all eight BT rows done, correction01 executed 1/5.** CDC
/root/cdc_slice02, selected gpt-6.1-sol/high, independently reviewed CC
/root/cdc_slice02/arc15_slice02_cc, selected gpt-6-luna/high (initial fork_none).
Backend identity beyond configuration is unknown. CDC did not repair product
code. Source ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca is clean on
codex/arc15-interactive-runtime-foundations; correction return W078364e1e7f1ffdebcdb0a82a681b9baa5e9412a.
The immutable current assignment is [correction01](cc-prompt-iteration01.md),
SHA256 58e7bc520a17bfde80ca6ea0ce9389e48a745c3b3c099cf942909829fd4218eb.
Initial prompts/failed verdict/CC returns and every original receipt remain.
Its delivered-capability sentence saying UI ownership is in the parent is a CC
wording error: terminal rendering remains exclusively editor-child-owned; rack/
Session/native sender are parent-owned. Source and this acceptance use that exact
distinction. The report’s pending-review/retro cutoff is its authorship time.

### Independent current-source reproduction

Reviewed the actual four-file repair (main/control/trace/Python), bounded
production startup/publication/ACK/worker/shutdown/error paths and all changed
assertions. Main’s post-editor failure guard still suppresses parent stderr;
trace startup/worker/drain errors use the editor-owned route. Full-frame
publication now precedes ACK eligibility; stale retired-prefix ACKs preserve
current partial byte progress. One absolute startup deadline carries decoder
state. Cleanup retains primary/service/reap/path errors. One post-owner-cleanup
drain epoch finalizes trace before any editor force/restoration.

Original CDC commands, raw logs and process receipts are in
[artifacts/cdc-ae13d66/](artifacts/cdc-ae13d66/README.md). They identify clean
source ae13d66, host socket permission mode and actual binary SHA256
9ab7fb042838370af1fae2800b28930a751bce0be3b93e52bb866153ae6fddc1:

- `cargo test --locked -p oxurack --all-targets`: 292 passed across 22
 populations, including 90 rack-live tests. No-default counterpart: 290,
 including 90; zero failures/ignored. Both include real partial-frame ACK,
 absolute fragmented startup, cleanup aggregation, trace-before-editor order,
 malformed/oversize/truncated peer, ordered 64+1, prefix-write/flush-no-ACK,
 native-prefix/cleanup/idempotence and musical/lifecycle preservation tests.
- Facade doctests 4/4; both rack-live builds, MIDI example build, make lint,
 strict allfeature/alltarget workspace Clippy, warning-denying workspace docs,
 Python AST parse and source whitespace check pass. Existing no-default
 unused_mut and block0.1.6 future-incompatibility warnings remain visible.
- Fresh default build immediately precedes EACH full actual script. Canonical
 PTY exits0: actual command/EOF/watch/persistence/completion/ordinary CtrlC,
 partial edit/sample300, controlled32-credit/retained33, failed-paint/no-ACK,
 child SIGINT and bounded Fatal pass. Supported foreground-host unread-stderr
 recovery is 1696.8ms including150ms hook, direct parent SIGINT, no PTY drain
 or external kill, full termios while parent alive and after exit.
- Six-case trace script exits0. Release: 62 strict product rows after separate
 65536-byte prefill, samples35→63, exit0. Automatic held case sends NO quit,
 EOF/cancel/signal: age-triggered exit1,162 committed/0 stdout ACK/161 queued/
 1 unknown. Combined watch+painted unsubmitted `sta`+direct parent SIGINT:
 exit1,30/0/29/1, Reset after partial, no watch ACK debt, no stdout read through
 rack/host exit. Both trace helpers actually SIGKILL/reap with paths removed;
 this is failed bounded recovery, never graceful completion.
- Closed reader exits1/helper actual exit1 (not101),1 committed/0 ACK/1 unknown;
 generated4/omitted3/native attempted0/succeeded0. Slow stderr250ms returns8/8
 outcomes, samples22→335,222 strict rows; playing pipe flood64/64, monotonic
 samples8→508,272 strict rows. All PTY cases bracket full termios reads with
 actual S+ parent states and record foreground/SID/PGID, both helper reaps and
 final equality. Pipe flood has no TTY claim.
- Literal README block under fail-fast Bash exits0, proving both commands
 succeeded; ten strict rows, saved configuration SHA256
 c327d50271e2a0e142c694b962960a2cc295221ee237feb7019491119283a2ec,
 fresh BPM1000/q0.375/sample0. Unique actual temp path is in readme.json.

### Negative evidence, retention and limits

Inspected CC’s raw old-behavior negatives: premature ACK accepted, trickled
Ready638.679ms against80ms, and trace force count0 before editor force. All
repaired assertions independently pass in the current suites. The unique
cleanup-stub pristine pre-fix test was NOT executed. Its separately labeled
post-repair discard-errors mutation compiled and failed on absent service error;
mutation-only Option compile failure, exact restored snapshot/hash and repaired
pass remain recorded. It is sensitivity evidence, not backdated pristine4ff proof.
CC’s 93-file checksum manifest verifies; missing-directory/zero-selected tests,
fixture failures, Clippy failure/retry, restricted PTY EPERM and read-only save
attempt remain originals, not passes.

Retain prior independent core479/graph69/full workspace1129/0/3 including
RT150/0/3 at4ff/2026-11-04, with restricted1115/4/3 includingRT146/4/3 and
four CoreMIDI initialization denials. No library/RT/module/manifest/lock/fixture/
protocol/supervisor/editor/playback delta invalidates them; fresh shared facade
and native-prefix/music/Scope/21+22 assertions cover changed controller seams.
These retained populations are not relabeled ae13d66 or rerun by habit.

No endpoint, human receipt, durable-storage ACK, physical jitter, arbitrary
uninterruptible OS/native-call preemption, cross-host/platform or arc acceptance
is established. Public success-path protected-credit high-water remains
unobserved (complemented by controlled32/33 proof); editor numeric final wait
status is externally unobserved after its own Fatal, not inferred from rack1.
Historical self-session-leader boundary remains unrun/currently unsupported.
Host permission mode is explicit; no new restricted failure was required by habit.

### Eight-row disposition and bubble-up

| Row | Verdict | Basis |
| --- | --- | --- |
| BT-01 | done | Usable CLI/save/fresh and actual ownership; current bounded startup and retained failure cleanup. |
| BT-02 | done | Retain4ff native/reservation/commit-prefix support; fresh affected native cleanup/music tests pass. |
| BT-03 | done | Current real publication/ACK/service/worker byte-failure oracles, exact ordered64+1 and finite framing. |
| BT-04 | done | Current automatic/released/closed pressure, exact unknown-prefix counts, native cleanup tests and actual reaps/full-state recovery. |
| BT-05 | done | One post-owner epoch/trace-before-editor order; current combined watch/partial/parent-SIGINT and canonical preservation. |
| BT-06 | done | Retain4ff controlled-credit support; fresh separate trace/stderr/playing-flood process progress/order, precise measurement limits. |
| BT-07 | done | Fresh affected gates above plus explicitly retained unchanged core/graph/workspace receipts. |
| BT-08 | done | Literal usable runbook, canonical CC report, exact inventories, this independent verdict, retrospective and current bubble-up. |

The [CC close report](closing-report.md), authored in W7217b86, is reconciled against all8 original
rows; none dropped/deferred/no-op. Delivered02 is the arc’s bounded trace policy
usable on the dedicated branch, not main integration. D3 is implemented with
honest observed-service/unknown-byte failure limits. Arc structure stays three
increments; no new slice or architecture amendment is needed. D4/03 still owns
complete blocked-painter/no-result liveness and expanded shutdown faults; direct
parent SIGINT does not prove blocked raw-key receipt. All7 arc composition rows
remain open pending03 and fresh independent assembly review. Continue03 under
whole-arc authority; STOP before Arc07/06/main actions. Separate [retrospective](cdc-retrospective.md)
records process lessons and recovered display clips without changing acceptance.


<a id="current-review-at4ff5a4e-2026-11-04-local"></a>

## Historical changes-required review at4ff5a4e —2026-11-04 local

**CHANGES REQUIRED.** Reviewer /root/cdc_slice02, selected gpt-6.1-sol/high,
independently reviewed CC /root/cdc_slice02/arc15_slice02_cc (selected
gpt-6-luna/high, initial fork_none). Actual backend beyond settings unknown.
CDC did not implement or repair product code. Whole-Arc15 Two-Contributor
Autonomous authority/approvedA remains; no Operator decision/model gate pending.

Candidate X4ff5a4e3136c6c4146d7262c09048c7de49ca908, branch
codex/arc15-interactive-runtime-foundations; CC planning return
86993aee7cf6d3edff744c0ee7074202563954f4; immutable initial prompt
56d915ad0be103fa217623fea60096d9b039c6e23ee70f04007e5114247cabe6.
Source/index verified clean before checks, main5bca1aa unchanged/clean,
W tracked/index clean with only protected original audit untracked. CDC now
owns stable review/W/index. Initial pass,0/5 corrections executed. No source
repair, main/PoC integration, endpoint, push, release or new investigation.

## Method and independently reproduced evidence

Inspected the exact five-file2243-addition/46-deletion source delta; complete
trace.rs1–1077, trace_regression.py1–587, all719lines of control diff,
main diff and every startup/exit/report branch, README delta; initial/current
plans/prompt/ledger and CC return205lines. Execution intake/readback extents
and recovered clips are CC attestation; not a proof of comprehension. Initial
CC used cc-return.md rather than the named closing-report path; retain that
original attestation, not an invented independent close. Canonical close set
is still pending. Its108 original artifacts remain untouched.

Fresh original CDC commands/logs/scripts are [retained](artifacts/cdc-4ff5a4e/README.md),
61 original files765263bytes hash-compared on copy, plus the explanatory README.
They are independent executions, not retained CC gate claims:

- Core allfeatures479; graph69; facade alltargets283 default/281 no-default;
 4 facade doctests; both rack-live builds and MIDI example build pass.
- make lint, strict allfeature/alltarget workspace Clippy, warning-denying
 workspace docs, source diff check pass. Existing no-default unused_mut and
 block0.1.6 warning remain visible.
- Restricted make test exits2: aggregate1115/4/3, specifically RT146/4/3 with
 four CoreMIDI-init failures. Actual authorized unchanged host make test exits0:
 aggregate1129/0/3 across37populations, specifically RT150/0/3. No workaround.
- Canonical restricted attempt exits1 before first scenario with EPERM.
 Actual host default canonical script exits0, including supported foreground
 host/unread-stderr/direct-parent-SIGINT recovery1703ms and current paint/Fatal/
 full-credit/partial-input/watch/persistence controls. Historical session-leader
 opt-in was not run or relabeled. The child-owned error guard is restored;
 no normal post-editor parent-stderr fallback remains.
- Both actual scripts follow fresh default builds and run binary
 32ac7496b3258a08048001b548797c13ce1081f67a2c182bfae7058f65c123dc.
 Current trace script passes five cases: release58strict productrows; held
62committed/ACK0/unknown1; closed1/ACK0/unknown1; slow stderr samples23→314/
214rows; playing64-outcome flood samples5→511/272rows. Actual trace wait
 status/counts/path cleanup reach the live editor. Editor numeric final wait
 status is externally unobserved for these cases; never inferred from rack1.
- A stronger independent combined check holds stdout full, enables watch,
 visibly paints unsubmitted `sta`, sends direct parent SIGINT at45ms, and
 observes cleanup Reset after partial input/no remaining watch debt. Exit1,
26committed/ACK0/unknown1, both helpers gone, full termios bracketed by parent
 S+ states before/after read, then final equality. No stdout read before exit.
- Independent automatic-stall check first failed pre-prompt with host EAGAIN;
 cause unassigned, original receipt preserved. One same-binary/same-harness-byte
 retry succeeds WITHOUT quit/signal: samples28→48; explicit500ms age failure;
165committed/ACK0/unknown1; actual trace SIGKILL/reap, both helpers gone and full
 termios with parent S+ before/after read; exit1. Its copied elapsed-field label
 is qualified by the retained erratum: no SIGINT was sent. This supports actual
 age-stop behavior, not the weaker shipped oracle described in F04.
- Literal README block succeeds; a fresh fail-fast Bash execution of the SAME
 commands proves BOTH process exits0,10strict rows, fresh BPM1000/q0.375/sample0.
 The initial private temp-file projection searched the wrong root; corrected
 from actual saved-path output, file exists/SHA recorded. No product failure.

No physical timing/jitter, actual endpoint, arbitrary OS/native-call preemption,
cross-platform measurement or arc composition is established. Native send
claims use API-success/RecordingSession, not a device receipt.

## Findings / bounded correction basis

### F01 — prepared frame is prematurely ACK-eligible

trace.rs schedule_batch sets core.inflight before write_available has written
the complete IPC frame. service reads ACKs before completing that outgoing
frame; validate_ack checks only core.inflight, not full publication. Source-level
counterexample: committed row1, prepared/partial outgoing frame, matching ACK1
arrives; it pops row1 and releases capacity despite incomplete publication.
The real well-behaved helper flushes before ACK, but the issued future/premature
ACK validation contract and private-peer negative oracle remain unmet. Current
unknown/queued accounting also calls prepared-but-unpublished rows in-flight.
Separate prepared from fully published; only full write makes ACK eligible.

Replay handling only recognizes the LAST acknowledged range. After ACK1 then
ACK2, a legitimate replay of ACK1 is rejected. Resolve bounded stale handling
explicitly in correction01, without an unbounded history or extra credit.
These are source-level findings; no new malicious-peer runtime pass is claimed.

### F02 — startup is not one bounded transaction; cleanup errors are lost

spawn uses a connection deadline, then a fresh per-read STARTUP_LIMIT timeout.
read_startup loops with that same per-read timeout and no absolute deadline;
trickled bytes can extend startup. It also returns WouldBlock/Interrupted
directly, rather than servicing a bounded readiness wait. The observed EAGAIN
startup failure is retained with cause unassigned; do not assert an inherited
flag or host-resource cause without proof. Make accepted-stream mode explicit
and carry one absolute deadline through accept/header/payload/Ready.

Both main editor-spawn failure branches discard trace service/force-reap
errors with let_ before returning only the editor error. Some trace startup
early exits also discard owned-path cleanup failures. Preserve primary plus
cleanup errors, actual reap/path outcome and post-editor suppression; Drop is
a backstop, not successful cleanup evidence. No new introspection channel.

### F03 — editor recovery can precede trace finalization

run_supervised creates the UI ACK deadline before owner cleanup and a separate
trace deadline afterward. If the UI deadline expires first while trace is still
pending, supervisor.force_reap restores the terminal and breaks without first
finalizing trace. This violates the issued single drain epoch/trace-before-final
editor-restore rule. Normal trace-only and stderr-only checks do not establish
this two-lane ordering. Use one post-owner-cleanup drain epoch and enforce
trace finalization (or explicitly retained failed reap attempt) before ANY
editor force/restore path. Preserve native cleanup before waits and actual
Reset delivery; no watchdog/budget relaxation. This branch is source-demonstrated,
not yet independently executed as a negative ordering case.

### F04 — missing/weak permanent oracles, distinct from product defects

BT03 private-peer malformed/future/premature ACK/partialEOF and post-prefix
write/flush failure oracles were not executed, as CC honestly records. Provide
finite tests through the real service/frame/batch writer, not a second model.

The shipped held-pipe case sends quit around88ms before500ms, so it could pass
with NO automatic age stop: shutdown drain alone eventually forces failure.
Strengthen that existing case to wait for automatic age-triggered failure
without quit/signal; implementation already passes the stronger CDC witness.
Add the already demonstrated combined watch/partial/parent-cancel interaction
to existing harness, with no new family/platform. Parent-live assertion must
exclude zombie/exiting states and bracket full termios with live-state reads;
PID presence alone is weaker than the current CDC S+ witness.

BT06's unobserved public credit high-water is NOT a new instrumentation
requirement. Actual playing-flood progress/order plus real controlled32-credit/
retained33rd input, finite trace queue/counter tests and unchanged admission
source give complementary support. Do not add a public accessor solely for proof.

## Eight-row walk

| Row | CDC verdict at4ff5a4e | Evidence / remaining obligation |
| --- | --- | --- |
| BT01 | open | Usable CLI/runbook/ownership supported; F02 startup bound/error retention unmet. |
| BT02 | done | Real shared delivery/native failure/cleanup/idempotence tests and Core reservation/contiguous-ID/exhaustion proof reproduced. Normal/native-failure prefix facet supported; protocol faults remain BT03 and block slice. |
| BT03 | open | F01 and missing F04 protocol/writer oracles. |
| BT04 | open | Strong actual pressure/native-cleanup/state evidence supported; F03 ordering and permanent witness predicate still unmet. |
| BT05 | open | Independent combined positive now passes; F03 generic timeout/restore order still unmet. |
| BT06 | done | Independent separated trace/stderr/flood progress/order/queue controls + actual controlled credits; public success-path high-water unobserved, not inferred or newly required. |
| BT07 | done | All current native/feature/static/docs/build/canonical checks reproduced, failures/host retry preserved. |
| BT08 | open | Literal save/fresh usable and evidence supported; corrected source/oracles/closure/retro/bubble-up pending. |

Three rows done/five open; all seven arc rows open. No slice acceptance.
Issue one consolidated correction01 for F01–F04,0/5→1/5 on execution, same
selected Luna/high CC and serial ownership. Retain479/69/native RT/workspace
proof at4ff/date only with unchanged library/RT/module/manifest/fixture rationale;
rerun changed example/feature/build/lint/docs/actual-runtime obligations. Do not
repeat unaffected workspace host cycles by habit. CDC independently reviews
the returned delta and affected evidence before close, then continues03/D4 and
fresh arc composition/retrospectives, STOP before Arc07/06/main actions.
