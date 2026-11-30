# Arc17 Slice03 CC result

**CC disposition:** partial; RP03 remains open for independent disposition. Other rows are proposed-done. CDC acceptance is pending.

**Assignment:** `cc-prompt.md`, SHA-256 `77c55e866c9b428e6674fec1482f5598c42b50336705b8cdd7c55a02b3dc442c`.

**Source:** X branch `codex/ratcn-foundation-spike`, commit `f1d8043348310792090949b6a0afdb42dcd73300`, based on `8c9f80c890daa5196c1ec3ee0a71e694938b4b76`. Exactly the eight assigned standalone-package paths were committed.

## Intake and dependency resolution

Read the complete prompt, Arc17/Slice03 plan and ledger, current Slice02 history/report, all original package code needed for composition, Arc07 handbook03/05, and the cached Reedline 0.53.0, portable-pty 0.9.0, vt100 0.16.2, tui-term 0.3.4 and termlens sources. The `DefaultCompleter::with_inclusions` route, `MenuBuilder` import, suspended `HostCommand` read-line flow, `ExternalPrinter` sender, vt100 callback/screen API, and portable-pty reader/writer/resize/status APIs were source-checked. The lock was read as a structured dependency projection: selected exact versions and all source-less/nonregistry entries; no full lock checksum reread. Baseline and eight new/existing paths were checked before edits. Intake extents and chronology are in `artifacts/cc-initial/execution-log.md`.

`cargo generate-lockfile --offline` after adding the approved feature dependencies re-resolved the whole standalone lock: Cargo reported 310 packages and “highest Rust 1.100.1 compatible versions.” Besides new dependencies, existing compatible versions changed, including bytes/event-listener/heapless/pin-project and wasm-family packages. This was resolver output, not hand-edited pinning. Prior Slice02 live evidence is source-qualified to the accepted `8c9f80c` state and its pre-Slice03 lock; it is not presented as proof against this re-resolved lock. Slice02's live campaign was not repeated.

Direct selections are Reedline 0.53.0, portable-pty 0.9.0, vt100 0.16.2, tui-term 0.3.4 and anyhow 1.0.105. Reedline's default feature set is empty; SQLite/clipboard are off. tui-term uses its stable vt100 widget. The existing Bevy host remains optional and unchanged.

## Results

The feature-gated same-executable outer/child implementation uses one PTY child, one blocking reader thread, a 16×8192-byte bounded channel, an outer-owned parser/single writer and up to one joined finite producer thread on F2. The actual live termlens flow passed completion menu/selection of 0.25, fresh result ordinal, history recall/resubmission, status, held multiline paste followed by explicit submit, retained draft during F8 fixture refresh and F2 external notice, 120×30 resize preservation, then child code 0, reader EOF/join and outer code 0. Attempt five recorded outer PID 24249 and child PID 24250. The producer is joined before Reedline resumes and the notice was observed alongside the preserved draft. No MIDI/stdout or product integration claim is made.

| Required gate | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass after `cargo fmt --all`; first check found only formatting differences. |
| `cargo check --locked --all-targets` | Pass. |
| `cargo check --locked --all-targets --all-features` | Pass. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | First run found one `while_let_loop` diagnostic; converted the receiver drain to `while let`; rerun pass. |
| `cargo test --locked` | Pass: 9 preserved unit tests, 2 preserved doctests. |
| `cargo test --locked --features reedline-pane` | Pass: 13 unit tests, 2 Reedline integration tests, 3 doctests. |
| `cargo test --locked --lib --all-features` | Pass: 13 unit tests. |
| `cargo test --locked --all-features --doc` | Pass: 3 doctests. |

## RP01–RP05 row walk

| Row | CC proposal | Evidence / boundary |
| --- | --- | --- |
| RP01 | Proposed-done | Optional exact-version dependency set, same-executable typed child mode, locked default/all-feature checks and strict Clippy. No root manifest/lock change. |
| RP02 | Proposed-done | 13 unit tests cover preserved state, literal semantic results/ordinals, real completer values/spans, CPR split/query-time/overflow and key forwarding. Compiled `CommandState` doctest; live exact 0.25 response, history, paste and held draft. |
| RP03 | **Open / partial** | Normal flow proves child exit0 and reader EOF/join. Three source gaps remain: post-spawn writer/reader acquisition uses `?` without explicit kill/reap; error abort bounds child status but then has no independent bounded reader-completion wait before `join`; CSI callback ignores intermediate/private markers and may answer nonordinary `6n`. README discloses these. Consolidated correction is for CDC to disposition; do not infer error-path or private-query proof. |
| RP04 | Proposed-done | Attempt-five actual compiled binary via termlens completed the combined editor/fixture/notice/resize/quit flow; outer 0, inner 0, reader joined. Piped host and hidden-child rejection also passed. No exact notice-send-while-blocked, MIDI, physical terminal or process-tree claim. |
| RP05 | Proposed-done | README now documents exact run/feature commands, source/API entry points, owners, limits and current RP03 gaps. New semantic doctest compiles. All assigned standalone gates pass; CDC review/retro remain pending. |

## Supporting artifacts and bubble-up

`artifacts/cc-initial` contains one append-only execution log and five distinct live receipts: `reedline-live-first.txt` through `reedline-live-fifth.txt`. They preserve the initial wrong readiness oracle, two completion-menu failures (the default completer omitted decimal punctuation; then the host omitted Tab forwarding), the post-quit alternate-screen assertion failure despite inner/reader/outer success, and the final passing flow. The first attempted receipt redirection failed before Cargo because the assigned artifact directory did not yet exist; it did not start a test. The artifact directory was then created and every test attempt retained separately.

The adapter is viable for one local real-editor pane: one child process, one reader thread, 128 KiB maximum queued chunk payload plus parser state, and one temporary joined producer thread for the notice. The normal path is demonstrated; bounded failure cleanup and strict ordinary-CPR matching remain unsettled. The specimen does not decide product MIDI routing, command grammar, history persistence, editor policy, Scope/device integration or broader terminal compatibility. No follow-on work is authorized here.
