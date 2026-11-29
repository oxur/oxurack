# Bounded termlens trial — observations, not adoption

Date: 2026-11-29 America/Chicago. **One bounded trial completed; broader testing design and adoption remain IN PROGRESS / UNDECIDED.** No maintenance ledger row is closed by this assessment. All product implementation remains on HOLD.

## Scope and provenance

Question: can an existing interactive play/status/pause/quit flow use termlens for real screen observations while retaining independent MIDI stdout and checking actual helper cleanup?

This trial exercises only the public playback/dialogue segment already present in `real_tty_completion_history_and_edited_line_execute_commands` and the diagnostics dialogue in `crates/oxurack/tests/app_cli.rs` at source `fe5916157e582b4d22ef1063ffe78a8ba3c83608`. It is a deliberately reduced scenario, not replacement or parity coverage for either entire existing test. Scope/watch/completion/controller/save behaviour was not exercised.

- Actual product worktree: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`.
- Actual binary: `target/debug/oxurack`, SHA-256 `55b2ec99763d2a2cd58d90cc4917f911256ce1dbfcb6ce19bba9a5ac21eb35a6`. `cargo build --locked -p oxurack --features app --bin oxurack` succeeded in 0.29s before the trial; the binary hash was unchanged after it.
- Existing fixture: `crates/oxurack/resources/patches/turing-machine-lfo.ron`; no hooks or native MIDI endpoint.
- termlens **0.11.11**, default features disabled; complete standalone dependencies pinned by the retained Cargo.lock. Rust toolchain used 1.99.1 on macOS. No product dependency or lockfile changed.
- Geometry: **244 columns × 62 rows**. The screen observer retains 200 rows of scrollback.
- Scratch package: `/private/tmp/oxurack-termlens-assessment.Pr4kY2`; source and selected raw observations copied here without editing their bytes. Full host process inventories and original diagnostic logs remain in scratch; only exact owned-worker identities are retained here, avoiding unrelated host process details.
- Executable assessment started at 06:10:58 UTC; the successful run finished by 06:15:51 UTC. Focused review, recordkeeping and completion followed within the declared 20-minute cap. No additional scenarios were opened.

## Concrete method

`tests/interactive.rs` uses Cargo/libtest, `termlens::Terminal::builder`, `size`, command-local environment, `spawn`, `send_str`, `send(Key::Enter)`, `wait_until`, `wait_until_for`, `screen`, `pid`, and `wait_exit`. An intentionally impossible screen expectation must yield the documented Timeout variant. Files are owned through tempfile; known-PID absence uses safe nix `kill(pid, None)` with ESRCH distinguished from other errors. No Python, installed skill edit, example or product change is involved.

The 17-line assessment-only `src/main.rs` is an **exec adapter**, not another supervisor: it opens a unique stdout file, redirects only stdout and replaces itself with the actual product. The PID therefore remains the product PID. Stdin and stderr remain on termlens' PTY. This adaptation is necessary because stock termlens has no public stdio override and merges the three streams. It proves a separate **file sink**, not an anonymous pipe, no-drain condition or equivalent backpressure.

Stimulus: wait for initial ready prompt; observe the two actual direct workers; reject an impossible screen; `play`; observe its screen reply and independent stdout-file progress; `pause`; require a paused-at-positive-sample reply (excluding the startup sample-zero text); `status`; require its running=false response and prompt; `quit`; require natural code 0. Then validate newline-complete MIDI, sample ordering, legitimate note/control message bytes, the first note-on/off pair against a finite same-fixture run, and final all-notes-off/all-sound-off messages. Diagnostic contamination is explicitly rejected. Observe exact product/helper PIDs and their IPC paths after exit.

## Attempts retained

| Attempt | Observation | Disposition |
| --- | --- | --- |
| Crate lookup, restricted | crates.io name resolution failed; command exited 101. | Host-access lookup downloaded pinned 0.11.11. Original output is in the chat tool transcript; no standalone raw lookup log was created. |
| Compile 01 | E0277: the assessment supplied `wait_until_for` arguments in the wrong order. | Checked the pinned source/API: predicate first, Duration second. Original compiler output remains in the tool transcript; intermediate source variants were not separately preserved. |
| [02 restricted](observations/attempt02-restricted.log) | Product exited before ready; screen contains Operation not permitted. | Preserved. The error string alone establishes no specific failing syscall or library cause. Unchanged host-access retry followed. |
| [03 host](observations/attempt03-host.log) | Product reached play, but waiting on file growth through a screen predicate timed out. MIDI file subsequently contained output. | Assessment error: terminal waits are notified by terminal changes, not external file writes. Replaced only that wait with a short deadline-bounded file-progress poll. On Drop the known processes disappeared, but two IPC directories remained; see below. |
| [04 host](observations/attempt04-host.log) | Natural product exit 0; the MIDI validator rejected legitimate B0 cleanup messages. | Assessment error: admit and explicitly verify all-notes-off/all-sound-off. No product change. |
| [05 host](observations/attempt05-host.log) | **1 passed / 0 failed / 0 ignored, 2.27s.** | Supports only the narrow conclusions below. No repeated statistical/reliability campaign. |

The final standalone source passed `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`; the [Clippy log](observations/clippy.log) is retained. Product-wide gates were not rerun. Fixes were confined to the assessment; no product defect was established by these failed attempts.

## Successful observations

The successful case is [case-ZsX2BY](observations/case-ZsX2BY/summary.txt). Its saved result is Ok.

- The actual input/output dialogue reached ready, playing, positive-sample pause, status and natural quit. Text was observed through termlens' terminal emulator, rather than by stripping escape codes from the output byte stream.
- Separate stdout contained **eight MIDI rows**, with no prompt or diagnostic text. The first pair was `376|90 43 41` and `501|80 43 00`, equal to the same-fixture finite reference. Pause occurred at sample 640 in this run; the trailing rows included note release, `640|B0 7B 00` and `640|B0 78 00`. This wall-clock-dependent pause sample is an observation, not a fixed oracle.
- The wrong-screen predicate timed out and a MIDI copy contaminated with diagnostic text was rejected.
- Product PID 7898 exited successfully; trace PID 7899 and editor PID 7900 had been observed as its direct children. All three returned ESRCH after natural quit, and both exact IPC directories were absent. These are product happy-path cleanup observations, not evidence that termlens itself supervised every descendant.

Artifacts include intermediate/final screen text, independent stdout, same-fixture finite reference, exit status, exact owned-worker identities, cleanup receipt and the negative screen result. The screen snapshots use `full_text()` and therefore include scrollback: the 102-line status artifact is **not** proof that the entire status fitted the 62-row viewport.

## Cleanup and capability limits

Independent CDC source review found stock Unix spawning merges stdio and creates a session leader. Its continuous reader cannot preserve intentionally unread-terminal pressure tests. Drop attempts group hangup/kill and bounded direct-child reaping, but skips group signaling after `wait_exit` has reaped the leader; escaped process groups are outside that mechanism. `wait_exit` may return the child status after its 500ms PTY EOF-drain limit expires. Therefore success status is not a complete-output or whole-process-tree oracle. See pinned source: [spawn](https://docs.rs/termlens/0.11.11/src/termlens/spawn.rs.html), [terminal lifecycle](https://docs.rs/termlens/0.11.11/src/termlens/terminal.rs.html).

In failed host attempt03, termlens Drop left no recorded product/helper PIDs running, but `/tmp/oxurack-ui-7176-1` and `/tmp/oxurack-trace-7176-1` remained. Their directory listing was [recorded](observations/failed-attempt-ipc-before-manual-cleanup.txt); root removed only those two known assessment-owned directories after checking the exact recorded PIDs were absent. Do not count that manual cleanup as natural product shutdown or a passing trial. Later all-attempt known-PID inventory returned no rows; its empty receipt and explicit ps exit 1 are observations, not a general host inventory assertion.

The independent review of the saved successful trial confirmed the recorded eight rows, first-pair comparison, negative controls and exact PID/path receipt. It also identified limits: only two direct PPID workers are checked; there is no exhaustive descendant/group-absence check, full Termios comparison or parent-live restoration bracket. Path `exists()` checks can suppress query errors. The small assessment's `ps.output()` and finite-reference `output()` calls have no subprocess timeout; they completed in this run but are not a reusable bounded runner. These qualifications prevent treating this source as adoption-ready infrastructure.

CDC additionally observed directory iteration/allocation inside the library's Unix pre_exec implementation. This trial does not establish post-fork async-signal safety. No broader dependency audit was performed and no upstream defect report or fix is claimed.

## Provisional assessment

**Promising for a small set of ordinary screen/dialogue integration tests:** real screen parsing, key input and useful failure screens are supplied by an existing library rather than our own escape-stripping/support layer. The file-backed stdout adaptation worked in this single flow.

**Not a replacement for all current specialized verification:** deliberate unread output, pipe pressure, exact foreground-host topology, complete capture, full descendant cleanup, and Termios obligations remain separately owned. No new dependency, test-suite migration, repair plan or resumption is approved by this trial. The broader discussion remains open for Duncan's decision, and Scope/maintenance implementation stays paused.

Reproduce the narrow trial from this retained package with `OXURACK_ASSESS_SOURCE` set to the frozen product worktree and `cargo test --locked -- --nocapture`; the assessment expects the compiled app binary at `target/debug/oxurack`. It intentionally retains its per-case artifacts. A successful rerun may pause at a different sample; it must preserve the stated semantic checks.
