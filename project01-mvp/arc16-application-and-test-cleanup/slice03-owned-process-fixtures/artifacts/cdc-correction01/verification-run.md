# Independent8c450 validation

Source8c450806eba0b9864902334b69aa7f3aa4a5584e, branch codex/terminal-tech-debt-cleanup. Absolute workdir is the reused .worktrees/codex-arc15-interactive-runtime-foundations. Started2026-11-29 12:27:16UTC; exact toolchain outputs are retained beside this record.

- HOST: cargo test --locked -p oxurack --features app --test app_cli -- --show-output; exit0,58passed/0failed/1ignored,10.23s.
- HOST: same with --no-default-features --features app; exit0,58/0/1,9.52s.
- HOST: cargo test --locked -p oxurack --features app --bin oxurack; exit0,168/0/0,3.35s.
- HOST: cargo clippy --locked -p oxurack --all-features --all-targets -- -D warnings; exit101, only five assigned product source/rule pairs/six occurrences. No test/new-source warning.
- DEFAULT read-only: cargo fmt --all -- --check; exit0.
- HOST: exact source app/test executable-path pgrep inventory; exit1 and zero-byte combined output after all test processes finished. Current no-match only; no signal, global process claim or historical cleanup proof.
- Source/README SHA lists before and after compare identical (cmp exit0). No source write by CDC.

Default --show-output includes the actual unchanged slow-stderr8/8 outcome, held260.297708ms, samples25→337,2473 MIDI bytes/194 strict rows, natural rack/host0, parent-live cleanup and full Termios observations. Other complete family outcomes and retained evidence paths are in each raw log. The sole ignored test is the explicitly invoked owned host adapter.

One identity command incorrectly expected git rev-parse --abbrev-ref HEAD HEAD to print a hash; it printed the branch twice, and the guard stopped BEFORE launching Cargo. Separate symbolic-ref/rev-parse checks corrected it. This is not a failed/zero-test process attempt. No new native endpoint or product/runtime experiment occurred.

Despite green gates, source review finds the existing controlled failed-paint error/rescue/incomplete-EOF proof gap; correction02 is required. These runs are8c source-qualified, not final corrected acceptance.
