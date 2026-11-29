# Slice04 iteration02 — approved controlled-host timing classification

Duncan explicitly approved: “Make both timing probes opt-in controlled-host tests, preserving their assertions and functional tests. Continue the bounded follow-up in Autonomous Mode through review, push, and CI. Keep Scope paused”. This authorizes ONE limited follow-up beyond the exhausted shared5/5 allowance; it does not reset that allowance. CDC gpt-6.1-sol/high independently reviews the same selected CC gpt-6-luna/high. No new model or scope question.

Start at X `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, branch codex/terminal-tech-debt-cleanup, source `ef727105865b6d13243621a17811ef07546b4466`. W is the existing planning worktree. Main/origin already contain ef; root handles later integration/push/fresh hosted CI. Existing four children, TD01–07 and local composition remain accepted; this assignment addresses OPEN CI01 only.

## Intake and ownership

Read this complete prompt, the current W/AGENTS authority and full existing `X/crates/oxurack-rt/src/timing.rs` (166 lines at ef). Retain your completed Rust2.0/CLI-testing06 and testing-discipline intake; no broad framework/history reread. Before edits send a concise factual readback: exactly two opt-in attributes, unchanged bodies/bounds/production and active functional tests, exact selector and shared5/5 plus one separately authorized follow-up. Resolve any actual mismatch before dependent edits; otherwise proceed without waiting for another permission.

After dispatch you solely own X/index and these named W records beneath the existing Slice04 directory: `cc-iteration02-report.md` and new `artifacts/cc-iteration02/`. CDC/root HOLD overlapping mutations and Cargo until exact committed release. The ONLY source edit path is `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/crates/oxurack-rt/src/timing.rs`. Verify cwd/branch/HEAD, empty index and protected README before writes. README SHA is ecca19bd32760b79d208236e7738fe4a2b9c1fe49056ae5b6e0dbaa967b4291f; its original873-byte residual line SHA is90c574f581f4eb688820499c815eee7e3f070f8ce085a5f54bebabc8dd66d9bb. Do not edit/stage it or inspect/clean unknown cache or the forbidden original audit. Use absolute source paths and authorized HOST Git/test routes.

## Exact change

Add `#[ignore = "controlled-host timing measurement; run timing::tests with --ignored"]` only to `test_precision_sleep_accuracy` and `test_precision_sleep_past_target_returns_immediately`. Preserve their complete bodies and assertions, respectively8–30ms for a10ms request and<1ms for a past target. Keep `test_precision_sleep_no_undershoot`, monotonic-clock, elapsed and all other functional tests active. No production statement, tolerance, timing algorithm, dependency, harness, clock abstraction, concurrency, workflow or Scope change.

Add a short module documentation section explaining these two elapsed upper-bound checks are opt-in controlled-host measurements, not guarantees for a shared runner. Show this ordinary command in a bash code fence:

`cargo test --locked -p oxurack-rt --lib timing::tests:: -- --ignored --nocapture`

It must select exactly the two measurements after the attributes are added. Do not mark other tests ignored or alter their predicates. This is an explicit validation-policy change, not unchanged default coverage: expected full-workspace arithmetic is1370passed/4ignored→1368passed/6ignored; RT152/3→150/5; umbrella-only graph-off405/1 is unchanged. These are predictions until actual corresponding runs, not invented results.

## Proportionate proof and return

Finish formatting and freeze exact bytes before final gates. Preserve raw output/status from command start and all failed attempts. Run HOST: (1) `cargo test --locked -p oxurack-rt --all-features --lib` with actual full target names/results, showing the functional tests active and exactly the two added ignore reasons; (2) the exact documented opt-in command, requiring both named tests actually pass and exactly two execute; (3) `cargo clippy --locked -p oxurack-rt --all-features --all-targets -- -D warnings`; (4) `RUSTDOCFLAGS="-D warnings" cargo doc --locked -p oxurack-rt --all-features --no-deps`. `cargo fmt --all -- --check` and authored source whitespace check must pass. No serial substitute, threshold change, new collector or retry-to-green. A new failure is evidence to report before another speculative change.

Do not repeat legacy/LFO/Scope/UI campaigns or the full workspace locally without an actual concern: their source is unchanged, and root will run a fresh complete hosted workflow after independent acceptance. Inspect the complete one-file diff to prove production/test bodies are unchanged. Commit ONLY timing.rs with an exact staged allowlist, then only the named W report/raw artifacts separately; never broad-stage or include generated executables. Return source/W refs, actual selectors/counts/tool mode, retained-proof scope, README/index/process facts and explicit ALL release. No acceptance claim, main/push/CI rerun or further correction is authorized to CC.
