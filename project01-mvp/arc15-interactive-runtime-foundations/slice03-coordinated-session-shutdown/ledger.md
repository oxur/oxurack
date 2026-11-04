# Coordinated session shutdown — acceptance ledger

Opened2026-11-04 local; inputae13d66. All8 CS rows accepted at bcb56c5 with explicit current/retained source-date scopes;3/5 corrections executed;
all7 arc composition rows remain open. CC proposed-done is attestation, not
CDC acceptance. Final issued assignment [iteration03](cc-prompt-iteration03.md); active [CDC acceptance](cdc-verification.md). Initial prompt remains immutable.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CS-01 | Renderer-only coalesced health is finite, checked and distinct from paint/outcome delivery | Actual renderer/worker/policy and partial-frame/zero/stale/deadline tests | correctness-grade | D4/liveness | done | Implementation and positive/zero/stale/deadline, initialized-credit/rate/coalescing/partial-frame tests; focused 95/95. See artifacts/cc-initial/gates/slice03-gate-rack-live-tests.log. | CDC0a6/date independent support; see cdc-verification.md. Original CC claim retained above with qualified method. |
| CS-02 | Parent control/publication/deadline ordering preserves admitted IDs and urgent/ordered cancellation semantics | Actual peer ACK/publication/progress/expiry;32+33 and12/64 EOF populations | correctness-grade | D1/D4 | done | New real-peer F01 budget and three-request F02 ordered-tail tests pass; canonical12/12 and64/64,32+33 and original urgent Cancel remain. See artifacts/cc-iteration01/README.md and pty-regression.log. | CDC9fa/date supported: actual production helper/real-peer state test plus every relevant owner stop/break call site. No pristine full-run negative claimed. |
| CS-03 | Native owner cleanup and error aggregation remain exact/idempotent when renderer/trace fail | Real run_supervised RecordingSession held-note/first-cleanup-error/repeated finish | correctness-grade | D2–D4 | done | Actual run_supervised held-note renderer-expiry and separate framed-Cancel cleanup; first cleanup send error retained while all attempts continue; repeat finish same error/no duplicate sends. See artifacts/cc-initial/gates/slice03-gate-rack-live-tests.log and artifacts/cc-initial/gates/slice03-native-failure-focused3.log. | CDC0a6/date independent support; see cdc-verification.md. Original CC claim retained above with qualified method. |
| CS-04 | Initial/no-result and partial/raw-key blocked paint recover with real reaps/full terminal restoration | Foreground actual PTY old negative/current4s failure recovery; live full-state brackets | correctness-grade | D4/blocked renderer | done | Fresh corrected host script exits1 at2211.1/2214.0ms for initial/combined and3197ms partial/raw; both workers reaped; rack S+ before/after full termios baseline/during/final equality. Independent old ae13 4012.1ms remains CDC evidence; no rerun. See artifacts/cc-iteration01/shutdown-regression.log. | CDC577/date independent support; current verdict/raw inventory qualifies all original claims. |
| CS-05 | Closed/stalled output and worker death use coherent bounded cleanup without silent MIDI loss | Finite actual failure matrix plus unchanged canonical/six trace cases and exact bytes/counts | correctness-grade | Recommendations4/5 | done | Public supervised closed stderr, actual editor-only/trace-only worker death, combined held stdout+stderr; canonical pty and all six trace routes pass. See artifacts/cc-initial/gates/slice03-shutdown-final2.log, artifacts/cc-initial/gates/slice03-pty-final2.log, artifacts/cc-initial/gates/slice03-trace-final.log. | CDC0a6/date independent support; see cdc-verification.md. Original CC claim retained above with qualified method. |
| CS-06 | Ordinary command errors retain protected outcomes and continue without unintended mutation | Real invalid/domain/filesystem commands+getters/status/valid followup under watch | correctness-grade | D1/error preservation | done | Real invalid/domain/filesystem commands preserved q, note/label state, protected continuation; later valid change passed. See artifacts/cc-initial/gates/slice03-shutdown-final2.log. | CDC0a6/date independent support; see cdc-verification.md. Original CC claim retained above with qualified method. |
| CS-07 | Musical/engine/input/Scope/feature and required native gates remain supported | Fresh prescribed full native/features/builds/lint/strictdocs/make test;1000/2000/negative,21+22 | serious | Quality/preservation | done | Prescribed feature/native/build/lint/strict-doc gates passed. Restricted make test 146/4/3 retained separately; authorized unchanged host retry passed. See artifacts/cc-initial/gates/slice03-gate-make-test*.log. | CDC0a6/date independent support; see cdc-verification.md. Original CC claim retained above with qualified method. |
| CS-08 | Usable composed runbook, canonical close and downstream obligations are complete | Actual play/partial/watch/edit/save/fresh/quit; all8 CC then CDC review/retro/bubble-up | serious | Arc capability/framework | done | Corrected literal README workflow and fresh script pass: partial `sta` remains visible through sample300 ParameterChanged redraw, new status q=.5, fresh save/load BPM/q/note/sample0, empty strict stdout and successful exits. See README.md and artifacts/cc-iteration01/shutdown-regression.log. | CDC bcb/date accepted: fresh regular trace files/PTYstderr recipe consumed independently; controlled sample300 qualification explicit. See current acceptance/raw inventory. |

## CC proposal — correction02 — 2026-11-04

| ID | Correction02 CC proposal | Evidence and limits |
| --- | --- | --- |
| CS-01 | Retain CDC-supported | Unchanged renderer-health contract and prior evidence. |
| CS-02 | Proposed-done, pending CDC review | `account_stopped_tail` is called by the production owner path; deterministic real-peer test proves fetched Request/InputRejected stop accounting, order, publication/ACK credit semantics, no repeat outcome, no mutation/sample side effects. Full99-test suite and prescribed current scripts/gates pass. No pristine yielded-tail runtime negative was executed; prior scratch probes remain non-evidence. |
| CS-03 | Retain CDC-supported | Existing native cleanup tests and semantics are preserved. |
| CS-04 | Retain CDC-supported | Stable-source shutdown script passes; prior stronger recovery/termios witnesses remain applicable. |
| CS-05 | Retain CDC-supported | Stable-source PTY/trace/shutdown scripts pass. |
| CS-06 | Retain CDC-supported | Existing error-continuation behavior remains and shutdown script passes. |
| CS-07 | Retain CDC-supported | All affected current facade/build/lint/strict/doc gates pass. Core/graph/full-make populations remain attributed to their prior source/date. |
| CS-08 | Retain CDC-supported | Existing workflow passes with the explicit empty-fresh-stdout assertion. |

This is CC proposed disposition only. The signed CDC verdict remains authoritative;
CS-02 and all seven Arc15 rows await independent CDC review/composition. See
`artifacts/cc-iteration02/README.md` and the dated correction02 section of
`closing-report.md` for the full receipts and failed-attempt chronology.

## CC proposal — correction03 — 2026-11-04

| ID | Correction03 CC proposal | Evidence and limits |
| --- | --- | --- |
| CS-01–07 | Retain CDC-supported | Runtime/source contracts are unchanged; 9fa/date evidence remains attributed to its prior source. |
| CS-08 | Proposed-done, pending CDC review | README now prints a concrete same-directory save path and redirects first/fresh stdout to separate regular MIDI trace files while stderr remains UI terminal. Literal two-process PTY smoke passed with both exits0, restored full termios, increasing samples, saved fresh getters/note/sample0, strict nonempty live trace and empty fresh trace. Existing sample300 test fixture made the partial-input watch redraw deterministic; it is not in user instructions. No native/human attestation. See `artifacts/cc-iteration03/README.md`. |

This is CC attestation only. The signed CDC verdict remains authoritative, and
all seven Arc15 rows await independent fresh composition.
