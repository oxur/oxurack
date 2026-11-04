# Fresh independent Arc15 composition verification

2026-11-04 local. **ACCEPTED: all seven A15 composition rows are supported on source bcb56c5cb1f6c36128b10445227842faa0e14788.** No binding composition defect was found. This is the fresh independent gate; CDC must now reconcile the arc ledger, closing report, retrospective and current status headers before reporting formal closure. This reviewer does not edit those assembler-owned records or advance beyond Arc15.

## Author, authority and stable inputs

Actual reviewer: `/root/cdc_slice02/arc15_composition_review`, newly selected `gpt-6.1-sol/high`, `fork_none`. This context neither implemented nor assembled Arc15. CDC `/root/cdc_slice02` designed and assembled it; distinct selected Luna/high CC contexts implemented the children. Parent `/root` coordinates only. Backend identity beyond configured settings is unknown. The new context provides separation of authorship within the approved Two-Contributor Autonomous arrangement, not another ongoing implementation role.

The complete [assignment](composition-review-prompt.md), SHA256 `e5cf0b466f79829caba73e02e085758ba427527f06fc3c07d858f6a81b3b1ea7`, was recorded before dispatch in clean planning `f16a2b9e53c4fac60429bd92c3842d58e660a05f`. Existing whole-Arc15 authority and Duncan's supervised-editor Option A approval govern. No new architecture, investigation, model, endpoint or guarantee choice was made.

- X: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, branch `codex/arc15-interactive-runtime-foundations`, clean `bcb56c5cb1f6c36128b10445227842faa0e14788` throughout execution. Source was read-only except ignored builds.
- W: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning`, branch `planning`, entry `f16a2b9e53c4fac60429bd92c3842d58e660a05f`. Reviewer alone owned only this record and new `artifacts/fresh-composition/`, plus the serial index interval. Unknown staged state was empty before mutation.
- Protected main `5bca1aa2d76ec7d39f6e0975474b4f5bfe77061c`, accepted S `9b593c218f4d03af252ec86216149f365d056e4c`, research I `7f0ab22cf9ade704409c7af43c717ef8cad8c791` were checked clean with empty indexes. The original untracked audit was neither consumed nor changed/staged/deleted.

The source lineage includes accepted 01 `48b5655`, 02 `ae13d66`, then 03 `0a6ec83` → `5779685` → `9fa1e13` → README-only `bcb56c5`. Main is an ancestor; this candidate is not main-integrated. `9fa..bcb` changes README only; the actual default binary stayed SHA256 `8345ad35b1589a427b51fc65a06543b7c299174ebcb9c4c1f18c5efb21764817`. [Captured source/worktree/file/tool state](artifacts/fresh-composition/source-state.json) records current identities and the zero diff of retained dependency inputs.

## Intake and actual source review

Read the assignment, full Arc15 plan/ledger/assembler close/retrospective, each child's ledger/current signed CDC acceptance/retrospective and complete CC closing report at its actual cutoff. Read current 03 correction03, 9fa/bcb/0a evidence inventories, current W assignment, project status then Current direction/roadmap/project ledger, Arc07 ownership/re-entry and Arc08 delivery/quality/release ownership. Arc13 has no arc-plan; its seven-module remainder stays in the roadmap. Historical CC proposed dispositions were not treated as current acceptance. An initial guessed Arc08 directory name failed lookup and was corrected to `arc08-validation-and-release`; no product failure follows from that intake lookup.

Applied installed collaboration-framework 3.0.1 (including canonical roles/Two-Contributor/Autonomous sections), project-management entrypoint and guides README first, canonical layout/closing-slice/closing-arc/bubble-up rules, work-verification entrypoint and all five ledger/evidence/closure/independence guides, testing entrypoint/discipline/proportionate gates, Rust 2.0.0 entrypoint, anti-pattern summary/AP01–70 scan and relevant EH01–03, OB17, CA ownership/thread/channel/atomic guidance, CLI27/43. Broad combined tool displays clipped during intake; the required current text/production symbols and missing guidance sections were subsequently recovered in bounded reads before their dependent judgment. No claim of clipping-free intake or backdated exposure is made.

Actual production review covered these complete relevant symbols and dependencies, rather than tests alone:

- `rack-live.rs:1–447`: helper dispatch before rack creation, stdio routing, native selection only on explicit output flags, trace startup error aggregation, one parent rack/Session/native owner, child-owned final error rendering and post-editor parent stderr suppression.
- `control.rs:214–1008`: full `run_supervised`, both request variants, shared-turn prepasses, publication before ACK/deadline processing, urgent versus ordered EOF, deferred fetched IDs and every stop/wait/break entry. `account_stopped_tail` is reached after initial/post-event stopping, including child-exited paths. Tick/watch failures only arise with an empty pending tail; graceful break also requires it empty. No stopped fetched request is silently excluded from retained accounting.
- `control.rs:1111–1220,1509–2114,2152–2271`: common stop/reset/drain/Session finish, primary-plus-cleanup aggregation, ordinary query/domain/filesystem error plane, canonical watch cursor/gap framing, native reservation/successful-prefix/cleanup delivery and one-sample execution. Owned completion snapshot and serialized-byte cap at `1009–1110` were checked.
- `supervisor.rs:1–1179`: bounded private framed pumps, protected/watch/snapshot/notice classes, partial-frame publication tags, shared UI byte/control-frame budgets, absolute startup, identity/version/credit grant, control priority/EOF retention, real graceful/forced reaps, owned path cleanup and full termios restore/verify. Input-only TCIFLUSH is followed by reapplication and complete equality; no output/MIDI flush or inherited-FD flag workaround.
- `editor.rs:1–1732`: child credits and one retained unsubmitted line, nonblocking admission, urgent cancel outside the book, actual worker channels/join, renderer-only coalesced progress, pipe write+flush ACK, TTY previous-paint ACK, health, break and shutdown routes, owned snapshots/completion, watch gap merge. No rack/Session/native object crosses to the editor.
- `protocol.rs:1–366`: checked monotonic private frontend IDs, exact caps, typed status/disposition, admission→retention→full publication→valid ACK. This is distinct from unchanged opaque facade CommandId/64-slot CommandOutcome/CommandResult APIs in `src/commands.rs`; IDs are not forged.
- `trace.rs:1–991`: reserve without allocating an ID, successful-native prefix commit, finite contiguous private rows, prepared versus published frame range, stale ACK no-op, oldest committed age, shared drain, exact write_all/flush-before-ACK worker route and real reap/unknown-prefix reporting. The trace helper has no rack/Session/native ownership. Unchanged playback Session send/finish/cleanup methods were read as the consumed native boundary.

Pinned released Reedline **0.52.1** `engine.rs:1086–1200` was read completely: callback → ExternalBreak check/return → repaint/external paint → input → key dispatch. Its production painter `65–145` uses buffered stderr. Current TTY code neither invokes idle outside the painter nor restarts read_line after a terminal break/error. This evidence concerns this pinned consumed release, not all Reedline versions. The actual current scripts and all 244 lines of the regular-file smoke were read before running. Changed production and critical test deltas were checked against current methods; no source repair occurred.

## Fresh reproduced composition

[Raw command records](artifacts/fresh-composition/commands.jsonl), full separate stdout/stderr logs, all six trace JSON/stdout/terminal receipts and the regular-file streams are newly reviewer-authored observations. Work root was `/tmp/oxurack-arc15-fresh-composition-20261104-aw1zmp7n`; copied durable evidence is solely [fresh-composition](artifacts/fresh-composition/README.md). Host was macOS 15.7.9 arm64. Every runtime invocation used actual authorized `require_escalated` host execution for known PTY/Unix sockets, not a filename-inferred access mode. `PYTHONDONTWRITEBYTECODE=1` and own `OXURACK_TRACE_RECEIPT_DIR` were set. No native endpoint was requested or connected.

From X, **immediately before each** complete script, ran `cargo build --locked -p oxurack --example rack-live`. All four builds exited 0 and produced the same binary above. Fresh build times were 0.609/0.108/0.111/0.110 seconds. Existing `block v0.1.6` future-incompatibility warning remains in each build stderr log.

| Fresh command | Result |
| --- | --- |
| `python3 crates/oxurack/examples/rack_live/pty_regression.py` | Exit0,10.623s; complete supported default |
| `python3 crates/oxurack/examples/rack_live/trace_regression.py` | Exit0,10.073s; all6 routes with full receipts |
| `python3 crates/oxurack/examples/rack_live/shutdown_regression.py` | Exit0,16.275s; all8 top-level scenario invocations |
| `python3 /tmp/oxurack-arc15-fresh-composition-20261104-aw1zmp7n/literal-regularfile-pty-smoke.py` | Exit0,2.028s; reviewed byte-identical copy, both product processes exit0 |

The canonical run delivered unterminated pipe EOF,12/12 maximum lines across64KiB,64 help/status outcomes, final ParameterChanged then cleanup Reset, authored note/save/fresh load, actual TTY completion, empty Ctrl-D, partial Ctrl-C without mutation and normal quit. Full-book controlled helper exercised32 ordered IDs, held33 without ID advance, child paint ACK without credit, parent ACK enabling exactly one retry, and full-book raw Ctrl-C. Failed paint exited1/no PaintAck1; interrupted Protected1 was visible before PaintAck1; healthy bounded Fatal appeared after cleanup with exit1. Normal helper reap/full termios was witnessed while parent lived (149.6ms linger); supported unread-output/direct-parent-SIGINT recovery exited1 at1694.1ms including the150ms hook, without external drain/kill. The optional old self-session-leader boundary was not selected.

| Fresh trace route | Actual observation |
| --- | --- |
| Released full pipe | Known65536-byte prefill separated from56 strict product rows; samples22→51; released89.6ms after play; exit0 |
| Automatic held failure | NO quit/EOF/cancel/signal; samples23→53; exit1 through oldest-row deadline;163 committed/0 stdout ACK/162 queued/1 unknown; stdout unread through actual rack+host exit |
| Combined watch/partial/parent SIGINT | `sta` visibly painted before direct parent signal at41.8ms after play; cleanup Reset after partial; no residual watch ACK debt; exit1;30/0/29/1 accounting; stdout unread through exit |
| Closed reader | Exit1, actual trace helper exit1;1 committed/0 ACK/1 unknown; generated4/omitted3/native attempts0/success0; explicit failure, not panic/native-delivery proof |
| Slow stderr |250ms hold with stdout reader active;8/8 protected status outcomes; samples22→336;222 strict rows; exit0 |
| Playing pipe flood |64/64 status outcomes; monotonically increasing8→532;286 strict rows; exit0; both helper PIDs absent |

All five PTY trace routes recorded actual foreground/SID/PGID/rack/helper identities, both helper reaps, S+/S+ brackets around full-termios equality while rack lived, then final equality. Held/combined trace helpers were actually SIGKILL-reaped; those are explicit failed recovery paths, not graceful or external-watchdog successes. Receipt stdout metadata is captured before the deliberate post-exit prefill drain where specified; raw files preserve the later prefill bytes rather than rewriting that original capture phase.

Shutdown reproduced ordinary rejected-command continuation with q=.375 preserved through invalid set/missing load/save and rejected note/label, then valid q=.5; no unintended file/mutation. Initial no-result and combined unread-output recovery exited exactly1 at2196.6/2205.6ms; partial/raw-byte held-output recovery exited1 at3174.6ms. All are within the script's actual4000ms bound, with helper absence, S+/S+ full-termios live-state brackets and final complete equality. Raw03 receipt is deliberately unasserted during blocked paint. Actual editor-only and trace-only SIGKILL cases returned rack1 after1732.4/1745.1ms with both workers gone/full restore. Public pipe closed-stderr kept stdin open and stdout reader active, exited1, removed both workers/owned paths and wrote no stdout; human error visibility on the broken sink is not inferred. The composed play/watch/partial-redraw/save/fresh workflow gave samples329→357,210 strict rows, saved BPM/q/authored note and fresh sample0/emptystdout.

The new README recipe was consumed on its actual **regular-file stdout / PTY stdin+stderr** substrate. The reviewed smoke was copied before execution, SHA256 `b2a4f9591684bfd819a33d0654651dac5cc9e75037bfa260916c891fba3189f1`; original CC evidence was never overwritten. It executes shell mktemp/printf then matching subprocess argv/FD semantics and pastes the concrete printed save command; it is not a byte-identical full shell transcript. Both stdout FDs were fresh0644 regular files, stderr remained the same actual PTY as stdin, both exits0/full normal termios restored, samples27→53. Save3797bytes; live2311bytes/182 strict rows, SHA256 `911e388e8a208dfff37aeaaa8c1f8287065c52af2888c5cb55e75b5446e3327d`; fresh0bytes/0rows. Fresh getters/note/status verify BPM1000/q.5/authored note/sample0. The existing sample300 debug environment makes held-partial redraw deterministic; it is an additional fixture, not a README/user instruction or new hook.

There were **no failed runtime attempts or retries in this fresh gate**. Full raw logs remain unedited. Intake display clipping and corrected path lookup are separate from runtime evidence. A local report-validation selector initially counted historical proposed ledger walks as current rows (40 IC instead of10), failed before mutation, then was bounded to the current table; the corrected26-row check passes. This setup failure and correction are preserved in `record-validation.json`; no product or runtime retry followed.

## Explicitly retained independent evidence

Retention is not relabeled fresh. Original reviewer/source/date, commands, failures and ignored populations remain in child records. [Retention check](artifacts/fresh-composition/retention.json) rederived recorded populations and verified all38 entries of9fa and all65 entries of0a SHA manifests, with zero mismatches.

- **9fa1e13,2026-11-04**, independent CDC: [inventory](slice03-coordinated-session-shutdown/artifacts/cdc-9fa1e13/README.md), full `gates.jsonl` and logs: facade301default/299no-default across22 populations each, including99 rack-live;4doctests across2 populations; default/no-default live and MIDI builds, make lint, strict all-feature/all-target workspace Clippy, warning-denying workspace docs and diff checks. Runtime binary identity matches the fresh builds. README-only bcb cannot change these Rust inputs; root README is not a Rust doc include. No broad rerun was needed.
- **0a6ec83,2026-11-04**, independent CDC: [inventory](slice03-coordinated-session-shutdown/artifacts/cdc-0a6ec83/README.md), core479 (463+5+9+2), graph69 (68+1); full authorized host `make test`1129/0/3 across37 populations including actual RT150/0/3. Distinct restricted make1115/4/3 across27 populations includes RT146/4/3/CoreMIDI-init denials and exit2. Both remain original observations, not a current host retry or physical-MIDI result.
- `0a..bcb` changes only README/control/supervisor/shutdown harness; library/RT/module source, manifests/lock/features, playback/workbench, patch fixtures and other native/workspace inputs are byte-unchanged. Affected controller/example/feature tests were independently rerun at9fa; current full actual processes additionally cover the assembled runtime. No new dependency/finding invalidates the retained broader gates.
- Full nonempty1000-sample continuation/public-control/negative controls,2000-sample fresh replay, Scope and21+22 canonical observation payload checks remain in those current accepted facade populations. These are concrete payload/ordering assertions, not mere counts. They are preserved with their original independent attribution; not freshly executed here.

Limits from earlier attempts remain: initial first-cleanup-send-error test invokes actual common `finish_owner_core`, complemented by separate full-run renderer-expiry/framedCancel paths and current source linkage. No full-run injected cleanup-error witness is invented. No pristine yielded-tail full-run runtime negative was executed; deterministic actual production-helper/real-peer state tests plus all current owner stop/break call-site inspection supply the proof. Independent old ae13 no-result stall4012.1ms-alive stays distinct from CC4100 requested-wait metadata. The unchanged trace EOF assertion failed once at577; focused/full/latest suites pass, cause unassigned. Earlier overlapping CC runs remain intermediate; final frozen-source proof is separate. Existing no-default unused_mut and block0.1.6 warnings, restricted/setup failures and raw ANSI/receipt whitespace are retained, not suppressed or treated as source defects.

## Seven-row verdict

| Row | Independent verdict and basis |
| --- | --- |
| A15-01 | **done** — actual editor-exclusive stderr rendering and single parent rack/Session/native owner verified in production methods, complete canonical/trace/shutdown processes and regular-file rehearsal; messages/snapshots are owned/finite; pipe line protocol and strict MIDI stdout preserved |
| A15-02 | **done** — typed protected query/mutation/error/cancel outcomes remain separate from watch; current success/rejection/continuation, failed-paint/noACK and marker-beforeACK controls establish actual publication/paint/write boundaries; retained ordered journals/gaps/recovery survive; human/durable receipt unclaimed |
| A15-03 | **done** — capacity-backed32/retained33 control, checked IDs/publication/ACK and independent urgent cancellation reproduced; fetched/admitted/retained states and stopped-tail transitions source-checked with retained actual helper/state proof; no premature credit release or invented public high-water |
| A15-04 | **done** — full declared normal/failure matrix reproduced, native cleanup before waits and all-attempt/error aggregation inspected with exact retained method qualification; actual reaps/full live-state+final termios and named supported bounds demonstrated; forced recovery stays failed/nonzero |
| A15-05 | **done** — practical finite trace capacity/order/reservation-native-prefix-publication-writeACK policy inspected and all6 separate pressure routes reproduced; no silent MIDI loss/native success is inferred from omitted/unknown trace; hardware timing/native preemption/Windows unclaimed |
| A15-06 | **done** — fresh independent current-candidate composition of play/partial/watch/protected replies/full-book pressure/trace faults/save/fresh/cleanup demonstrated, plus actual README file/PTY stream substrate; child acceptance alone was not used as composition |
| A15-07 | **done** — all3 children/all26 rows, D1–D4/five recommendations, complete child retrospectives and actual downstream roadmap owners reconciled below; no criterion silently dropped; assembler's post-gate status reconciliation is still its explicit final closing action |

## Complete child, decision and recommendation walk

Children stay accepted at their original pins/dates; corrections remain01=3/5,02=1/5,03=3/5. Exact26 denominator is10+8+8; no deferral/no-op/drop. This table records applicability at composition, not re-authored child acceptance.

| Child rows | Composition disposition |
| --- | --- |
| IC-01 | Retain48b accepted ownership/strict streams; freshly reproduced current actual paths |
| IC-02 | Retain48b typed/paint contract; fresh failed-paint/interrupted marker/Fatal and current source |
| IC-03 | Retain48b credit/ID proof; fresh32/33/full-book cancel plus current stopped-tail linkage |
| IC-04 | Retain48b bounded framing/replies; unchanged caps/decoder and current pumps inspected |
| IC-05 | Retain48b watch/gap/canonical contract; fresh ParameterChanged→Reset; current source/date facade payloads retained |
| IC-06 | Retain48b minimal completion/owned refresh; fresh menu and sample300 partial redraw; full06 UX remains downstream |
| IC-07 | Retain48b normal native/terminal cleanup; fresh quit/EOF/CtrlC/reap/full restore; common cleanup inspected |
| IC-08 | Retain48b supported-host recovery boundary; current unread-output failures/recovery pass; old session-leader unsupported control unrun |
| IC-09 | Retain48b preservation with current9fa facade/music/Scope source-date proof and fresh save/reload |
| IC-10 | Retain48b delivered docs/native gates/history; current README recipe independently consumed |
| BT-01 | Retainae13 CLI/helper/startup contract; current ownership and configured regular-file run verified |
| BT-02 | Retainae13 native reservation/successful-prefix proof; actual unchanged delivery/Session methods inspected |
| BT-03 | Retainae13 publication/partial-write/staleACK/64+1 oracles; actual worker full-write+flush ACK source and current strict bytes |
| BT-04 | Retainae13 failure/native cleanup; fresh auto-held/released/closed exact accounting/reaps/termios |
| BT-05 | Retainae13 one-drain/trace-before-editor; fresh combined watch/partial/direct-parent signal and current cleanup ordering |
| BT-06 | Retainae13 separate control basis; fresh separated trace/stderr/64-command progress, high-water limitation preserved |
| BT-07 | Retainae13 preservation, superseded affected gates by independent9fa/date; unchanged broad0a/date retained |
| BT-08 | Retainae13 usable delivery/history; current README stream recipe and downstream D4 complete |
| CS-01 | Retain0a renderer-only health proof/current9fa99tests; actual worker/renderer/source and fresh no-result faults |
| CS-02 | Retain9fa shared budget/EOF/fetched-tail helper-state proof; inspected all owner integration entries; fresh12/64/32+33 current scripts |
| CS-03 | Retain0a actual common finish/first-error/all-attempt/idempotence qualification; full-run renderer/Cancel source linkage preserved |
| CS-04 | Retain577 strengthened oracle/old ae13 negative at its own date; fresh exact1/4000ms/S+/S+/full-state/reap cases |
| CS-05 | Retain0a/current9fa failure policy; fresh both worker deaths/closedstderr/all6trace/combined streams |
| CS-06 | Retain0a error plane; fresh real rejected-domain/filesystem/watch then valid continuation |
| CS-07 | Retain9fa301/299/99/4 and strict gates plus0a479/69/1129/0/3; distinct restricted1115/4/3 and warnings remain |
| CS-08 | Retainbcb doc acceptance; fresh copied regular-file/PTY recipe and normal composed save/fresh status; no human/native attestation |

D1 supplies typed request/outcome correlation,32 tickets and exact8192/16384/131072 caps, no forged facade IDs, distinct outcome retention/full publication/ACK, bounded8-command/1-sample turns and ordinary-error continuation. Recommendations2/3 are delivered. D2 is Duncan's approvedA: child-exclusive released Reedline stderr, owned IPC/snapshots, one parent native owner, full-session cancel, actual reap then full restoration; recommendations1/4 ordinary paths delivered. D3 supplies4096default/65536max trace credits, batches≤64, no-ID reservation/successful-native-prefix commit,500ms oldest committed service limit and one1500ms post-owner drain with trace finalization before editor force. Recommendation5 is delivered without realtime claims. D4 completes recommendation4 with100ms renderer-only coalesced positive epochs,1500ms observed-service liveness, UIv2, shared-turn control/publication/ACK/progress ordering, ordered EOF and complete declared failure cleanup; health is never paint/credit/key receipt.

All three child retrospectives are complete and the arc synthesis is present. Their boundary observations and failures are preserved; no causal methodology-effectiveness claim or framework/global-memory change follows. The five foundation recommendations are all represented above, without replacing the full downstream UX with minimal completion.

## Project bubble-up, limits and required assembler follow-through

The assembly matches the project's selected runtime-foundation capability and its approved three usable increments. No new arc or scope amendment is needed. Arc07/06 still owns full current grammar verbs/modules/ports/parameters/IDs, mutation-refreshed snapshots, editing/history/watch UX atop these seams;03 MIDI-controls/config and04 external transport remain open. Arc13 has no speculative arc-plan: Noise, Sequencer, Euclidean, Quantizer, Range, Sample-and-Hold and Arpeggiator remain seven of the eleven-module denominator, with catalog/exact-checkpoint ownership. Arc08 retains trusted95% coverage, resources10/50/100,24hsoak, named hardware P99<500us, final controller/recording/composition/docs and explicit release. Project P01–06 remain open; P07/prior accepted work stays accepted. No main integration, successor execution or release is inferred.

Two current-status phrases need normal assembler reconciliation after this returned gate: project Current next action still describes initial03 execution although its current header says all children closed; Arc07's priority table still describes the earlier planned/no-packet cutoff. Their retained capability owners/criteria are correct and no obligation is lost. CDC was notified; this reviewer did not edit those paths. CDC now records these seven verdicts in the arc ledger, reconciles close/current headers/project and Arc07 status, and completes the retrospective's final status, then **STOP before Arc07/06**.

Supported bounds are observed software/foreground-host behavior, not hardware P99 jitter, arbitrary blocking native calls/uninterruptible OS preemption, Windows execution or universal session-leader guarantees. Raw CtrlC during blocked paint may be unread; liveness recovery does not prove key receipt. All protected/trace delivery claims stop at the actual paint/write+flush/ACK boundary, not human perception or durability. Broken sinks may force explicit failed recovery and an uncertain byte prefix. No alternative architecture or guarantee weakening was selected.

Reviewer mutation is confined to this record and new fresh-composition evidence; no product implementation/assembler/child record was changed. Unfiltered staged diff-check reports only raw ANSI terminal receipt CR/spacing; complete path-count projection is in `record-diff-check.json`. Scoped narrative/code/metadata checks pass. Raw receipts were not rewritten. Exact-path local review commit is returned in handback after checking clean tracked/index states. Reviewer releases W/index ownership with that committed handback; CDC then owns authorized closing reconciliation. No merge/push/PR/endpoint/release/next-arc action occurred.

Signed independently: `/root/cdc_slice02/arc15_composition_review`,2026-11-04 local.
