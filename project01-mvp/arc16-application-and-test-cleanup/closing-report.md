# Arc16 closing report

**CLOSED — root independently accepted the CDC assembly on 2026-11-29 CST.** Source and local/remote main are `f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7`. CDC authored the assembly; root independently accepted it in the final gate linked below. The [canonical verification](cdc-verification.md) contains the independent child, composition, correction and delivery records. The [root final gate](cdc-verification.md#root-final-independent-arc-closure--accepted) records closure authority and evidence limits.

## Capability and four-slice walk

The approved capability was a real umbrella-crate application, maintainable Rust integration tests using established tools, removal of replaced ordinary machinery and eight tracked Python harnesses, and preserved useful runtime/seeded/persistence behavior. It is delivered on main with successful hosted validation.

| Slice | Delivered result | Independent acceptance |
| --- | --- | --- |
| 01 — CLI test libraries | Direct assert_cmd/predicates/assert_fs owners for ordinary CLI/config/finite cases; replaced bodies removed | [Review](slice01-cli-test-libraries/cdc-verification.md), source 50c1546 |
| 02 — terminal test libraries | Dev-only termlens screen/input flows for history, editing, completion, watch and save/reload; mixed process obligations retain their owners | [Review](slice02-terminal-test-libraries/cdc-verification.md), source 0b4be59 |
| 03 — owned process fixtures | Necessary Unix pressure/protocol/foreground-host support retained with typed errors, complete capture, bounded ownership and all nine audit dispositions | [Review](slice03-owned-process-fixtures/cdc-verification.md), source 3bae6e4 |
| 04 — application migration closeout | Private umbrella application, empty REPL/--patch/run, resources/API inventory, Make copies, Rust parity and exact tracked Python removal; final repairs and delivery | [Review](slice04-application-migration-closeout/cdc-verification.md), initial d88c124; canonical follow-ups through f1681f49 |

TD01–07, all four RTA findings and five RUST findings are disposed in the [ledger](ledger.md). All four planned slices are present. TD08 presentation work was explicitly deferred, not delivered or silently dropped. No Scope viewport/Ratatui feature, general MIDI-input module, transport bridge, new public example or release was added.

## Composition and final validation

Root independently exercised the assembled copied application at ef727105: empty true-Null startup; patch preload/status/quit; finite zero-sample operation; and nonempty LFO10000 playback with four selected Scope signals. The actual nonempty result was 78 MIDI rows and 40,079 CSV lines including the header, with stdout SHA 0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8 and CSV SHA c4c8440df6084855267bee04b63afdbd1d19a3fc7c229be2437cd1d61f147264. Its complete files matched the accepted captures; the separate MIDI-only 79-line CSV is not the selected-signal capture.

That composition remains dated/source-qualified at ef727105. Later reviewed changes concern startup/IPC allocation, validation policy/profile, CI retention and a test loop; the finite simulation, selected-signal capture/serialization, fixture and MIDI-format algorithms did not change. Current full runtime/Scope/CSV tests and copied-startup checks supplement that retained composition. Zero-sample smoke alone is not nonempty MIDI, selected-signal, hardware or musical proof. See the complete invocation and payload links in [root composition](cdc-verification.md#root-independent-composition--pass-main-delivery-pending).

Fresh hosted [run 46338307562](https://github.com/oxur/oxurack/actions/runs/46338307562), attempt 1 at exact f1681f49, is successful. Root recorded all 69 result lines with zero unmatched lines:

| Hosted population | Actual result |
| --- | --- |
| Workspace all-feature/all-target plus doctests | 45 blocks: 1376 passed, 0 failed, 6 ignored |
| Graph-off application profile | 22 blocks: 405 passed, 0 failed, 1 ignored, 8 filtered |
| Both no-app library modes | 2 blocks: 154 passed, 0 failed |

These are overlapping execution populations, not unique-test totals. All required debug/release build and copy, copied startup, formatting, strict Clippy, warning-free docs and clean-source gates passed on Rust/Cargo 1.100.1. Only failure-artifact upload was skipped on success. Root separately verified remote main and fresh local-main build/copy/isolated true-Null exit 0 with empty stdout. [Original identity/log and delivery](cdc-verification.md#root-delivery-of-iteration07--main-pushed-and-hosted-ci-successful) remain the evidence, not a reconstructed receipt.

## Drift, failures and project bubble-up

The versioned arc plan preserves changes: established CLI/UI tools replaced the prescribed bespoke approach; legacy script relocation became Rust-only coverage/removal; dependency/toolchain and ownership boundaries were clarified. Subsequent explicit approvals classified two unchanged upper-bound timing probes as opt-in controlled-host checks, retained functional timing checks, selected eight duplicate graph-off pressure exclusions with full default pressure coverage, and authorized startup handshake/error visibility, collision-safe allocation and the exact test-only Clippy correction. The original 5/5 allowance was exhausted, never reset; later follow-ups and inquiries had separate Operator authority.

CI01's current delivery obligations and root final closure gate are satisfied; CI01 is DONE. F1 retains the unknown cause of the old graph-off status failure: the approved revised matrix now exercises the full pressure family in default mode and excludes exactly eight duplicates graph-off. F2's active closed-PIPE/true-Null/copied startup passes after reviewed repairs; the original silent exit's cause remains unproved. F3's actual Rust 1.100.1 lint passes after the two-line test correction. G1/G2 have current regression proof; G2's missing original PID/path is not invented. Every old failed run remains failed history.

The project receives the usable `oxurack` application and Rust test/build infrastructure. Original MVP/hardware/release criteria are unchanged. Arc07 software acceptance pins now reside in main; integration is not a new physical acceptance. Original Slice03 CC09 remains open. TD08 and unaccepted Scope 41ec357 remain parked under the [strategic hold](../arc07-live-interface/slice11-scope-viewport-sizing/artifacts/strategic-hold-2026-11-28.md). Following root acceptance, the next discussion is the existing Scope/Ratatui roadmap checkpoint; no implementation, new arc or detailed successor plan is opened here. Remaining transport, baseline-module and final-validation owners stay in the existing roadmap.

The [CDC retrospective](cdc-retrospective.md) records lessons and remaining limits. Root's independent closure review is complete. Stop at Arc16; no tags, publication, native endpoint, source change or Scope advancement follows from this report.
