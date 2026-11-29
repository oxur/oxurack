# CC Slice04 iteration04 inquiry record

## Prospective readback

Verified the immutable inquiry authority and read-only source identity: X=`dd2c690a6c5d11f24c148f112004d1cc9e4b3c99`, branch `codex/terminal-tech-debt-cleanup`; README SHA256 remains `ecca19bd32760b79d208236e7738fe4a2b9c1fe49056ae5b6e0dbaa967b4291f`. Read current W authority/Arc16 plan and the bounded cli, editor handshake/frontend EOF, supervisor startup/post-start handshake, and live failure-wrapping source extents. Both existing EOF arms share one test. Ready and Hello are sent before frontend work; `frontend_eof` cancellation can be queued before InitialCredits, while RenderProgress is credits-gated. Startup drains queued handshake frames and expects valid Ready/Hello; established `receive_turn` rejects later Hello/InitialCredits. An AfterChild startup failure is wrapped as `SupervisedRunFailure`, which the parent CLI suppresses. These source facts are not evidence of original hosted CI causality.

Collection is limited to one default app_cli `--show-output` HOST workload with `OXURACK_TEST_KEEP_FILES=1`, then up to eight fixed direct controls on the same binary: two true-Null and two empty closed-pipe without diagnostics, followed by two each with diagnostics in fresh directories. Each case gets fresh HOME/XDG leaves, unset test hooks, exact argv/env, a 20-second bound, raw streams/status, and owned cleanup. Collection must stop by 23:12:07 UTC. No source changes, retries, CI runs, or cause claims.

Root's prospective fix boundary is proposal-only: preserve a validated post-Hello Cancel for the established receive loop while maintaining identity/duplicate-handshake rejection; consider returning existing `TraceStartupFailure` directly for AfterChild startup to restore the parent's stderr visibility. The existing test_with_peer seam is adequate for a later regression; no implementation occurs here.

## Collected results and interpretation

The one authorized default workload returned status0: 58 passed, 0 failed, 1 ignored, in 9.63s. It retained 17 fixture directories; their exact paths remain in the full 45,674-byte stdout receipt. No unrelated fixture trees were copied into Git.

The same post-workload `target/debug/oxurack` was used for all eight direct cases. Its SHA256 was `e489071bf7a246285d2dadeb3417051ac6667ae525604d5620780045304eac0a` (30,828,088 bytes, executable); rustc/cargo were 1.99.1. All controls completed inline inside the 20-second tool bound, with status0, empty stdout, and 194-byte stderr containing the same two startup lines:

- True `/dev/null`, diagnostics off: 2/2 passed.
- Empty closed producer pipe, diagnostics off: 2/2 passed.
- True `/dev/null`, diagnostics on in fresh directories: 2/2 passed.
- Empty closed producer pipe, diagnostics on in fresh directories: 2/2 passed.

Each diagnostics-on run produced the existing three files (`editor-ipc.jsonl`, `editor-main.jsonl`, `parent.jsonl`). All four editor-main files contain `renderer_progress_published`; all four parent files record `editor_child_exit_observed` with success=true, code0 and forced_kill=false. The schema does not record handshake rejection or frontend EOF as explicit events. `elapsed_ns` is role-local and is not used for cross-process ordering. These actual controls reached observable progress/reap behavior; they did not reproduce the hosted failure or show the proposed early rejection branch.

The source-supported risk remains: the frontend can queue `Cancel(frontend_eof)` before `InitialCredits`, and the startup drain accepts only the validated Hello there; a queued Cancel would hit its strict handshake rejection. RenderProgress cannot be sent before credits. The present records cannot show whether a Cancel was coalesced with Hello in the original hosted failure, so CI46291125997 code1 remains unexplained. Minimal FIX PROPOSAL only: preserve exactly one validated Ready/Hello per socket while carrying subsequent frames to the established receive loop, retaining duplicate/identity rejection; return the existing `TraceStartupFailure` directly for AfterChild startup failure so parent stderr is visible while established-session suppression remains. The existing `test_with_peer` seam is sufficient for a later regression. No implementation or retry was performed.

All collection stopped after the eight controls, before the 23:12:07 UTC hard stop. All commands returned naturally with status0; there is no active collection session. X remains at `dd2c690a6c5d11f24c148f112004d1cc9e4b3c99`, index clean, with only the protected README residual and `rack_live` cache outstanding. W remains at the issue commit before this report commit, index clean; the pre-existing protected audit directory remains untracked. The `argv` files are launch-recipe metadata; `app-argv.txt` and `environment.txt` give actual product argv and per-case environment values, with raw stdout/stderr/status retained alongside them.
