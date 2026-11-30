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

## Iteration01 correction outcome

This section updates the proposed CC disposition above; the initial report and its failure chronology remain preserved. Iteration01 prompt SHA-256: `e86931850d2cecc6c588bcca26e662ea730545be72157db64c43760a05cfeee3`. Source edits are limited to the originally assigned `src/reedline_pane.rs` and `README.md`; CDC acceptance is still pending.

### Correction and row update

- **RP01 — proposed-done:** dependencies and executable modes were not changed. All-feature check and strict Clippy pass on the corrected state.
- **RP02 — proposed-done:** existing finite editor behavior is unchanged. The existing Reedline-enabled suite passes 14 unit tests, both real-binary Reedline smoke tests, and 3 doctests; the combined live scenario was rerun by that suite.
- **RP03 — proposed-done, with bounded limits:** post-spawn writer acquisition, reader clone and fallible reader-thread spawn now stay under the retained child/master owner. Every setup error calls `abort`, keeps the original setup error in the anyhow chain, and adds cleanup failure context when cleanup fails. Setup-failure injection was not performed. Abort disconnects the channel, refreshes `try_wait` before signalling only on `Ok(None)`, and uses one deadline from entry for child status and reader readiness. It calls `join` only after `is_finished`; an unobserved reader produces an error. The new finite worker test proves the readiness helper leaves an unfinished handle retained, then joins it after explicit release; it does not simulate an OS or PTY failure. The normal live path still proves child0, EOF/join and outer0. No process-tree/crash guarantee is claimed.
- **RP03 CPR control:** exact focused selector was meaningful red before the callback guard: one test selected and failed because private `CSI ?6n` and intermediate `CSI 6 SP n` both queued replies. After requiring both callback marker options to be absent, the same selector passed one selected test (13 filtered out). Existing split ordinary CPR, query-time position and queue-bound assertions remain in that test.
- **RP04 — proposed-done:** the existing Reedline smoke integration passed both tests, including actual completion/history/paste/fixture/notice/resize/quit and piped-mode controls. The producer sends and joins before `read_line` resumes, so no concurrent-send-during-blocked-read claim is made.
- **RP05 — proposed-done:** README restores the prior host controls, fixture table and executable fixture doctest, standard/Bevy host ownership/schedule/native exit description, and targeted `host_smoke` command from accepted Slice02 source `8c9f80c`; it keeps the Reedline howto, source/API entry points and corrected resource/CPR limits. Prior Slice02 smoke evidence remains qualified to its earlier source and lock; offline dependency resolution had changed compatible pre-existing lock entries. No prior live campaign was repeated.

### Iteration01 gates

| Gate | Result |
| --- | --- |
| Exact callback selector before fix | Red, 1 selected; both unsupported CSI forms added replies. |
| Exact callback selector after fix | Pass, 1 selected, 13 filtered. |
| `cargo fmt --all -- --check` | Pass. |
| `cargo check --locked --all-targets --all-features` | Pass. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | First attempt found one `collapsible_if`; corrected in assigned pane file, final attempt passes. |
| `cargo test --locked --features reedline-pane` | Pass: 14 unit tests, 2 real-binary Reedline smoke tests, 3 doctests. |
| `cargo test --locked --all-features --doc` | Pass: 3 doctests. |

Complete distinct iteration receipts are `callback-red.txt`, `callback-green.txt`, `feature-test-final.txt`, `fmt-iteration01.txt`, `check-iteration01.txt`, `clippy-iteration01.txt`, `doctest-iteration01.txt`, `fmt-final-iteration01.txt`, `clippy-final-iteration01.txt`, and `feature-test-final-iteration01.txt`. The earlier five live receipts and their original execution history above are unchanged. The initial pre-control passing CPR run was not treated as red; only the post-control failure is the meaningful regression oracle.

Current CC proposal is proposed-done for RP01–RP05 with the limits above; CDC must independently review and reproduce before acceptance. Source and W evidence commits will be reported in the handoff.

## Root close-set pointers — 2026-11-30 CST

The preceding CC proposals remain preserved. Independent CDC dadc057 [accepts all five rows](cdc-verification.md) at5817a6b and supplies the [retrospective](cdc-retrospective.md); root accepts UR05 and closes the local slice with the Project3.153/maintainer-guide rollup. CC source/evidence handoff is5817a6b/10ed0ad. No product, Scope or delivery acceptance follows.
