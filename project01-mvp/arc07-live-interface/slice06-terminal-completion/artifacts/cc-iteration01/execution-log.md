# CC correction01 execution log

Current assignment: `cc-prompt-iteration01.md`, SHA256 `a854f06cb8d6cda2b4a9f91407a1a71d3d3dba0a197c5d39ca2a542bd5f2303b`, issued `c99421b3723b814b797a88715c22f796997b67e`. Predecessor prompt SHA256 `3815f6b22e212e80f0ad719dc7cdf764f17f809b7959948411f8b86d3ff60c42`. Starting source `7c4d44bb6a4da5089981dc866443cc8c7ce2fb36`; starting W `c99421b3723b814b797a88715c22f796997b67e`.

## Chronology

1. Preflight: X branch `codex/arc07-terminal-completion`, clean tracked/index at `7c4d44b`; W planning at `c99421b`, clean tracked/index except the sole protected original untracked audit. Prompt SHA matched. The protected audit directory was not read or changed.
2. Two read-only navigation attempts failed before source editing: SHA command first used an incorrect relative D path; one initial `wc`/`rg` used repository-root-relative locations for files that live under X; initial planning path probes guessed `project-plan.md`, `arc07-live-interface/arc-plan.md`, `project01-mvp/AGENTS.md`, and `project01-mvp/status/project01-mvp.md`. Correct absolute prompt and W/P paths were then used. These are setup/path failures, not validation results; no files were modified by them.
3. Prospective correction01 intake/readback was added to `slice-plan.md` before any source mutation. Full manifest, exact four findings, pinned Reedline source, negative probes/raw tails, F01–F04 implementation shape, and why weaker checks do not discriminate are recorded there.
4. CDC prior observations were read as prior-source evidence only. The first diagnostic cleanup attempt remains preserved by CDC; it combined Escape+Ctrl-U, produced `uquit`, and its diagnostic watchdog killed the parent. It is not treated as product cleanup proof.

## Frozen candidate and final gates

Pending implementation. Record each command, actual source identity, exit status, stdout/stderr/terminal files, populations and applicable retained evidence below as it occurs. Keep development attempts distinct from the final frozen run set. Do not claim an unrun gate passed.
5. Development helper unit run on source `7c4d44b` plus uncommitted correction: `cargo test --locked -p oxurack --example rack-live completion::tests::` exited0, 9 passed/0 failed/102 filtered. Existing `block v0.1.6` future-incompatibility note appeared.
6. Development default binary build on the same source/harness working tree: `cargo build --locked -p oxurack --example rack-live` exited0; same existing block warning.
7. First authorized development PTY command `PYTHONDONTWRITEBYTECODE=1 python3 crates/oxurack/examples/rack_live/completion_regression.py` exited1 in the newly added Down-draft assertion at line143. The actual latest terminal tail was `[ready]> `, so the product had restored an empty line; the harness assumed a `|` prompt marker and was wrong. This failed attempt is preserved in the assistant/tool record and addressed narrowly by matching the harness's observed existing `[ready]> ` prompt. It is not counted as a passing PTY result.
8. Second authorized development PTY attempt, after correcting the prompt-marker assertion, exited1 at the unpatch result wait. Raw terminal proves all three new selections worked (`TM_MAIN`, `CLOCK`, occurrence `0`), but the harness passed only one final Enter after occurrence menu appearance; that Enter accepts the highlighted occurrence and does not submit it. Corrected the PTY recipe to send a separate final submission Enter after explicit occurrence acceptance. No product mismatch was observed in this attempt; it exposed a harness key-sequencing error. This attempt remains a failed development receipt, not a passing final gate.
9. After correcting the empty-draft oracle to the actual `[ready]> ` marker, a second PTY sequencing failure revealed that occurrence acceptance and command submission require separate Enter presses. The raw owned terminal from that attempt showed successful `TM_MAIN`, `CLOCK`, and occurrence `0` menu selections. The script was repaired to explicitly accept `0`, then call `submit_selected` for the separate submission.
10. With the candidate line changed to set scalar `.25` before the wrong-tail getter (exact F03 oracle), development sequence passed: fresh default binary build exited0; authorized `PYTHONDONTWRITEBYTECODE=1 python3 crates/oxurack/examples/rack_live/completion_regression.py` exited0, strict MIDI stdout rows4. Full text receipt: `dev-completion-pty-host-final-contract.log`.
11. Frozen code+harness boundary `source-freeze-01.sha256`: X base remains `7c4d44b`; three file hashes are recorded there. Only the three allowlisted paths are modified. `git diff --check` exited0. No further source/harness edits after freeze; prescribed final gates start below.

### First frozen-gate boundary superseded by format-only source delta

The first frozen boundary `source-freeze-01.sha256` was followed by default/no-default all-target tests (both exit0), default/no-default doctests (both exit0), then `make lint` (exit2): its Clippy stage passed, but `cargo fmt --check` listed formatting-only diffs in the two changed Rust files. This source delta invalidates that first frozen gate set for current-source acceptance. I will apply rustfmt only to the two changed Rust files, retain freeze01 and these earlier results as intermediate observations, then establish freeze02 and rerun the complete prescribed final set. `final-all-targets-*.log`, `final-doc-*.log` and `final-make-lint.log` are the raw receipts. No product assertion or behavior changed in response to this formatting failure.

### Current final freeze02

After rustfmt-only edits to `completion.rs` and `editor.rs`, `git diff --check` exited0 and exactly the same three authorized paths remain modified. The new input hashes are recorded in `source-freeze-02.sha256`; completion_regression.py is unchanged from freeze01. Freeze01 and the associated partial final results remain preserved as intermediate. All gates below must use freeze02. No further source/harness edits are planned.

## Freeze02 prescribed final gate receipts

All commands below consume the `source-freeze-02.sha256` Rust+harness input. Exit statuses are shell results. Full stdout/stderr logs are retained in this directory.

* `cargo test --locked -p oxurack --all-targets`: exit0; 22 executable populations; 313 passed,0 failed. Includes nine completion grammar tests and the configured 1001-entry/newest-1000 history test.
* `cargo test --locked -p oxurack --all-targets --no-default-features`: exit0; 22 populations; 311 passed,0 failed. One existing `unused_mut` warning at `crates/oxurack/src/cables.rs:414`; both configurations also retain the dependency `block 0.1.6` future-incompatibility notice.
* `cargo test --locked -p oxurack --doc` and `cargo test --locked -p oxurack --doc --no-default-features`: both exit0; each 1 executable doctest +3 compile-fail doctests passed.
* `make lint`: exit0; strict Clippy stage passed and repository formatting check passed.
* `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings`: exit0.
* `RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps`: exit0.
* Four prescribed builds all exit0: rack-live no-default, turing-machine-midi no-default, turing-machine-midi default, rack-live default. Each has its own log.
* A fresh default `rack-live` build immediately preceded each full script. `completion_regression.py`: exit0; F01 actual Tab target module/port/occurrence selections and Enter disconnection; F02 U+2003 module+parameter selection and getter result; F03 `inv|ZZ` selected/executed getter at `.25` and setter at `.375`, literal argument preserved and read back; F04 submitted history set `.5`, Up edit to `.75`, Enter, fresh getter `.75`, Up/Down empty-draft assertion; prior note/tombstone, label, refresh, Scope, watch/partial-input and strict MIDI stdout4 checks all remain. Log `final02-completion-pty-host.log`.
* Canonical `pty_regression.py`: exit0. Log `final02-canonical-pty-host.log` records 12/12 ordered pipe requests, 64/64 burst requests, persistence/fresh process, TTY and EOF/Ctrl-C, full termios equality/helper reap, controlled ACK/failure/child-death/fatal cases, sample300 watch/partial redraw and strict MIDI stream.
* `trace_regression.py`: exit0, six cases in `final02-trace-host.log`: `released`0 expected0 /68 product rows; `held-failure`1 expected1; `combined-watch-cancel`1 expected1; `closed-reader`1 expected1; `slow-stderr`0 expected0 /256 product rows; `playing-command-flood`0 expected0 /286 product rows. Each receipt says all child PIDs reaped; the expected negative-control exits are not failures of the suite.
* `shutdown_regression.py`: exit0; all eight contracted shutdown cases passed (including expected error exits, worker reaps/full terminal restoration, and foreground watch/save/fresh/quit); full output `final02-shutdown-host.log`. It contains two renderer-stall timing repetitions in the detailed receipt.

Each script above was invoked with `PYTHONDONTWRITEBYTECODE=1` and direct authorized host local IPC. No sandbox-denial retry was needed or manufactured; no native endpoint was opened. No source/harness change occurred during/after freeze02 gates. Earlier freeze01 default/no-default/doctest receipts are preserved but superseded for acceptance by freeze02; the freeze01 `make lint` format-only failure is retained.


## Artifact inventory and final ownership

`artifact-inventory.txt` is the exact enumerated contents of this iteration artifact directory, including the two preserved failed PTY attempts. Correction source is `321939db8dcab403a9ff65210b58d13393ec0f72` on X; source diff is exactly the three allowlisted product paths. All8TC remain proposed-only/open. W records now contain the dated iteration intake/execution, all-row ledger proposal and CC close append; CDC verification remains pending.

A first planning evidence `git commit --only` attempt exited1 because newly created, still-untracked artifact paths are not yet known to Git; that command also accidentally included one nonexistent placeholder path. It did not alter HEAD or index (confirmed empty); all files and the protected audit remained unchanged. Recovery is exact-path `git add` of only the enumerated CC files, followed by `git commit --only` with the same exact path list. This attempt is retained here; no broad add is used.
