# Slice04 acceptance ledger

Accepted by CDC on2026-11-29 at d88c124632ce0e4b93adee1f70c5671c346e36c7, all seven MC rows DONE. [Signed independent verification](cdc-verification.md) supplies the current source review, reproduced gates and per-row disposition; earlier CC receipts remain source-qualified. Shared corrections are5/5. Root arc composition and hosted delivery remain separate.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MC01 | Public invalid-input repairs retain valid behavior | Existing three-mode RT continuation, full pitch-bend/scale domains; source review | correctness-grade | TD01–03 | done | candidate-closing-report.md; artifacts/cc-initial/mc01-rt-invalid-midi-rerun.log, mc01-midi-pitch-bend.log, mc01-core-quantize.log | New nonfatal error contract documented |
| MC02 | Same LFO10000 fixture retains stdout and CSV exactly | Immutable legacy/current actual byte comparison | serious | TD06 | done | candidate-closing-report.md; legacy-coverage-map.md; artifacts/cc-initial/lfo10000-comparison.status | Explicit source/native dependency lineage |
| MC03 | Inherited Scope transport/capture/CSV relationships remain covered | Existing public workflow strengthened with complete frames and same-capture CSV | serious | TD06 | done | candidate-closing-report.md; artifacts/cc-iteration01/focused-live.stdout; focused-controller.stdout; make-check.stdout; test-app.stdout | No viewport feature or new scenario |
| MC04 | Eight frozen suites have meaningful Rust owners and tracked Python is removed | Actual recipe map, current proofs and exact tracked deletions | serious | TD05/06 | done | candidate-closing-report.md; legacy-coverage-map.md; 8bccdc615c5c77fea97973aea75da681234580f7 | Known optional failing boundary disclosed |
| MC05 | Umbrella application, Make copies, resources, docs and API boundaries are usable | Actual build/copy/launch commands and source/caller inspection | serious | TD04/05/07 | done | candidate-closing-report.md; artifacts/cc-iteration01/primary-empty.status; primary-preload.status; primary-finite.status; artifacts/cc-initial/final-debug-smokes.log; final-release-smokes.log | Empty/preload/run; preserve user README line |
| MC06 | Final feature/target/doc/strict quality gates pass | Exact final matrix, counts, source freeze and retention qualifications | serious | TD07; all prior slices | done | candidate-closing-report.md; artifacts/cc-iteration01/make-check.stdout; test-app.stdout; artifacts/cc-initial/final-library.log; final-library-no-graph.log; final-docs.log; final-build-release.log | No all-targets doctest loss |
| MC07 | Reviewed CI recipe matches final commands and has bounded ordinary test steps | Draft adaptation/actionlint; installation only if explicitly assigned | correctness-grade | Delivery | done | candidate-closing-report.md; artifacts/cc-initial/rust-workflow.yml; rust-workflow.sha256; actionlint-final.log | Root handles main/push/hosted result |

## Approved iteration06 follow-up (existing acceptances retained)

| ID | Criterion | Verify | Status | Evidence / owner |
| --- | --- | --- | --- | --- |
| FE01 | Runtime and four existing fixture allocators use stock collision-safe private directories without changing cleanup ownership | Five-file diff, dependency feature graph, unit invariants | done | d0aaeced; canonical arc iteration06 CDC review; complete five-file diff and feature proof |
| FE02 | Legacy entries cannot block new startup and remain untouched | Same-PID actual-binary expected red before / green after, both sentinels; trace-first limit retained | done | CC red/green and independent PID85034 green; both sentinels preserved; trace-first and historical G2 limits retained |
| FE03 | Affected default/graph-off behavior and quality/build gates are honestly current | Named failed cases and final Make/feature/docs/copy gates, full summaries and checkpoint on unexpected failure | done | Independent Make check1376/0/6; test-app405/0/1/8; former cases, quality/docs/features/copy pass at d0aaeced; historical raw retained |

## Approved iteration07 test-only follow-up

| ID | Criterion | Verify | Status | Evidence / owner |
| --- | --- | --- | --- | --- |
| LC01 | Iterator correction preserves all six existing bit-AND assertions/message | Complete two-line diff, fixed [bool;6] source and named existing test | done | f1681f49 full tiny diff and independent named test167/0; canonical iteration07 review |
| LC02 | Local default1.100.1 package tests/fmt/strict Clippy pass; fresh hosted result remains root-owned | Actual toolchain output/nonzero package population, no policy suppression | done | Independent actual1.100.1/Clippy0.1.100 package167/0/fmt/strictClippy0; fresh hosted46338307562 succeeds at f1681f49; final arc assembly gate remains root-owned |
