# PTY diagnostic checkpoint (CC, 2026-11-28)

Status: implementation remains proposed. This is a diagnostic checkpoint and explicit HOLD for CDC review, not completion or acceptance. No source changes or launches after the recorded failure; no native endpoint was used.

## Actual command and failure

Working tree X: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, branch `codex/terminal-tech-debt-cleanup`, HEAD `048b0550e66d1d7b4f9cb8d0782e1fd3e8527b47`.

Host-route command: `cargo test -p oxurack --features app --test app_cli -- --nocapture && cargo test -p oxurack --features app empty_session_keeps_scope_preferences_until_first_successful_load -- --nocapture`. The first command ran; it exited 101, so `&&` did not run the unit test. `tests/app_cli.rs` produced 5 passed, 1 failed in 10.40s. Passing cases were exact seeded MIDI stdout, exact 15-row Scope CSV plus same MIDI stdout, empty pipe/error semantics, inactive config and early selected-input rejection, and preload/empty-start load lifecycle.

The only failure was `empty_real_tty_session_restores_complete_termios_after_natural_exit`, on the real Unix PTY path, with an empty rack and no native endpoints. The child setup called `setsid`, `TIOCSCTTY`, and `tcsetpgrp`; the test checked child SID and PGID equal the child PID. It waited for the byte needle `b\"> \"`, wrote exactly `b\"status\\r\"`, then waited ten seconds for `b\"patch=<unloaded> sample=0 running=false\"`. The helper panicked at `crates/oxurack/tests/app_cli.rs:374` with `PTY deadline expired`.

## Raw failure receipt and limits

The complete Cargo/test stdout from the failing call is retained inline in the conversation tool output: `functions.exec` polling `write_stdin` session `62650`, final exit 101, 2026-11-28. Its panic contains the full decimal `captured=[...]` byte vector (ANSI prompt bytes, the typed `status`, startup diagnostics, and the later `[ready]> status` prompt). That raw output was not saved as a separate file or copied into this checkpoint; this checkpoint does not claim to be a byte-for-byte raw capture. The panic's displayed Rust test-thread identifier `134371683` is not the child PID. The child PID/process-group number was not recorded in the available failure receipt and is unknown; it is not reconstructed here.

The observed earlier parent-side `tcgetpgrp(slave_fd) == -1` probe was a distinct failed assertion and was removed. Its raw output was not separately saved. Parent-side `tcgetpgrp` therefore remains an observed failure, not a cause claim. The current source's `ChildGuard` is installed immediately after spawn, owns the child-created process group, and on unwind sends SIGKILL only to that group then waits for the child. This is prospective cleanup evidence; the old child PID is unavailable for retrospective attribution.

## Diagnosis supported by source and raw output

The wait needle `b\"> \"` also matches the actual BUSY prompt `[busy; edit retained]> `. The captured output shows that BUSY prompt, the retained typed line `status`, startup output, then `[ready]> status`. This supports the specific cause that the test submitted Enter before Reedline had a ready credit; `CreditAwareEmacs` retains the line and does not admit Enter while not ready. The saved bytes `status\\r` use CR, matching the frozen PTY harness's ordinary REPL Enter convention. Initial PTY rows/columns were not measured, so no terminal-size conclusion is claimed. Successful `tcsetpgrp` plus SID/PGID checks establish setup only, not resize delivery.

## Current hygiene check before this checkpoint

The exact Cargo binary path was `X/target/debug/oxurack`, SHA256 `b41f8a9e2373429fb26fde9b04736d615979a0286d28c10e16623c5517b4c0c3`; the test executable path was `X/target/debug/deps/app_cli-690c5d60bba67d68`, SHA256 `37cea1266c86453326883f3a8250dd9a2c86c75f2d6ca9967c5700964a26c6d7`. A bounded host process inventory against those literal executable paths found no matching app/test process. A path-scoped check of the test-owned temp prefix under `/private/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T` found no `oxurack-app-cli-*` directory. Those observations establish current absence only; they do not prove the identity or historical cleanup of the earlier unknown PID. No PID was signaled outside the test's owned-group guard.

## HOLD

CC pauses X source/test edits, builds, and launches here for CDC inspection of the Rust PTY path and this diagnostic. Resume only after CDC/root sends explicit release. README remains excluded from all source checkpoint commits; protected user whitespace is unchanged.
