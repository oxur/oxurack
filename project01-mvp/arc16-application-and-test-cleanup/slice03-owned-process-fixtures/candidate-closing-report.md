# Slice03 CC candidate — CDC review pending

This is a proposed candidate only. All Slice03/Arc16 ledger rows remain open. CC does not accept the work or begin Slice04.

## Immutable source

- X branch `codex/terminal-tech-debt-cleanup`; final source commit `1a0a568d7fcfbefa69963363d08cc8121e90a3f1` (parent `a98fc01`). Source sequence: `e3391a9` removal, `d6e7b85` status/Ready fences, `a98fc01` completion/evidence corrections, `1a0a568` atomic hosted metadata and remaining child receipts.
- The four authorized source files only. SHA-256: `src/app/mod.rs` `2932ae8a78b28752cbbdce810ad714c6d68ae8f002d62e4add407b3fc5529eb9`; `tests/app_cli.rs` `80f32c502ce2dcd402f6a5eab0331d60a5f13df54bd7a6a75615dd803325f26f`; `tests/app_cli/cli.rs` `3bada7671b258a50163771aa6b7f9e06fe681e5efeab011c5d80ba2f5af6ba84`; `tests/app_cli/ui.rs` `b4fa3a3bae57a0e820e0db3f2d960c505c1d244728b95b2e41cd5ee9fdc9fe6e`.
- Baseline `cargo test --list`: 57 names; final actual list: 59. Every baseline name remains. The two added controls are `pty_completion_policy_rejects_primary_errors_incomplete_capture_and_rescue` and `stdout_snapshot_fails_closed_when_capture_lock_is_held`. The sole ignored test remains the invoked helper `owned_pty_host_adapter`.

## Nine finding dispositions

| Ledger | CC disposition |
| --- | --- |
| OP01 / RTA-04 | Removed generic runner/output/temp/query machinery after moving finite ordinary callers to assert_cmd/assert_fs. Kept specialized PTY, PIPE, protocol, process-pressure and cleanup owners where their contracts require bounded capture or control. |
| OP02 / RTA-01 | Centralized strict completion facts; primary errors, wrong exit, unavailable/error/overflow capture, unjoined reader and forced rescue reject success. Added pure policy cases and preserved explicit negative outcomes. |
| OP03 / RTA-02 | Replaced the broad query runner with bounded pgrep/ps leaves and a shared strict process-row decoder. No-match, malformed output and query failures remain distinct and diagnostic. |
| OP04 / RTA-03 | Staged capture metadata under short locks, writes raw bytes outside the mutex, and made unavailable snapshots fail closed without blocking. |
| OP05 / RUST-001 | Typed `wait_until` results are propagated through callers; Drop records best-effort errors without panicking or claiming natural completion. |
| OP06 / RUST-002 | All `ChildGuard` constructors now attach an owned panic receipt before fallible post-spawn work. Hosted metadata uses atomic replacement; exact bytes read are recorded before parsing. Hosted panic cleanup uses its existing persistent owner and best-effort stderr reporting. |
| OP07 / RUST-003 | Checked JSON count conversion with target-qualified range evidence; no fabricated 32-bit run. |
| OP08 / RUST-004 | Replaced raw host topology queries with safe nix APIs and explicit outcomes; retained the documented syscall-only `pre_exec` setup. |
| OP09 / RUST-005 | The existing root/run conflict control supplies otherwise-valid required arguments. No product behavior changed. |

## Final frozen gates

- `cargo fmt --all -- --check`: passed.
- Final features app-cli family, normal parallel mode: **57 passed, 1 failed, 1 ignored**. `foreground_host_slow_stderr_consumer_keeps_stdout_and_commands_live` observed seven queued status replies where eight are required. Raw: `artifacts/cc-initial/app-cli-features-final-1a0.log`.
- Final no-default app-cli family, normal parallel mode: **57 passed, 1 failed, 1 ignored**, same 7/8 failure. Raw: `artifacts/cc-initial/app-cli-no-default-final-1a0.log`.
- Root/run grammar control: 1/1 passed, raw `artifacts/cc-initial/root-cli-grammar-final-1a0.log`.
- Strict Clippy exited 101 only on the assigned five existing product warning pairs/six occurrences in control/completion/input; no test or new-source warning. Raw: `artifacts/cc-initial/clippy-final-1a0.log`.
- Do not report the app families as green. Earlier failures and retries remain unmodified in the same artifact directory; see `execution-notes.md` for the complete chronology and raw names.

## Preserved 7/8 evidence and open review points

- Final features capture: `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/.tmpDs0vAe`; final no-default capture: `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/.tmpAcWwCG`. Both retain `host.process.txt`, `pty.raw`, `pty-input.raw`, product metadata/exit/rack-status/cleanup receipts, MIDI output, process inventory, observer attempts, cleanup receipt, captured terminal/input snapshots and `panic-cleanup.txt`.
- Both input receipts show ten total status writes: initial sample, eight queued writes, then the separate later sample probe. Both PTY raws contain nine complete status footer markers: one initial, seven queued, and the later probe. Sample sequences: features `26,60,69,79,88,95,103,111,1572`; no-default `23,58,65,74,83,91,98,105,1555`. Earlier same-shape capture: `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/.tmpPrG0HE`, samples `24,57,63,71,80,89,98,106,1557`.
- No cause or disposition is inferred for the eighth queued request. CDC reports Reedline stops event collection at the first Enter and leaves later buffered keys; that is review context only. No stimulus/count/deadline or product change was made. This test passed once on a98 and failed in d6 and both final 1a0 graphs; retain all outcomes.
- The a98 metadata publication failure is preserved in `app-cli-features-final-a98.log` and `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/.tmpSIFPYz` (empty `product.meta.raw`, PTY and input captures at the prepublication window). Final 1a0 cleanup receipts report each failed slow-stderr host exited 0, its rack PID was absent, and its owned group was empty; no independent post-run process query was made.
- Other review questions retained: the latest `HostedPtySession::wait_prompt` fresh-start marker might miss a Ready already captured during metadata wait; status parsing itself already requires its complete visible footer, so the separate contiguous raw footer marker is not proof that truncation caused the earlier status failure. The source-backed status predicate correction passed focused validation. Do not broaden these observations into unverified claims.

Protected state remains: README SHA-256 `fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79`; unknown `examples/rack_live/__pycache__/` remains untracked and untouched; the forbidden original audit was not read. Shared correction count remains 2/5. Source and W ledgers await independent CDC disposition.

## Correction01 bounded diagnostic candidate

This checkpoint is not acceptance. All rows remain open and the rest of the required gates are held for independent source/raw inspection.

- Source X branch `codex/terminal-tech-debt-cleanup`, commit `c19cebb` (`fix hosted PTY startup after Reedline update`), parent `1a0a568d7fcfbefa69963363d08cc8121e90a3f1`. Only the four assigned files changed. The candidate pins the existing optional Reedline dependency to released `=0.53.0`, adapts the two private `Signal::CtrlC(_)` matches, and permits an already-current empty startup Ready in `HostedPtySession::wait_prompt` while keeping fresh Predicate-only waits and existing command/status fences.
- `cargo check --locked -p oxurack --features app --all-targets` passed. The first prescribed default-feature app_cli family completed **52 passed, 6 failed, 1 ignored / 59 total**. Raw `artifacts/cc-iteration01/app-cli-default.log`. No no-default, binary-unit, Clippy, fmt-check, or retry ran after this new failure.
- Failures are the three Hosted cases `foreground_host_held_stdout_fails_without_early_drain`, `foreground_host_slow_stderr_consumer_keeps_stdout_and_commands_live`, and `foreground_host_trace_stdout_release_before_deadline_preserves_midi`, all timing out at their first fresh status sample before their intended test stimulus; plus `hook_free_public_scope_csv_and_context_boundaries`, `public_controller_mapping_watch_and_partial_line_are_correlated`, and `ui_diagnostics_correlate_hooked_live_scope_and_natural_shutdown`. The slow-stderr run therefore neither passes nor retries the eight-write oracle.
- The retained slow-stderr PTY input/raw are `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/.tmpNECLSZ/{pty-input.raw,pty.raw}` and copied under `artifacts/cc-iteration01/hosted-slow-stderr-failure/`. The raw contains the first status command, a complete patch/sample record, the `global BPM is patch metadata...` footer, then a Ready repaint. No CSI6n cursor-position query occurs in this or the held-stdout/trace-release raws. The shared parser cause is localized: cursor-overwrite CSI clears a current prompt and writes the fresh `patch=` or `scope mode=... running=...` status header without CR/LF; `visible_terminal` removes the CSI controls but retains the prompt text, causing each parser's line-start calculation to begin before `[ready]> ` and reject the header at `starts_with`. Hook-free scope `.tmpUbft4b`, controller `.tmpiR3ViP`, and UI diagnostics `.tmpllyGQ7` raws show the same framing. A narrow header-anchored parser adaptation is pending the durable correction amendment; none was made in this checkpoint. Keep fresh capture boundaries, required footer/fields and Ready fences.
- Other preserved failure directories: held stdout `.tmpkHU42d`, trace release `.tmpAElFNX`, hook-free scope `.tmpUbft4b`, controller partial line `.tmpiR3ViP`, and UI diagnostics `.tmpIz1Jch` / `.tmpllyGQ7`, under the same `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T` root; available files are copied into matching `artifacts/cc-iteration01/` subdirectories. The hook-free scope temp `.tmpl4BrGo` was empty. Exact persistent evidence and all command raws are now in the named W artifact directory.
- Lock-update first attempt was the expected `--locked` refusal, then offline precise Reedline update succeeded; incidental `lazy_static` downgrade was restored. No input timing, count, deadline, parser, product behavior, framework, or terminal-reply workaround changed. README SHA remains `fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79`; unknown pycache and forbidden audit remain untouched.

### Amendment01 final candidate

Source X commit `8c450806eba0b9864902334b69aa7f3aa4a5584e` (parent c19) changes only `tests/app_cli.rs` further; SHA-256 `ff4cf2b1efa0a57fd44463a3eef52e125a5b79a597b654836056a5ad0860aa24`. The two existing status parsers now anchor at their actual fresh `patch=`/`scope mode=` records after cursor-overwrite CSI; two existing literal controls prove the exact prefix fails before and passes after. Scope pane-header exclusion, required fields, zero/none and incomplete-newer failure remain tested. No test names were added; actual total remains59.

- Default full app family: **58 passed, 0 failed, 1 ignored**; raw `artifacts/cc-iteration01-amendment01/app-cli-default.log`.
- No-default full app family: **58 passed, 0 failed, 1 ignored**; raw `app-cli-no-default.log`.
- Full app binary tests: **168 passed, 0 failed, 0 ignored**; raw `app-bin.log`.
- `cargo fmt --all -- --check`: passed; raw `fmt-check.log`.
- Strict Clippy exits101 on only the five previously assigned product lint pairs/six occurrences; no test/new parser lint. Raw `clippy.log`; these remain04's scope.

Both graph-mode app families include a passing unchanged eight-write slow-stderr case. This does not retroactively erase c19's six failures or the earlier 7/8 witnesses, all of which remain retained under `artifacts/cc-iteration01/`. Shared allowance is3/5; all Slice03/Arc16 rows stay open for independent CDC disposition. README SHA remains `fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79`; unknown pycache and forbidden audit remain protected. This is a proposed correction01 candidate, not acceptance.

## Correction02 proposed candidate — CDC review pending

Source X commit `3bae6e4f689216d41cf7d1d96525067bcafaeb3e` (parent `8c450806eba0b9864902334b69aa7f3aa4a5584e`) changes only the existing closed-stderr app_cli test. It retains the original three-second deadline, observes child exit without skipping buffered control frames, requires actual EOF and zero residual bytes, retains query/decode/read failures, and routes status/rescue outcomes through the existing completion policy. Existing Request1, Protected, no-ACK, physical stderr close, empty stdout and full Termios checks remain.

- Default and no-default full app families each ran all 59 names: **58 passed, 0 failed, 1 ignored**. Both raw logs are under `artifacts/cc-iteration02/` and include the same-run visible receipt: request/protected observed, exact exit1, two control frames, EOF within3s, zero residual bytes, no control/primary error, no main or reader rescue, zero PaintAck1, empty stdout, Termios restored, and no completion-policy error.
- Existing focused closed-stderr and completion-policy tests each passed1/1; these preceded only the diagnostic print and were not repeated for logging. `cargo fmt --all -- --check` passed. Strict Clippy exits101 on the assigned existing five product lint pairs/six occurrences, with no new test lint. The app-bin168/0/0 result is retained from source-identical8c450 and was not rerun.
- All earlier failures and retries remain in their original artifacts; this correction does not erase the preserved seven-of-eight witness. Shared correction allowance advances to4/5. Protected README SHA remains `fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79`; unknown bytecode and forbidden original audit remain untouched. All acceptance rows remain OPEN pending independent CDC review. This proposed candidate is not acceptance.
