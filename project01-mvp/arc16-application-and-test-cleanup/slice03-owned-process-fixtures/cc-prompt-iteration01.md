# Slice03 correction01 — released input-batch fix

Same selected CC gpt-6-luna/high; CDC gpt-6.1-sol/high independently reviews. This is Slice03's first corrective assignment and the shared maintenance allowance moves from2/5 to3/5 on execution. No reset. Complete this finite correction and return a committed release. Do not self-accept, begin04, change Scope presentation, open endpoints, or integrate main.

## Baseline, ownership and exact paths

X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, branch codex/terminal-tech-debt-cleanup, HEAD1a0a568d7fcfbefa69963363d08cc8121e90a3f1. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning, branch planning. S=W/project01-mvp/arc16-application-and-test-cleanup/slice03-owned-process-fixtures.

ONLY these existing tracked source paths may change:
- X/Cargo.lock
- X/crates/oxurack/Cargo.toml
- X/crates/oxurack/src/app/live/editor.rs
- X/crates/oxurack/tests/app_cli.rs

Use literal absolute edit paths and verify actual cwd/branch/HEAD before writes/Cargo/Git. Preserve README SHAfd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79, unknown examples/rack_live/__pycache__, all other worktrees/refs and parked Scope41ec357. The forbidden original audit directory is not an input or mutation/staging target. No Python, new source file, dependency platform, library comparison, local fork, registry patch or supervisor.

CC exclusively owns X/index and S/execution-notes.md, proposed ledger.md, candidate-closing-report.md and new artifacts/cc-iteration01 until committed release. CDC/root HOLD overlapping writes/builds after dispatch. All app/PIPE/PTY tests and Git writes use the already-authorized HOST require_escalated route. Redirect raw logs from command outset, preserve every failure, and never whitespace-check raw captures.

## Intake and source-grounded decision

Reuse completed initial03 guideline/source intake, including the full Rust CLI testing guide1–564; do not repeat unrelated history. Before edits, read this complete prompt, cdc-verification.md, current slice/arc ledger, and the complete actual blocks/callers below. Record a brief prospective readback in execution-notes before changing source.

The final baseline full app targets BOTH report57passed/1failed/1ignored. The unchanged slow-stderr case writes eight separate status+CR commands but gets seven queued complete replies; default and no-default raw directories are recorded in the signed review. Root found one bare status CRLF echo between seven Reedline-painted entries. This supports a terminal raw/canonical boundary hypothesis, not a traced proof of every internal event.

The concrete upstream mismatch is independently source-confirmed: crossterm0.29 parses LF as Ctrl-J in raw mode; Reedline0.52.1 maps Ctrl-J to Enter, but its collector stops only on raw KeyCode::Enter. A Ctrl-J plus the next command may share a batch, and processing returns on the first mapped Enter. Released Reedline0.53.0 includes the exact fix, PR1263, mergeba5bd3dfbcbd6a27c902465c70cbbd2e4cb03994. It adds Ctrl-J to line_input_completed, with an upstream pure regression. Official sources:
- https://github.com/nushell/reedline/releases/tag/v0.53.0
- https://github.com/nushell/reedline/pull/1263
- https://api.github.com/repos/nushell/reedline/pulls/1263/files
- https://github.com/nushell/reedline/blob/v0.53.0/src/engine.rs
- https://github.com/nushell/reedline/blob/v0.53.0/src/external_printer.rs
- https://github.com/nushell/reedline/blob/v0.53.0/src/enums.rs

CDC read the complete PR patch through gh api and full released external_printer.rs; engine1390–1435/3580–3600 and enums20–60. Root independently checked the same compatibility boundary. MSRV1.95 and crossterm0.29 stay unchanged. ExternalPrinter<String>::new(2), sender and sync sender types remain compatible; external_printer feature is retained as a no-op. The idle callback remains before external drain, print and repaint; those complete before the next idle callback used for ACK. This source assessment does not substitute for the actual failed-paint/no-ACK/full-book/progress/cleanup tests.

Read current Cargo manifest/lock reedline entry; editor imports, TtyCallback::idle, run_tty printer/idle/repaint wiring and BOTH Signal::CtrlC matches; HistoryItem uses; app_cli HostedPtySession constructor, wait_prompt and ALL its callers, and complete slow-stderr scenario. Inspect released source/API above before dependent compatibility edits. Recover any clipped required text; no broad audit.

## Exact implementation

1. Pin the existing optional Reedline dependency to =0.53.0, retaining its current feature/optional boundary. Resolve Cargo.lock with the smallest precise Reedline update. Inspect the actual lock diff before continuing: permit only the released dependency's necessary resolution, not unrelated upgrades. If a genuine additional compatibility constraint appears, report it before widening scope.
2. Adapt the two private editor matches to Signal::CtrlC(_). Preserve ordinary Ctrl-C's full-session cancellation and ignored-ending branch. Do not apply the returned buffer, add line-cancel behavior, change credits/ACK ordering, history policy, printer capacity, callback cadence, native ownership or strict MIDI stdout. No painter/Scope redesign; incidental dependency painting changes are not a claim that the paused visual defect is fixed.
3. Correct HostedPtySession::wait_prompt's newly introduced fresh-start hazard. Its current callers are startup waits and the constructor may already have captured the initial Ready while waiting for metadata. Preserve an already-observed current empty initial Ready; otherwise wait for a fresh empty Ready after the current boundary. Keep Predicate-only success and error on Closed/Exited. Inspect all callers and keep post-command response/Ready fences intact; do not restore generic stale-history matches or weaken command()/hosted_status_sample.
4. Keep the slow-stderr scenario's original EIGHT SEPARATE status+CR writes, exact eight complete outcomes,250ms unread terminal interval, active independent MIDI drain, sample progression, original deadlines, natural exits, actual parent-live cleanup and full Termios assertions. Do not pace, batch into one write, increase deadlines, lower counts or remove the failing oracle. No new regression platform: upstream's pure control and our recurring real failing witness provide the failure provenance; preserve the complete59-name population and existing controls.

## Validation and return

First compile for concrete API errors, then format ONLY allowed Rust files and inspect the complete source/lock diff. Freeze exact bytes/hashes before final gates. Through HOST, serially:
- cargo test --locked -p oxurack --features app --test app_cli
- cargo test --locked -p oxurack --no-default-features --features app --test app_cli
- cargo test --locked -p oxurack --features app --bin oxurack
- cargo clippy --locked -p oxurack --all-features --all-targets -- -D warnings
- cargo fmt --all -- --check

The full bin population is required because editor/history/printer behavior consumes the upgraded library; grammar-only1 is insufficient. Both actual whole59 app families must pass in normal parallel mode. The sole ignored host adapter remains a helper, not feature coverage. Retain the five product lint pairs/six occurrences for04; no new/test warnings or suppression. Do not duplicate unchanged broad workspace/doc matrices here;04 owns them.

No blind retry if eight-write failure recurs or a new actual failure appears: preserve source/input/raw/status first and localize it. Do not classify old failures as retroactively proven internal traces. Return exact new source/W commits, actual populations/test names, complete output summaries, all attempts, minimal dependency/compatibility diff, unchanged strict stream/admission/cleanup contracts and source-qualified limitations. Include a concise correction to any historical note suggesting a98 installed all host guard receipts: the four remaining receipts were added in1a0, not a98. Distinguish retained zero-byte metadata from an exact read buffer that was not recorded then.

Commit only the four allowlisted source paths actually changed, then exact named W records/artifacts. Verify README/unknown residue/indexes, report owned process cleanup facts without retroactive claims, and release ALL X/W/index to CDC. Original03 hardware gate, Scope pause, accepted01/02 and whole Arc16 endpoint remain unchanged.
