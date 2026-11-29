# CDC Rust maintenance and testing audit

Date: 2026.11.28 CST. Diagnosis only. Implementation remains on Operator HOLD.

Source: `fe5916157e582b4d22ef1063ffe78a8ba3c83608`, compared with maintenance baseline `048b0550e66d1d7b4f9cb8d0782e1fd3e8527b47`. Planning intake: `9e23c8bbb72014a0d3406766d2cf1714943beae3`. Frozen `app_cli.rs` SHA-256: `bfd0ede8a680830f22ff13c4ff51bff4077141b6d856530cbeb5c57cbfda7af6`. The working README is separately preserved at `fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79`; it includes the protected user edit and unfinished authored documentation. No source, tests, dependencies or installed skills were changed for this audit. No test or build was run.

I designed the maintenance assignment and previously reviewed its checkpoints. I am independent of the implementation author, but not independent of the design choices that produced this harness. In particular, I share responsibility for prescribing the custom process machinery and for inadequately verifying the initial testing-guide intake. This report was written without reading the CC self-audit or the separate guide-gap report.

## Assessment

The library repairs are small, source-grounded changes; the application is now behind a thin binary entrypoint and an optional feature. The dominant problem is the verification implementation: a 12,916-line integration target combines ordinary CLI cases, several process owners, a protocol peer, parsers, artifact storage and a self-hosted foreground session. Some specialized machinery is necessary to observe the accepted PTY/ownership contracts, but its current error and artifact boundaries still permit misleading outcomes. I found one High and three Medium findings; none establishes a new product runtime failure or unsoundness.

The earlier 45-pass/0-failure/1-helper-ignored result and later focused passes are source-qualified intermediate evidence. They are not a final gate on this frozen source, and this audit is not acceptance.

## Scope and method

The scope is the maintenance delta, not the whole workspace or an exhaustive review of every function. The rename-aware diff has 42 paths: core/RT/MIDI repairs, the umbrella manifest and private application entry/routing/startup changes, migrated fixtures and oracle, mechanical integration-test resource references, and the new Rust integration target. The accepted editor, input, completion, protocol, supervisor, trace, diagnostics and Scope-controller bodies were byte-identical moves. I classified those moves and retained prior evidence rather than re-auditing unrelated history.

Named passes covered:

1. **Production contracts:** all three RT consuming branches and the warning bridge; pitch conversion; scale bounds; real Clap root/run routing; empty startup and remembered Scope preferences; feature/dependency/application versus library boundaries.
2. **Process and evidence helpers:** child guards, pipe runner, direct and hosted PTYs, read fences, nonblocking writes, bounded joins, receipt publication/decoding/deadlines, capture caps and artifact lifetimes. These received the deepest line/function review.
3. **Test composition:** original eight frozen scripts read as migration data, the consolidated finishing map, current Rust family owners, representative public and controlled-peer assertions, and retained attempts. This establishes coverage mapping and architectural review, not a claim that every assertion in the 12,916-line file was independently replayed or line-reviewed.
4. **Target/coherence:** the Cargo app feature and required-feature binary/test targets, the single private test oracle, the still-unfinished Make/docs/Python migration, and the proposed delivery gates.

The review climbed function, file, logical-unit, target, application and affected-workspace scales. Whole-workspace history, protected worktrees, generated/dependency trees and the forbidden original Turing audit were excluded. The current README, AGENTS, maintenance plan/assignment and recorded Operator decisions supplied architecture context; there is no missing-architecture-document allegation.

Guidance was read prospectively for this audit. Root: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.

| Guidance | Actual extent used |
| --- | --- |
| Rust guidelines 2.0.0, `guides/14-cli-tools/06-testing.md` | Full 1–564, CLI-34–38 |
| Testing 1.3.0 | `01-testing-discipline.md` full 1–91; `03-validation-gates.md` full 1–132 |
| Rust `11-anti-patterns.md` | Full heading map; 247–307, 782–813, 1005–1135, 1291–1341, 1621–1653, 1744–1802, 1933–2021: AP-09/10/25/32–35/42–43/54/59–60/66–68 |
| Rust `04-ownership-borrowing.md` | 525–685: OB-15–18 |
| Rust `07-concurrency-async.md` | 1–374: synchronous concurrency, CA-01–12 |
| Rust `09-unsafe-ffi.md` | 1–255, 548–599, 702–751, 1085–1164, 1267–1317, 1677–1725: US-01–05/12/15/22/25/31 |
| Rust `12-project-structure.md` | 1–171, 361–451, 630–674, 890–946: PS-01–05/13–15/21/29–30 |
| Code auditing 1.1.1 | Full scope/map, findings/severity and scale-aware guides |

These are exact selected extents, not a claim that all Rust chapters were freshly read. The earlier generic briefing does not substantiate an initial read of the exact CLI-testing guide. The separate process report addresses that failure; it does not excuse source findings here.

## Findings

### RTA-01 — High: final PTY errors can be converted into successful completion

**Locations:** `crates/oxurack/tests/app_cli.rs:3629`, `:3637`, `:3714`, `:12814`. **Scale:** helper/function and all direct/hosted PTY cases. **Rules:** CLI-34/37, AP-33/59; testing discipline's behavior/error requirements and validation gates' incomplete-attempt distinction.

`PtySession::finish_inner` treats an `Err` from its exit capture as another reason to poll for the child. If that child has exited naturally, it records `finished_kind=natural`; the common assertion rejects only forced reader cleanup. Thus a quit-write failure, capture I/O error, or terminal byte-cap error can remain only in metadata while the caller's natural-status/Termios/stdout assertions succeed. The hosted `release_after_observer` has the same `Err(_)` fallback and stores only status/restoration. The capture routines explicitly return errors on cap overflow, including during the final post-exit drain (`:3320`, `:3350`).

This is a source-proven false-pass path, not an observed failing product run. A final redraw that crosses the artifact cap, for example, must fail capture validation even if the product exits zero. Keeping the error in a receipt is not equivalent to enforcing it.

**Fix:** make finalization return or store one checked outcome that includes input-write and terminal-capture errors as well as leader status, reader completion and cleanup. After recording the receipt, reject unexpected errors through that common boundary. Preserve explicitly expected stream closure separately; do not globally turn closure or deadlines into success. Applicable callers must validate the complete outcome before cleanup.

### RTA-02 — Medium: successful I/O is mistaken for a successful process query, then its evidence is deleted

**Locations:** `crates/oxurack/tests/app_cli.rs:458`, `:605`, `:611`, `:3789`, `:3820`, `:928`. **Scale:** process inventory and evidence ownership. **Rules:** CLI-37/38, OB-15–18, AP-33/59; failure triage and supporting-evidence requirements.

`bounded_query_output` verifies waiting/reader completion, constructs an ordinary `std::process::Output`, and deletes its private artifact directory before returning. It never establishes that the query exit status is acceptable. `scoped_child_processes` then turns pgrep/ps stdout into an inventory without checking their status or preserving decoding errors. A command failure can therefore look like an empty inventory, and a later caller assertion has already lost the query PID/argv/status/stderr receipt. Some callers copy stdout, which does not restore the removed full receipt.

This does not prove that any historical query failed, nor that current owner-local cleanup observations are invalid. Those observations use separate known-PID/path predicates. It is a current observability and failure-classification defect in the shared query path.

**Fix:** keep query evidence owned by the calling case until its assertions finish, or write the query directly into that case's artifact directory. Return a checked query outcome. Distinguish an explicitly documented no-match status from query/decoding errors; do not infer absence from arbitrary nonzero status or malformed output.

### RTA-03 — Medium: disk I/O under the capture mutex defeats the bounded-finalization argument

**Locations:** `crates/oxurack/tests/app_cli.rs:391`, `:413`, `:422`, `:3691`. **Scale:** stdout reader/observer synchronization. **Rules:** CA-01/04, OB-17; validation gates' real execution/timeout distinctions.

`read_bounded_shared` holds the `Captured` mutex while appending to the artifact file. After bounded reader waits, `finish_inner` acquires that same mutex with a blocking lock even when the reader did not finish. If the reader is delayed in the artifact write while holding the guard, killing the product does not unblock that file I/O, and the final snapshot lock can outlive the advertised join deadlines. The same contention also delays live stdout-progress observations.

No such stall was executed during this diagnosis-only audit. The defect is the unbounded lock dependency after a supposedly bounded wait, not a claim of an observed deadlock.

**Fix:** stage the small captured-byte/state update under the mutex and release it before artifact I/O. Publish any write error in a separate short critical section. After a missed join, use an outcome that preserves unavailable capture state without blocking indefinitely on the writer's lock. Keep an incomplete reader a failure.

### RTA-04 — Medium: the integration target has become a second application with duplicated owners

**Locations:** `crates/oxurack/tests/app_cli.rs:621`, `:3434`, `:5125`, `:5492`, `:6354`, `:6632`, `:7093`, `:7452`, `:8495`, `:8967`, `:12083`; `crates/oxurack/Cargo.toml:31`. **Scale:** file, logical units and test target. **Rules:** CLI-34/38, PS-21/30, AP-10/54/67; proportionate-proof guidance.

One 12,916-line target owns ordinary subprocess execution, two PTY arrangements, several hand-written controlled-worker setups, protocol framing/health filtering, process querying, capture threads, parsers, artifacts and all feature scenarios. Both reusable session helpers and separate manual launch/finalization implementations coexist. Direct and hosted worker-death families also coexist; both run, so this is not a dead-code claim, but their distinct retained obligations need a clear map. The repeated receipt-phase, ownership and cleanup-order repairs in the retained evidence show an actual maintenance cost rather than merely an aesthetic objection to file length.

CLI-34 recommends assert_cmd; it is SHOULD, not an unconditional mandate. PTY/session leadership, nondraining pressure and owned process-tree cleanup justify specialized Unix support. They do not automatically justify copying those mechanisms into every ordinary help/config/argument case, nor the parallel manual implementations. Conversely, replacing every case with a stock CLI wrapper would lose real ownership/fencing coverage.

**Fix:** establish one private owner for each genuinely different topology and one completion/artifact contract, group scenario families in private test modules, and explicitly account for or remove redundant provisional cases. For ordinary CLI-only cases, evaluate established subprocess/fixture helpers against the concrete required properties rather than assuming std+nix everywhere. Preserve exact self-host selectors and pressure read fences. This is a bounded structural repair proposal, not a new crate, public API, terminal emulator or permission to start a rewrite during HOLD. The Operator may choose to carry mechanical splitting, but the carried debt must remain explicit.

## Checks that came back clean

- All three RT SendMidi consumers use the same length guard before slicing; malformed lengths have a distinct nonfatal warning and an explicit core bridge mapping. I found no remaining unchecked slice in those changed branches.
- Pitch-bend conversion checks the signed range before widened addition; the new test sweeps all 16,384 supported values and checks invalid boundaries. Valid-input behavior is preserved by inspection.
- Scale quantization clamps before its early return/lookup. The new u8-wide range property exercises the former out-of-range return without changing valid-input lookup policy.
- The real application has one typed Clap root/subcommand grammar, a pure command debug assertion and actual-binary help/conflict cases. It no longer selects run mode by ad hoc argv inspection.
- Application modules are private to the binary; the app feature is additive and gates UI dependencies and the bin/integration target. The migration does not export a new application API through the library.
- The fixture/oracle moves are byte-identical. The accepted actor/Scope/diagnostics bodies listed above are unchanged apart from their new module location; no renderer or paused viewport implementation was incorporated.
- The inspected raw-pipe ownership sites wrap each newly created descriptor once and use owned standard handles; I found no transmute or new unsafe Send/Sync implementation. This is a limited FFI ownership check, not an exhaustive soundness proof. Native process/TTY FFI is not proven by ordinary green tests or by an unrun Miri claim; US-31 explicitly recognizes unsupported-FFI limits.
- The repaired status/exit receipt helpers retain the bytes they actually read, check deadlines before and after validation, and use checked status-number conversion. The earlier missing failed-read bytes remain missing historical evidence.

## Unfinished work, not newly discovered defects

Maintenance is not proposed complete. The final complete Scope/frame-versus-CSV composition and same-fixture LFO10000 comparison remain unfinished; the controller pair has a focused pass, but no final frozen full-target gate. Make build/copy, current identity/docs/AGENTS/API inventory, tracked-Python removal, final feature/library/doctest/lint/docs/copy-smoke matrix and independent acceptance remain open. The reviewed CI draft is not installed, and main merge/push/hosted CI are pending Operator disposition.

The known viewport/painter problem and TD08 remain deferred; original Slice03's human witness row remains open. Existing ignored self-host support is auxiliary execution machinery, not an unrun feature test. No prior result was relabeled as a current global, hardware or visual-screen acceptance.

## Disposition

Do not resume implementation merely because the audit is written. Present this report, the separate CC self-audit and the briefing/design-gap report to the Operator. RTA-01 must be resolved before relying on the final gate's capture-success claims; the remaining items need an explicit repair/carry decision within a bounded finishing plan. No source fix, new validation platform or follow-up work was performed as part of this report.
