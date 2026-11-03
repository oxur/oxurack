# Correction01 bounded intake — 2026-11-03

Verified `cc-prompt-iteration02.md` SHA256 `f8a489caf05c1d34ea7fa4cdbc60fedef052e53611c6c6b874d6d1fe248ff21c`; read it in full, together with current `ledger.md` and `closing-report.md`. Source I begins at `276492e36b83e0c093ae4bf50586b2d0c9c966f6`, branch `codex/reedline-integration-poc`; W remains the planning worktree. Timer is unchanged: monotonic deadline `4883608.7603835` / UTC `2026-11-03T03:30:48.084733Z`.

Affected source readback before edits:

- `tools/reedline-poc/src/main.rs:837-880`: owner failure is currently printed with `eprintln!` before cancellation (prototype-side risk only; do not infer closed-stderr cause); persistent owner cancellation and Reedline break flag are then set, command receiver dropped, and editor handle polled for up to3s. `join_started.elapsed()` is emitted later, so it measures from before polling and includes wait latency; `post_editor_join` is emitted regardless of actual joined status and before optional linger.
- `src/main.rs:882-935`: final `format!` inserts Rust Debug forms for `editor_worker_result`, `editor_exit`, and flood reply `Vec<String>` into purported JSONL. Progress/other metrics are separate records. Emit valid serde_json for all new metrics records, retaining actual outcome fields and optional values.
- `src/main.rs:468-482`: UI gap notice's "transient" label is not supported; the next attempt to enqueue a gap notice can itself be full and increments the same dropped-line counters. Remove the unjustified line-class label.
- `src/main.rs:653-664`: Reedline Ctrl-C currently returns to the editor loop. This correction observes it without changing semantics. `src/main.rs:675-694`: DelayedWriter sleeps on every `write` and every `flush`, including an empty flush.
- `pty_probe.py` stderr branch lines~145-225 and normal branch lines~475-602: both calculate `timed_out_killed` after `wait`, when `returncode` is already populated; both branches need explicit kill-before-wait capture. The normal Ctrl-C case currently writes Ctrl-C then a `quit` fallback; correction will remove that fallback and bound all shutdown observation to <=4s total.
- README lines5,37 currently call UI loss “transient” and describe delayed output imprecisely; correct labels and explicitly identify owner-to-editor channel direction, owner-turn-start gap metric, `eprintln!` risk, and separate capture vs capability verdict.

Package lock already contains serde_json `1.0.149`; add it as an isolated direct dependency without root edits or lock version change. Keep original negative closed-stderr and Ctrl-C behavior, old receipts and their revisions. No production source, broad matrix reruns, or additional scenarios.
