# CC correction02 — correct the existing nonblocking EOF test oracle

## Assignment, authority and scope

Execute `arc07-live-interface/slice06-terminal-completion/cc-prompt-iteration02.md`, second correction of06. Predecessor preserved iteration01 SHAa854f06cb8d6cda2b4a9f91407a1a71d3d3dba0a197c5d39ca2a542bd5f2303b; initialprompt unchanged. X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, actual branch codex/arc07-terminal-completion, clean321939db8dcab403a9ff65210b58d13393ec0f72. W separateplanning, current issuance commit containing this packet. Same selected CDC Sol6.1/high `/root/cdc_terminal_scope_planning` independently reviews; resumed CC Luna6/high `/root/cdc_terminal_scope_planning/arc07_slice06_cc` implements. Root coordinates only. One correction executed;2/5 on this execution, no reset/model/substitution/budget question.

F01–F04 code and actual completion/history proof are supported by independent review at321; do not change them. All8TC remain open solely for complete quality/current acceptance; TC07 parallel gate failed. Root's explicit2026-11-25 instruction authorizes this narrow test-only repair inside06 review, with no user question/new inquiry: preserve malformed/oversized checks; observe intended nonblocking EOF under a finite deadline; reject missing/wrong error. This extends only the previous file allowlist, not product behavior/acceptance scope. No serial-only substitute for the prescribed default parallel suites.

Product mutation allowlist is ONLY `crates/oxurack/examples/rack_live/trace.rs`, inside `#[cfg(test)]` function `actual_service_rejects_malformed_oversized_and_truncated_control_input` (current1336–1355), plus necessary local helper within that same test region. Keep the first malformed/oversized checks unchanged; modify truncated-EOF check and add only two sensitivity controls described below. Do not edit production Trace/Core/ProcessTrace/decoder/deadlines/constants, completion/editor/protocol/harness/README, ignore/skip tests, relax assertions, add dependencies/workers/telemetry or pursue wider trace/editor research. No new test framework/platform. If exact source contradicts this bounded route, report it before unlisted edits.

Same ownership: on dispatch CC alone owns X/index and named06 execution/ledger/CCclose/newcc-iteration02 artifacts; CDC/root freeze overlapping mutations/unstable-source review until clean committed handback. Protect mainbcb/S9b/I7f/acceptedArc15ref and Woriginalaudit neverconsume/edit/stage/remove/normalize. No main mutation/merge/push/PR/release/endpoint/research merge/memory/externalmessage/future08/09/03/04. STOP after06 independent close/retro/bubble-up.

## Required reading and prospective readback

Before edits load and record actual extents/source states plus source-cited readback in new dated iteration02 slice-plan section. Recover all clips; do not call hashes/greps/body summaries full reading. No new permission request after coherent preflight.

| Input | Required extent |
| --- | --- |
| This packet, current slice-plan.md, ledger.md, cdc-verification.md | Required-full current assignment/all8rows and both failed/positive independent reviews |
| Initial cc-prompt.md and iteration01 | Required-section authority/ownership, preserved current bounds/quality/return contracts. Four repaired issues are retained, not a new assignment to revisit editor design |
| Installed framework3.0.1 engineering authoring07 Corrective iterations, PM02 preserved iteration names/PM03 executing iterations, work-verification05 correction retention | Required-sections before implementation/return; reload governing skills/contracts if no longer reliable after context recovery |
| X trace.rs at321 | Required-section process_trace_pair/test setup1030–1075; complete read_available489–523, complete service636–670, complete target test1336–1355 and surrounding definitions needed for local types. These establish actual nonblocking/error semantics; only test region is mutable |
| X protocol.rs | Required-section FrameError Display and FrameDecoder.finish262–267, to pin exact intended error text. Read only, no decoder repair |
| D/artifacts/cdc-review/correction01-tests-default.stdout/.stderr and commands.jsonl | Required-data complete failing-population witness, exact command/exit and18reached totals280/1, rack-live110/1; inspect failed assertion and successful9completion tests/history/other reached claims. Ignore none of the failed output. Raw source/date logs remain original |
| D/artifacts/cdc-review/corrected-completion-pty.stdout, corrected-right-key.json | Required-data complete current positive F01–F04/Right evidence; keep at321/date, not fresh rerun. Earlier initial failure/sourcefmt/diagnostic cleanup receipts reference-only preservation |
| WcurrentAGENTS/projectVersion3.93/Arc07Version3.18 | Required-section new test-only quality continuation and unchanged06-only endpoint; giant dated history reference-only |

Readback must distinguish readWouldBlock from readEOF, the exact error predicate from any error, test deadline from product deadlines, wrong/absent EOF controls and required fresh parallel tests. Old prior EOF flake cause remains unassigned: current source assumption is conclusive, but do not invent a causal history or new investigation.

## Concrete test-only implementation recipe

The current third case writes `[0,0]`, dropspeer, then demands an error in ONE `service(now)`. read_available can legitimately returnOk onWouldBlock before EOF is observed; source/Core need no change. Exact intended message from production read_available→decoder.finish is **`trace IPC EOF: truncated frame at EOF`**. EOF on an empty complete stream instead reports **`trace IPC peer closed before shutdown`** and MUST NOT satisfy this check.

Inside this existing test, use a small local function/closure that services actual ProcessTrace until its first error or one ABSOLUTE finite deadline. Recommended limit250ms for the truncated fixture; use1ms test-only yield/sleep between successful polls to avoid a busy loop. Deadline never resets. Sketch is illustrative, not compiled drop-in:

```text
expect_truncated_eof(trace, deadline):
  loop:
    match trace.service(Instant::now()):
      Err(error) when error.to_string()==INTENDED -> Ok
      Err(error) -> Err("wrong error: " + error)
      Ok when Instant::now()>=deadline -> Err("no truncated EOF before test deadline")
      Ok -> sleep1ms and retry
```

Keep existing malformed JSON/oversized header rejection and empty-core-row assertions byte/behavior equivalent. For actual truncated2-byte-then-drop fixture, require helper success with250ms absolute deadline and rows empty. This is test observation readiness, not a production timeout change or permission to accept WouldBlock forever.

Sensitivity must use the SAME local predicate/service loop and real socket setup, not a separate looser validator:

1. Keep an actual healthy peer open through a short10ms deadline (drop its named binding only after the check). It must return the explicit missing-EOF/deadline failure; merely keeping rows empty cannot pass.
2. New empty/complete stream with peer dropped, no partial header, must return the explicit WRONG error containing `trace IPC peer closed before shutdown`, never success. Use the same250ms absolute limit. This rejects an implementation that accepts any EOF/any error or discards the partial header.

These two controls are local additions under the same test, not new product fixtures or tests of arbitrary OS timing. Do not mutate peer FDflags, global environment or reader production state. No serial-only success substitution; no blind unchanged retries. Source-guided test repair already has a complete rationale, so no standalone experiment budget or broader investigation is commissioned.

## Validation, retained claims and return

Preserve the current independent parallel failure and all prior cause-unassigned EOF observations. After test edit/rustfmt, freeze once before FINAL proof. Run the focused actual named test with standard test harness, then **both original full parallel** `cargo test --locked -p oxurack --all-targets` and no-default equivalent; no RUST_TEST_THREADS=1/--test-threads=1 substitution. Record selected/reached/all populations including FAILED summaries, commands/exits and real source hashes. Run source fmt/lint and strict all-feature/all-target workspace Clippy. Production/entrypoint/gates remain binding; reuse applicable321 independent functional evidence at exact source/date when source diff proves runtime unaffected, but final independent acceptance still runs current affected feature/process checks. Do not claim CC-owned older310/313 receipts became fresh.

Only this cfg(test) delta cannot affect README/source runtime path or libraries/modules/RT/manifests/lock/fixtures. Record exact diff/unchanged-input walk and preserve source/date accepted Arc15 baseline core479/graph69/host1129/0/3 and distinct restricted1115/4/3; no new hardware/Windows/timing assertion. Existing warnings remain. Known local IPC restriction authorizes direct host runtime tests without manufacturing failures; no MIDI endpoint.

New evidence home D/artifacts/cc-iteration02/. Keep cc-initial/cc-iteration01/cdc-review raw observations unchanged. Append dated iteration02 intake/attempts/proposed all8row walk to slice-plan/ledger/CCclosing; preserve initial/iteration01 cutoff and all failing attempts. Commit new exact `trace.rs` source path with `git commit --only`, no amend/rebase. Wcommit only named slice execution/ledger/CCclose/new enumerated iteration02 artifacts; protect unknown/index state. No independent acceptance/retro signature byCC.

Return implemented bounded test+both sensitivity results, exact source/planning refs/filelists, focused/default/no-default parallel populations, fmt/lint/Clippy evidence, any unavailable gate, all8proposed dispositions with unchanged runtime/source-date applicability, intake/readback/artifactinventory/bubble-up and explicit clean X/W/index release. No optional feature/test-matrix work, further source fixes or successor slice.

## CDC readiness

Actual failure and complete source methods/fixture/decoder finish inspected. Known one-shot readiness mismatch is sufficient; root expressly authorized the narrow test-only exception. Exact intended/wrong/missing errors and real peer controls are specified, keeping product methods/deadlines untouched and all prescribed parallel gates. Same selected CC/CDC, eight criteria, first four functional repairs and06 endpoint preserved; no unresolved architecture/inquiry choice. This is a source-grounded finite oracle repair, not a request to make an unexplained failure disappear.
