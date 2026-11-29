# CC implementation — Arc16/Slice01 CLI test libraries

Implement this initial assignment, then return a committed candidate to CDC. Duncan approved the entire Arc16 refactor/removal in Autonomous Mode on 2026-11-29. You are the ONE CC, selected **gpt-6-luna/high**; CDC `/root/cdc_controller_config` is selected gpt-6.1-sol/high and independently verifies. Root coordinates only. Original shared maintenance correction allowance is **0/5**, not reset by Arc16/slices. Do not implement later slices or ask again for settled settings.

## Baseline, ownership and limits

X=`/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, branch `codex/terminal-tech-debt-cleanup`, HEAD `fe5916157e582b4d22ef1063ffe78a8ba3c83608`. W=`/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning`; P=W/project01-mvp; S=P/arc16-application-and-test-cleanup/slice01-cli-test-libraries. K=`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.

At opening X has only protected README dirt (SHA256 `fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79`) and unknown legacy `examples/rack_live/__pycache__`. Do not edit/stage/restore/read bytecode or README here. The original forbidden P/artifacts/turing-machine-deep-dive-2026-10-28 must not be read/traversed/staged/cleaned. No root-main checkout writes, other worktree/ref changes, endpoints, push/merge/release, Python execution, dependency research, new example/app API/crate, Scope/renderer/transport work.

You solely own X/index and these W records while executing: S/execution-notes.md, proposed evidence in S/ledger.md (no independent DONE), candidate S/closing-report.md and S/artifacts/cc-initial/. CDC/root HOLD until your exact committed release. Use absolute X paths for edits and explicit X cwd/branch guards. New source file absence is checked before creation. Git writes and ALL Cargo commands that may launch app/PIPE/PTY tests use exec_command `sandbox_permissions=require_escalated`, with the existing authorized-host justification. Pure fmt/check can use default. Do not repeat a known restricted IPC failure. Serialize builds/process tests; no binary changes under a running test.

## Prospective required reading and intake

Read bounded complete output; recover every clip. Record actual text extents and query results separately in execution-notes.md, then a concise source-cited contract readback **before dependent edits**. A summary/hash/grep is not a full read. If intake is coherent, proceed without an extra approval stop. Preserve failed attempts/raw bytes; no whitespace checks on raw logs/grids.

| Order | Input | Required scope and purpose |
| --- | --- | --- |
| 1 | This prompt, slice-plan.md, ledger.md | Required-full; current execution/acceptance contract |
| 2 | X/AGENTS.md; P/arc16-application-and-test-cleanup/arc-plan.md | Required-full; project rules, inherited scope, approved dev-only termlens risk and serial ownership |
| 3 | W/AGENTS.md | Required-section: new Arc16 authority heading only; earlier historical instructions cannot override it |
| 4 | K/collaboration-framework/SKILL.md; K/project-management/guides/README.md | Required-full; framework3.0.1 and Autonomous handoff rules. Other framework body already linked by current plan is reference-only unless a binding dependency is encountered |
| 5 | K/engineering-methods/guides/01-engineering-methodology.md | Required-section: Roles and Shared Invariants, Two-Contributor Workflow, Autonomous Mode, complete named sections |
| 6 | K/engineering-methods/guides/07-implementation-prompt-authoring.md | Required-full; intake/author–implementer boundaries |
| 7 | K/rust-guidelines/SKILL.md; K/rust-guidelines/guides/14-cli-tools/06-testing.md | Required-full, Rust2.0.0; CLI06 **all1–564** including examples/strengths, not a generic testing reference |
| 8 | K/rust-guidelines/guides/02-api-design.md; guides/12-project-structure.md | Required-section: API-19 destructor behaviour, PS-21 integration-test placement. Relevant ownership/concurrency/unsafe guidance is conditional if you propose changing process/unsafe machinery; such product/support changes are outside this slice and must return to CDC first |
| 9 | K/testing/guides/01-testing-discipline.md; guides/03-validation-gates.md | Required-full; real public contracts, proportionate proof, exact populations |
| 10 | X/crates/oxurack/Cargo.toml; tests/app_cli.rs | Manifest required-full; app_cli required-section: imports/constants1–40; run/run_with_env617–868; hook/TempDir/resource869–941; seven functions named below including cfg/test attributes and full bodies. Required-query: list all run/run_with_env/TempDir callers across this one file to distinguish retained specialized consumers, not full semantic reading of 13k lines |
| 11 | Local assert_cmd2.2.2, predicates3.1.4, assert_fs1.1.4 official docs/source | Required-section: Cargo binary helper, Command/assert output methods, predicates prelude and TempDir creation/persistence/close. APIs below were checked by CDC; recheck resolved versions before use |

Reference-only: old D/maintenance prompt, audits and raw history, except current arc decisions. Do not load the whole historical source/planning archive. No Python input is needed for this seven-case replacement; the original eight-suite parity mapping remains later work.

## Source-grounded implementation

Allowed source commit paths ONLY: `Cargo.lock`, `crates/oxurack/Cargo.toml`, `crates/oxurack/tests/app_cli.rs`, NEW `crates/oxurack/tests/app_cli/cli.rs`. No product code changes.

1. Add exact dev dependencies `assert_cmd = "=2.2.2"`, `predicates = "=3.1.4"`, `assert_fs = "=1.1.4"`. Resolve/update only necessary lock entries. No termlens until02 and no direct tempfile beside assert_fs. Verify normal library/app edges do not acquire these development libraries.
2. Introduce the private family module with `#[path = "app_cli/cli.rs"] mod cli;` in the existing test target. This same-package test-module wiring is deliberate, not a new public API. Move and rewrite these **seven existing functions**, preserving platform cfg attributes and their observable cases; remove their old bodies from app_cli.rs:
   - `empty_pipe_session_and_failed_load_remain_unloaded` (1910): help/status and unloaded play/get/set/save/restart/failed load, exactly two unloaded statuses, no saved file, stdout empty.
   - `inactive_controller_config_is_accepted_empty_and_input_selection_is_rejected_early` (1944): inactive config works empty; explicit controller input without patch exits1 before any endpoint. Never enumerate/open an endpoint.
   - `finite_run_matches_the_seeded_legacy_midi_trace` (2350): same MIDI fixture,2000 samples, exact existing SEEDED_MIDI15 rows and empty stderr.
   - `finite_run_matches_the_seeded_legacy_scope_csv` (2376): exact existing CSV header/15 rows, same stdout, retained count diagnostic. This is finite CSV preservation, not Scope presentation work.
   - `root_and_run_help_use_one_discoverable_cli_grammar` (2433): root/run usage and discoverable run; mixed live/run flags with otherwise-valid patch reject with Clap exit2 and empty stdout.
   - `ui_diagnostics_default_off_and_startup_errors_are_public` (2498): retain default-off, existing-directory/symlink rejection without contents, list conflict exit2/no created directory.
   - `public_config_write_validation_and_formatter_are_preserved` (3841): default/custom write-normalize, formatter use, unknown-field and65537-byte rejection with65536 bound.
3. Use direct `assert_cmd::cargo::cargo_bin_cmd!("oxurack")` or `Command::new(env!("CARGO_BIN_EXE_oxurack"))`, `.args/.arg/.write_stdin/.assert().success()/code()/stdout()/stderr()` and predicates. A small construction function may apply child-local HOME/XDG directories, the three existing hook removals, and a normal finite command timeout; **not** a run/Output/capture wrapper, PID framework or catch_unwind. For exact wire/CSV use the returned output bytes and existing literal oracles; do not snapshot dynamic status or infer strictness from substring matches.
4. Use `assert_fs::TempDir` and child/write/assert APIs directly. Keep fixtures alive through commands and assertions. `into_persistent_if(std::env::var_os("OXURACK_TEST_KEEP_FILES").is_some())` is an optional diagnostic mode; a persisted directory's `close()` is a no-op in1.1.4, so do not claim deletion there. Normal nonpersistent success may explicitly close. Print retained directory location if mode is enabled. Assert_cmd's existing failure report plus captured Cargo log is adequate for these small ordinary cases; no new retention framework. Specialized failure capture remains untouched for03.
5. At the same ordinary public boundary, include absent and malformed `--patch` rejection using an owned missing path and assert_fs-created invalid RON. Require ordinary runtime exit1, useful stderr and empty stdout. These reject a valid help-only/zero-test substitution. Do not add a new parser or alter product errors to make assertions convenient.
6. Keep specialized run/run_with_env/Output/TempDir callers in app_cli.rs until02/03. Remove only newly dead imports/local helpers caused by the seven moves. Do not copy the old collector into the new module or cosmetically split unrelated code. Explain the surviving callers in the report; RTA-04 is only partly addressed here.

Applied guidance: CLI-34 SHOULD supports actual binary/assert_cmd over our bespoke runner; CLI-35 MUST preserves valid/conflicting argument vectors; CLI-37 SHOULD requires actual codes+messages; CLI-38 CONSIDER fits isolated config/CSV fixtures. CLI-36 does not require snapshots; exact deterministic wire bytes remain deliberate domain contracts. API-19 avoids panic-prone custom Drop; PS-21 uses one integration target with private family modules. These choices reduce code while preserving user behaviour, not every old internal fixture mechanism.

## Meaningful gates and return

Run fmt BEFORE final source freeze. From exact X, record source freeze and raw commands/results in artifacts/cc-initial (retain every failed/retried attempt):

```sh
cargo fmt --all -- --check
cargo test --locked -p oxurack --features app --test app_cli cli::
cargo test --locked -p oxurack --no-default-features --features app --test app_cli cli::
cargo test --locked -p oxurack --features app --bin oxurack
cargo check --locked -p oxurack --lib --no-default-features
cargo clippy --locked -p oxurack --all-features --all-targets -- -D warnings
cargo tree --locked -p oxurack --features app --edges normal
```

Also execute a filtered actual finite case to prove module selectors, and inspect the full test-summary blocks/nonzero populations. Normal parallel execution remains default, no serial-only substitution. Run at least one focused validation with the documented persistence mode and report its actual directory/retention semantics, rather than assuming close deletes it. No further custom negative-control machinery: existing exit1/2 cases, missing/malformed input, exact MIDI/CSV and fixture absence assertions discriminate meaningful failures. Full assembled workspace/Make/doc/native-shaped regression gates remain04, not silently waived by these focused checks.

Write concise execution-notes/readback and per-row candidate evidence/closing report. Include exact versions, source/tool mode and command results, actual test names/counts, preserved errors/retries, remaining specialized callers, protected hashes, self-review and deviations. Commit explicit four allowed source paths (only existing changed ones), verify staged allowlist and plain commit; README must never enter the index. Commit only named W execution records/raw artifacts separately. Check authored source/Markdown whitespace only, never raw logs. Return exact X/W commits and clean statuses **except protected README/cache**, release ALL ownership and await independent CDC review. Do not claim acceptance or start02.
