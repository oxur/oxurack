# Rust Maintenance Self-Audit

Audit date: 2026.11.28

## Executive summary

The targeted MIDI and Scale repairs are small, explicit, and source-consistent: pitch-bend range validation precedes arithmetic, queued MIDI length validation precedes slicing in all three clock-mode command loops, and Scale clamps before matching. The application migration keeps its implementation private behind the optional `app` feature and moves most legacy app modules without behavioral edits. The principal audit concerns are in the newly consolidated process-test support: wait errors lose their cause, direct PTY construction has a cleanup-evidence gap before its owning session is returned, and one receipt decoder narrows a byte count unchecked. No product-path soundness defect was established in the reviewed delta. This was a bounded review of Rust changes at one frozen checkpoint, not a full workspace or end-to-end acceptance audit.

## Audit map and source identity

- Frozen source X: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, HEAD `fe5916157e582b4d22ef1063ffe78a8ba3c83608`.
- Baseline: `048b0550e66d1d7b4f9cb8d0782e1fd3e8527b47`.
- Reviewed changed production units: `crates/oxurack-core/src/{bridge,event,scale}.rs`, `crates/oxurack-midi/src/message.rs`, `crates/oxurack-rt/src/{messages,thread}.rs`, `crates/oxurack/Cargo.toml`, `crates/oxurack/src/{main.rs,app/**}`.
- The moved `resources/patches/*.ron`, `resources/rack-live-controller.ron`, and private editor/protocol/supervisor/trace/diagnostics modules reported as R100 by Git were classified as byte-identical path moves. R99/R98 modules were treated as migration diffs and checked for their changed paths/owners; `finite.rs`, `live/mod.rs`, `live/control.rs`, `live/config.rs`, `live/controller.rs`, `live/scope_plot.rs`, `playback.rs`, and `workbench.rs` were not assumed equivalent solely from their move status.
- `crates/oxurack/tests/app_cli.rs` is a new 12,916-line integration-test owner containing CLI tests, Unix process/PTY/IPC helpers, and self-hosted helper entrypoints. Its checkpoint SHA256 is `bfd0ede8a680830f22ff13c4ff51bff4077141b6d856530cbeb5c57cbfda7af6`. `crates/oxurack/src/app/mod.rs` SHA256 is `b7ff3d09b2f52eb0896016b92b5c18e4f1c14b5fab1c9238c1860ca63463362d`.
- Protected working README and untracked bytecode were not opened or included. The forbidden audit directory was not traversed. No Python was executed or read as part of this Rust audit.

## Guide basis and testing approach

Prospective audit-method reading: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/code-auditing/SKILL.md` (1.1.1), plus its `guides/01-audit-scope-and-map.md`, `02-findings-and-severity.md`, `03-scale-aware-auditing.md`, and `05-audit-to-hardening-handoff.md` (each read in full). This report is diagnosis only; it does not edit the audited source.

Rust guidance consulted by exact path and extent:

- `.../skills/rust-guidelines/guides/02-api-design.md`: API-19/20 lines 565–655; API-23/24 lines 710–809; API-36–39 lines 1127–1260.
- `.../skills/rust-guidelines/guides/04-ownership-borrowing.md`: OB-15–18 lines 525–686.
- `.../skills/rust-guidelines/guides/07-concurrency-async.md`: CA-01–03 lines 8–96; CA-04–06 lines 97–186; CA-07–10 lines 187–315; CA-32–33 lines 990–1058.
- `.../skills/rust-guidelines/guides/09-unsafe-ffi.md`: US-01–04 lines 1–194; US-12/13 lines 548–658; US-18 lines 851–908; US-27 lines 1395–1455.
- `.../skills/rust-guidelines/guides/11-anti-patterns.md`: AP-09/10 lines 247–307; AP-15–17 lines 458–567; AP-25/26 lines 782–845; AP-33/34 lines 1029–1103.
- `.../skills/rust-guidelines/guides/12-project-structure.md`: PS-02–05 lines 39–172; PS-14–17 lines 385–529; PS-21/23 lines 630–732; PS-27–29 lines 832–916.
- `.../skills/rust-guidelines/guides/14-cli-tools/06-testing.md`: full 1–564; `.../skills/testing/guides/01-testing-discipline.md`: full 1–91; `.../skills/testing/guides/03-validation-gates.md`: full 1–132.

The CLI-34 `assert_cmd` recommendation is SHOULD, not MUST. The custom test owner uses explicit child/session/group ownership, raw stream capture, and cleanup observations that a late second harness would duplicate; that is a scoped deviation, not a prohibition. No additional test or gate was run for this audit. Historical focused test receipts are not treated as proof of correctness or full-suite acceptance.

## Scale coverage and limits

- Function/line: inspected the MIDI encoder, RT queued-send helper/call sites, Scale quantizer, command parser, receipt decoder, child guard, direct PTY constructor/finalizer, Scope response parsers, and selected hosted process flow.
- Module: examined the changed app entry/wiring and representative private live/finite ownership boundaries; byte-identical moved modules are classified as moves.
- Logical unit: followed invalid MIDI bytes through event classification and bridge mapping; followed CLI feature gating and the test helper's child/capture lifecycle.
- Crate/target: reviewed the changed manifest, binary-required feature, and new `app_cli` integration target.
- Application: inspected empty/live/finite dispatch, Scope preparation/finalization, and output-selection boundary.
- Codebase/workspace: compared the changed-path inventory against the frozen baseline. Unchanged Rust packages and Python source parity were not re-audited. The full eight-harness parity map, final concurrent target gate, Make/docs completion, and independent acceptance remain outside this self-audit.

## Findings

### RUST-001 — Medium — wait errors become an apparent timeout

- **Location:** `crates/oxurack/tests/app_cli.rs:65-73`
- **Scale:** test-support function / integration-test target
- **What is wrong:** `ChildGuard::wait_until` only returns when `try_wait()` yields `Ok(Some(status))`; all `Err` results are silently retried until the deadline and then returned as `None`.
- **Why it is wrong:** A real OS wait error is indistinguishable from a child that remained live until timeout. Callers may then signal the owned group and report an unreaped/timeout outcome, losing the primary wait failure and weakening cleanup attribution.
- **Fix:** Return `io::Result<Option<ExitStatus>>` or retain the first wait error in a structured cleanup result; callers should record that error separately from timeout and still perform bounded owned-group cleanup.

### RUST-002 — Medium — direct PTY constructor lacks a panic cleanup receipt

- **Location:** `crates/oxurack/tests/app_cli.rs:3529-3559`
- **Scale:** test-support constructor / integration-test target
- **What is wrong:** The child is immediately placed in `ChildGuard`, but `failure_receipt` is `None`. Before `PtySession` is returned, two `process.txt` writes and thread creation can panic; during that interval only the minimal guard remains.
- **Why it is wrong:** The guard can kill/reap its owned process group, yet the constructor-unwind receipt path has no destination. A setup or artifact failure therefore may leave no durable before/final status or group-cleanup facts for an already spawned product child.
- **Fix:** Give this guard an exclusive receipt path before the first post-spawn fallible operation and retain its actual pre-cleanup status, bounded cleanup result, and group probe on unwind; keep the richer `PtySession` receipt after successful construction.

### RUST-003 — Low — JSON stdout byte count is narrowed with `as`

- **Location:** `crates/oxurack/tests/app_cli.rs:191-194`
- **Scale:** receipt parser / integration-test target
- **What is wrong:** A JSON `u64` stdout count is converted to `usize` using `as`, unlike the checked conversions used immediately above for the `i32` exit code and signal.
- **Why it is wrong:** On a 32-bit target, an out-of-range receipt value truncates and can be mistaken for a small byte count. This undermines the malformed-receipt control on supported Unix targets.
- **Fix:** Use `usize::try_from(bytes)` and reject out-of-range values; add a literal overflow case to the portable decoder control.

### RUST-004 — Low — three libc metadata calls lack safety rationales

- **Location:** `crates/oxurack/tests/app_cli.rs:11829-11831`
- **Scale:** hosted test helper / Unix integration-test target
- **What is wrong:** The `getsid(0)`, `getpgrp()`, and `tcgetpgrp(0)` calls are each enclosed in an `unsafe` block without a `SAFETY` comment, unlike adjacent raw-descriptor calls.
- **Why it is wrong:** These calls are FFI boundaries and the required local invariants are not reviewable at the call site. This violates the Rust guide's MUST rule for documenting every unsafe block. `tcgetpgrp` can also return `-1`; the helper records it as topology metadata without checking whether the query succeeded.
- **Fix:** Add concise safety comments for the valid process/descriptor arguments and explicitly preserve or reject each failed query according to whether the topology oracle requires it.

### RUST-005 — Low — parser unit negative omits the run command's required patch

- **Location:** `crates/oxurack/src/app/mod.rs:107-109`
- **Scale:** CLI grammar unit control
- **What is wrong:** The mixed-argument assertion supplies the root `--patch` before `run`, but does not supply `run`'s own `--patch` after the subcommand.
- **Why it is wrong:** The test is less discriminating than the actual process-level mixed-argument case in `tests/app_cli.rs:2458-2475`: parser behavior for a separately valid `run` invocation is not exercised by this unit assertion, so a required-argument failure can complicate interpretation of the expected conflict.
- **Fix:** Add a valid run-side patch and sample count to the unit vector, then continue requiring `ErrorKind::ArgumentConflict`. The existing subprocess control already supplies the run patch and is the stronger public-boundary oracle.

## Coherence observations

The move makes the application an explicit private binary boundary while preserving the umbrella library; the optional `app` dependencies are paired with a binary `required-features` gate, and dev dependencies remain available for legitimate package tests. The new integration target concentrates many historical families and all shared process support into one very large source file. That gives the migrated cases one owner and common capture helpers, but the file now mixes parsers, ordinary subprocess helpers, PTY variants, foreground host orchestration, and self-hosted helper entrypoints. The families are still identifiable by named test functions; splitting into a small number of cohesive Rust test owners is a maintainability follow-up, not a recommendation to add another harness during this paused audit.

## Checks that came back clean

1. The pitch-bend path rejects values outside `-8192..=8191` before adding the bias, so the arithmetic is widened to `i32` and cannot overflow `i16`.
2. The queued MIDI helper validates `length` in `1..=3` before slicing `to_bytes()` and is used by each Master, Passthrough, and Slave command branch.
3. `Scale::quantize` clamps to 127 before scale membership and nearest-note search; the added public rustdoc describes the behavior.
4. The new `InvalidMidiMessage` warning is mapped through `bridge.rs`, documented on both public enums, and explicitly described as an additive exhaustive-match compatibility change.
5. App modules and test-only oracle wiring stay private; the CLI parser adapters are `cfg(test)` and the oracle inclusion is test-only.
6. The package gates the binary and app CLI integration test with `required-features = ["app"]`; added application dependencies are optional under that feature.
7. The ordinary pipe capture helper records a status, timeout, write/read errors, overflow, and thread join outcomes; `Output::succeeded`/`failed_normally` reject timeout or capture errors.
8. Raw owned file descriptors in the reviewed prefill/PTY/pipe sites use `OwnedFd` or `BorrowedFd`, and most unsafe blocks have local safety comments; the three process metadata FFI calls above are the exception.

## Handoff

This is a self-review only. Findings are proposals for the independent audit/Operator decision, not acceptance or authorization to resume implementation. No source was changed and no test/build/gate was run during this audit.
