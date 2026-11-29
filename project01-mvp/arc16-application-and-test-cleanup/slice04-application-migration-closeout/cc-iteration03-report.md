# CC Slice04 iteration03 report

## Prospective intake and scope

At source `ebc0f3f44807e426934430eceaa2e30b28d703b8`, verified the absolute X checkout, branch `codex/terminal-tech-debt-cleanup`, existing README SHA256 `ecca19bd32760b79d208236e7738fe4a2b9c1fe49056ae5b6e0dbaa967b4291f`, and retained 873-byte whitespace residual SHA256 `90c574f581f4eb688820499c815eee7e3f070f8ce085a5f54bebabc8dd66d9bb`. The existing `crates/oxurack/examples/rack_live/` cache is left uninspected and untouched.

Read the complete immutable iteration03 prompt and current W authority, ledger, signed CDC verification, and the Arc16 trace-policy section. Retained prior completed collaboration, Rust, and testing intake. Read Makefile lines 1–23, 40–47, 129–150; the complete 101-line CI workflow; trace.rs lines 85–130, 145–205, 205–310, 548–610, 605–669, 751, 894–916, 991–1080, 1210–1267; the exact eight existing pressure-test declarations; and the complete existing CLI EOF case at cli.rs lines 97–150.

Authorized source changes are limited to Makefile, `.github/workflows/ci.yml`, and the existing `cfg(test)` module in `crates/oxurack/src/app/live/trace.rs`. Makefile will own the exact eight-name graph-off skip profile; CI will invoke `make test-app`; default pressure cases and both EOF arms remain active. The two new supplied-time tests will prove oldest-row expiry at just-before, exact, and just-after boundaries, plus ready ACK processing before expiry. Runtime constants and production behavior are unchanged.

Prospective fixture-lifetime clarification from root: bind the peer returned by `process_trace_pair` as `_peer` through each test's end; do not discard it, because that would close the IPC peer and turn `service()` into an unrelated EOF failure. Fail-stop applies to actual runtime/EOF/pressure behavior failures; routine compile/style fixes caused by these authorized cfg(test), Make, or workflow edits remain ordinary implementation in these exact files. No source edits or Cargo gates have occurred at this readback point.

Capture setup attempt: the first focused shell bundle had a mistyped stderr evidence path, so Bash did not launch Cargo (empty stdout, shell/status1, exact diagnostic retained as `focused.capture-setup.stderr`). This was a capture-setup failure, not a test result; corrected the path before launching the focused test.
The next corrected attempt also initially used a mistyped stdout/status evidence destination and likewise did not launch Cargo; that complete shell diagnostic is in `focused.capture-setup-2.stderr`. The subsequent verified-directory invocation above is the only focused test execution.

## Candidate results

All commands below ran on HOST with raw stdout, stderr, argv, and status retained under `artifacts/cc-iteration03/` unless a listing comparison is explicitly named.

- Focused supplied-time filter: 2 passed, 0 failed, 168 filtered. The oldest-row test covered empty, 499,999,999 ns, exact 500 ms, and 1 ns past; both exact and past failures retained both rows and zero ACKs. The ready-ACK test succeeded at the same 500 ms timestamp with one ACK, empty queue, and no stored failure.
- Default-feature app bin units: 170 passed, 0 failed, 0 ignored.
- Default-feature `app_cli`: 58 passed, 0 failed, 1 ignored. The active `cli::empty_pipe_session_and_failed_load_remain_unloaded` case passed, including its two existing sequential EOF arms.
- Single graph-off `make test-app`: status0; app bin 170 passed, 0 failed, 0 ignored; app_cli 50 passed, 0 failed, 1 ignored, exactly8 filtered; all other reported all-target test binaries passed. The same existing two-arm EOF case passed. Compiler emitted the pre-existing `unused_mut` warning at unchanged `crates/oxurack/src/cables.rs:414`; this path has no candidate diff.
- Actual app_cli name inventories: default59 and unfiltered graph-off59 are equal; selected graph-off51; set difference is exactly the eight authorized full names; no unexpected names were added or removed. The EOF case remains in all three inventories and was executed in both runtime family gates. Captured name files and set-comparison receipt are in the artifact directory. `make -n test-app` showed one authoritative eight-name profile.
- Strict package all-feature/all-target Clippy, final workspace format check, three-source-file whitespace check, and `actionlint .github/workflows/ci.yml` each returned status0. Earlier formatting check also returned0.
- The two failed focused capture-setup attempts are retained and distinguished from test execution; neither launched Cargo. The corrected focused execution is the only execution under that filter.

No README, production Rust, test harness, dependency, endpoint, timeout, or other source path was changed. The initial README hash still matches; the README residual and `examples/rack_live/` cache remain untouched. This is CC's proposed candidate and evidence only; CDC acceptance remains pending.

Source-only commit: `dd2c690a6c5d11f24c148f112004d1cc9e4b3c99` (`test: bound graph-off pressure and trace policy`), containing only the three authorized source paths. The source worktree now retains only the pre-existing README modification and untracked rack_live cache.
