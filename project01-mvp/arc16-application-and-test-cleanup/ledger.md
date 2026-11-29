# Arc16 acceptance ledger

Version 1.6. Shared maintenance corrections: **4/5 on Slice03 correction02 execution**, no reset across slices. Slice02 is independently accepted0b4be59. Independent8c450 passes both59-name families and168 bin units;03 remains unaccepted until the failed-paint error/rescue/EOF proof is repaired. All04/global carryovers retain their owners. Origin records: [maintenance ledger](../artifacts/technical-debt-review-2026-11-28/ledger.md), [CDC audit](../artifacts/technical-debt-review-2026-11-28/cdc-rust-testing-audit.md), [CC audit](../artifacts/technical-debt-review-2026-11-28/cc-rust-testing-self-audit.md). Evidence below is proposed until independently disposed.

| ID | Criterion | Verify / owner | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A16-01 | Ordinary CLI tools replace bespoke paths with preserved public behaviour | Slice01 row walk; CDC | correctness-grade | Approved cleanup | done | reproduced; slice01-cli-test-libraries/cdc-verification.md; source50c1546 | Scoped Clippy carry03/04, full arc gate still owed |
| A16-02 | Ordinary UI automation uses the agreed library and preserves response/stream contracts | Slice02 row walk; CDC | correctness-grade | Approved risk disposition | done | reproduced; slice02-terminal-test-libraries/cdc-verification.md; source0b4be59 | Scoped lint carry03/04; no safety or viewport proof inferred |
| A16-03 | Remaining specialized support is minimal, coherent and checked | Slice03 row walk; CDC | serious | Audits | open | slice03-owned-process-fixtures/cc-prompt.md | Initial assignment; all nine finding dispositions still proposed |
| A16-04 | Accepted slices compose into usable application/build/test delivery | Final real commands, feature matrix and independent root composition gate | serious | Arc outcome | open | — | Root integration follows accepted handoff |
| TD01 | Invalid wire length 0/>3 is distinct nonfatal RT rejection in all three modes, valid bytes preserved | Slice04 retain/review repairs and actual focused tests | correctness-grade | Original TD01 | open | — | |
| TD02 | Invalid PitchBend returns None; all 16384 valid values retain exact mapping | Slice04 focused tests and independent source review | correctness-grade | Original TD02 | open | — | |
| TD03 | Scale quantize clamps all u8 input into 0..127; valid input unchanged | Slice04 exhaustive-domain tests | correctness-grade | Original TD03 | open | — | |
| TD04 | Optional-app umbrella binary, true empty REPL/preload/run and generated bin copy work | Slice04 app/build smoke | serious | Original TD04 | open | — | |
| TD05 | Private app/runtime/test oracle/resources/examples have coherent ownership | Slices01–04 final source/caller inspection | correctness-grade | Original TD05 | open | — | No new public app API |
| TD06 | Meaningful eight-suite obligations map to Rust proof, tracked Python removed, docs work | Slices01–04 parity map and real tests | serious | Original TD06 | open | — | Original fixtures and adaptations identified |
| TD07 | Feature/doc/all-target/finite gates and supported/provisional API inventory are meaningful | Slice04 commands and inventory; CDC/root | correctness-grade | Original TD07 | open | — | |
| TD08 | Presentation debt remains carried | Existing strategic hold; re-enter only on separate Operator authority | correctness-grade | Original TD08 | deferred | Operator hold; parked41ec357 | No visual-resolution claim |
| RTA-01 | Capture/write/cap errors cannot become natural success merely because exit=0 | Slice03 retained completion callers or replaced-case proof | serious | CDC High | open | — | Forced rescue remains failure |
| RTA-02 | Query failure/decode/timeout differs from no match; evidence survives assertions | Slice03 checked query boundary or removal | correctness-grade | CDC Medium | open | — | |
| RTA-03 | Disk I/O is outside capture lock; failed reader cannot strand final snapshot | Slice03 source and discriminating controls or removal | correctness-grade | CDC Medium | open | — | |
| RTA-04 | Established tools replace ordinary machinery; remaining owners are cohesive and justified | Slices01–03 removed/retained caller review | correctness-grade | CDC Medium | open | — | |
| RUST-001 | Wait error is preserved separately from deadline | Slice03 control and affected actual cleanup | correctness-grade | CC Medium | open | — | |
| RUST-002 | Child and failure-receipt ownership precede fallible setup | Slice03 constructor/unwind evidence or replaced owner | correctness-grade | CC Medium | open | — | |
| RUST-003 | Count conversion is checked or stays u64 | Slice03 literal boundary control or removal | polish | CC Low | open | — | No fabricated 32-bit run |
| RUST-004 | Unsafe invariants and required topology-query errors are explicit | Slice03 safe APIs/source review or removal | correctness-grade | CC Low | open | — | |
| RUST-005 | Pure root/run conflict has otherwise valid arguments | Slice03 smallest parser control, retain public test | polish | CC Low | open | — | No duplicate process campaign |
