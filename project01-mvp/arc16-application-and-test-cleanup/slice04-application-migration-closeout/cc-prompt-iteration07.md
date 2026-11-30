# Slice04 iteration07 — approved test-only Clippy correction

Duncan approved “yup, let's get CI green :-D”: the settled two-line correction, independent review, root push and one fresh full CI run. This separately approved follow-up does not reset original5/5 or authorize Scope advancement. Same CDC gpt-6.1-sol/high; REUSE selected CC /root/cc_fileexists_repair gpt-6-luna/high with its actual retained CF3.0.1/authoring07/Rust2.0/testing06 intake. Root dispatches after CDC's planning-only release. Predecessor cc-prompt-iteration06.md remains accepted; THIS is the current assignment.

X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, branch codex/terminal-tech-debt-cleanup, source d0aaeced76c7e23a8ec8cc6d38b35ca65dca2e44. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning, intake9c0671d. After dispatch CC owns X/index and only Slice04 cc-iteration07-report.md plus optional artifacts/cc-iteration07. Root/CDC HOLD overlapping writes/Cargo until committed release. Preserve unknown bytecode, forbidden original audit and parked Scope41ec357 without reading/traversing/cleanup. README is clean at cf463fe879a805462949a3c9180a110dcb032a0265ee560224e4a437f8d944eb after Duncan's explicit restoration; do not edit it.

Required-full: this prompt, current slice-plan.md and ledger.md. Required-section: current iteration07 authority in W/AGENTS.md and Arc16 arc-plan.md; hosted diagnostic artifacts/ci-46335742539-attempt01.log164–198 and actual toolchain records in attempt01-full.log183–196; X/AGENTS.md; engine.rs1043–1072 and outputs.rs46–51. Reuse completed unchanged guide readings; do not reload whole history/guides. If required context is genuinely unavailable, recover its exact relevant extent before dependent work. Briefly record actual read extents and source-cited readback in the existing report, then execute without another permission question. Reading/metadata are not test proof.

## Exact source change

ONLY allowed product source path:
`/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/crates/oxurack-mod-turingmachine/src/engine.rs`

Inside existing cfg(test) `test_all_ones_register`, replace precisely:

```rust
for n in 0..6 {
// ... existing formula/assertion ...
    outputs.pulses[n],
```

with:

```rust
for (n, &pulse) in outputs.pulses.iter().enumerate() {
// ... identical formula/assertion ...
    pulse,
```

`StepOutputs::pulses` is `[bool; 6]`: enumeration still checks exactly n=0..5 and each same adjacent-bit AND. Preserve the formula, six checks, assertion message, setup/seed/ticks/test name and everything else. No runtime, warning allow, toolchain pin, dependency, workflow, new test/harness or sixth allocator-file change. This idiomatic iterator correction resolves the actual hosted needless_range_loop diagnostic; don't weaken the oracle. Complete diff must show only these two replacements.

## Operator-owned toolchain update and gates

Duncan is updating local default Rust to1.100.1. CC may edit the two lines independently, but BEFORE Cargo validation record `rustc --version` and `cargo clippy --version`. Require actual default rustc1.100.1 and ready corresponding Clippy1.100-series (normally0.1.100; record exact output). If update is incomplete/Clippy still old, HOLD Cargo gates and surface to root; do not install, run rustup, change defaults, force cargo+1.100.1 or compete with the Operator's update. Do not treat the lint's1.100.0 documentation URL as the actual hosted toolchain version; hosted rustc/cargo was1.100.1.

After readiness, run ONCE:

- `cargo test --locked -p oxurack-mod-turingmachine --all-features --lib` — full package library population; require actual named `engine::tests::test_all_ones_register ... ok`, not a zero-selected filter.
- `cargo fmt --all -- --check`.
- `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings`.
- `git diff --check -- crates/oxurack-mod-turingmachine/src/engine.rs` and inspect the complete two-line diff.

Use verified absolute X cwd/branch before writes/Cargo/Git; app/native-capable tests and Git use already-authorized HOST route, no repeated restricted probes or endpoint connection. Retain actual commands/status/output and failures in the named report/raw; no new collector, per-command framework or fake receipt. An unexpected failure is preserved/surfaced before retry or broader fix; no warning suppression or local UI/pressure campaign. Existing runtime proof is retained at d0aaeced: hosted69 blocks (1376+405+154 passes), zero failures; docs/release were skipped after strict lint failed. The fresh approved full workflow, not those skipped gates, supplies final hosted proof. No old failure is relabelled a pass.

Commit ONLY the one explicit engine.rs path, then only named W report/optional raw separately. Return exact source/W commits, real toolchain and nonzero test population/name, full tiny diff, quality results, failures/unrun checks and clean index/README facts; explicitly release ALL ownership. CC does NOT push. CDC independently reviews/reproduces the small affected gates after release; root then fast-forwards/pushes the reviewed one-file commit and observes ONE fresh full CI run to terminal under Duncan's explicit approval. Formal Arc16 close follows only if required delivery/closure gates are satisfied. Scope and original allowances remain unchanged; no successor work.
