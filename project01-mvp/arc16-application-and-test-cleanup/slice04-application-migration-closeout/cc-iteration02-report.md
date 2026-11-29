# Slice04 iteration02 candidate report

This is the single explicitly approved controlled-host timing-policy follow-up; shared maintenance corrections remain5/5, with no reset. Current W authority authorizes only the two test classifications and module documentation in `crates/oxurack-rt/src/timing.rs`. Scope remains paused. This CC report is proposed evidence, not CDC acceptance.

Source X is branch `codex/terminal-tech-debt-cleanup`, commit `2ccb81ebd650da7d30dec938ec2c5ada65a2f718`, parent `ef727105865b6d13243621a17811ef07546b4466`. The exact staged source allowlist was the single `timing.rs` path; its diff is12 insertions/0 deletions. The only source edits add the required reasoned ignore attributes to `test_precision_sleep_accuracy` and `test_precision_sleep_past_target_returns_immediately`, and document that both elapsed upper-bound checks are opt-in controlled-host measurements rather than shared-runner guarantees. The module docs show the exact command used below. Bodies, predicates and bounds (8–30ms for a10ms request; <1ms for a past target), `test_precision_sleep_no_undershoot`, monotonic/elapsed tests, production logic, dependencies, workflows and all other source files are unchanged.

## Actual checks

| Command | HOST result | Raw evidence |
| --- | --- | --- |
| `cargo test --locked -p oxurack-rt --all-features --lib` | status0; 150 passed, 0 failed, 5 ignored (155 total). Both new ignore reasons are explicit; no-undershoot, monotonic and elapsed functional tests are active. | `artifacts/cc-iteration02/rt-lib.stdout`, `.stderr`, `.status` |
| `cargo test --locked -p oxurack-rt --lib timing::tests:: -- --ignored --nocapture` | status0; exactly the two named probes executed and passed, 0 failed, 153 filtered. | `opt-in.stdout`, `.stderr`, `.status` |
| `cargo clippy --locked -p oxurack-rt --all-features --all-targets -- -D warnings` | status0 | `clippy.stdout`, `.stderr`, `.status` |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked -p oxurack-rt --all-features --no-deps` | status0 | `doc.stdout`, `.stderr`, `.status` |
| `cargo fmt --all -- --check` | status0 | `fmt-check.stdout`, `.stderr`, `.status` |
| `git diff --check -- crates/oxurack-rt/src/timing.rs` | status0; authored source only | `whitespace-timing.stdout`, `.stderr`, `.status` |

All commands used the authorized HOST require_escalated route. Each stdout/stderr/status file was opened for capture at command start. No failures occurred in this follow-up. The full workspace arithmetic (1370 passed/4 ignored to1368/6), RT count (152/3 to150/5), and graph-off umbrella405/1 are prompt predictions; only the RT package matrix above was run. The complete workspace/CI run is root's later fresh delivery gate after independent CDC acceptance; CC did not run it, push, install workflow or claim hosted CI.

The complete issued prompt and current W/AGENTS authority were read. `timing.rs` all166 lines were read before editing. The before hash and frozen final hash are in `artifacts/cc-iteration02/timing.before.sha256` and `source-freeze.sha256`; the one-file patch is `timing.patch`. X now has no staged entries. README remains at SHA256 `ecca19bd32760b79d208236e7738fe4a2b9c1fe49056ae5b6e0dbaa967b4291f`; the original user whitespace residual remains unstaged and byte-identical (873 bytes including LF, SHA256 `90c574f581f4eb688820499c815eee7e3f070f8ce085a5f54bebabc8dd66d9bb`). The unknown `crates/oxurack/examples/rack_live/` cache and forbidden planning audit were not inspected or modified. All tool sessions have completed; no test command remains running.

CDC independent review remains pending. After the exact committed release below, ownership of X, W and index is fully released to CDC/root.
