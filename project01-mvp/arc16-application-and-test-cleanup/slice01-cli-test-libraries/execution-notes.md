# Slice01 CC execution notes

Date: 2026-11-29. Assignment: initial implementation, exact prompt SHA256 30b5e10a1038fd5c4d84179e76fa9474ef600234054ffd5de3d7d70c5cb57335. Source X: /Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, expected branch codex/terminal-tech-debt-cleanup, base fe5916157e582b4d22ef1063ffe78a8ba3c83608. Opening status: protected README modification only plus unknown untracked crates/oxurack/examples/rack_live/__pycache__/; neither read for content, altered, staged, nor cleaned. Forbidden original audit not read or traversed.

## Intake: text reads

All reads used bounded cat or explicit sed -n ranges. Large outputs that were clipped were recovered with contiguous ranges; no summary, hash, or grep substituted for required prose.

- Required-full prompt: cc-prompt.md, complete cat (SHA above); slice plan 13/13 lines and ledger 12/12 lines, complete cat.
- X AGENTS.md 27/27 lines and Arc16 arc-plan.md, complete cat. W AGENTS.md: read only current authority heading/body, lines 1–3; historical authority was not used.
- Collaboration framework 3.0.1 SKILL.md, complete 574-line text in bounded portions; project-management guides/README.md, complete 232 lines. The README requires canonical records, distinct source/planning worktrees, explicit prompt preservation, and independent acceptance; Autonomous Mode includes the authorized endpoint and no downstream scope inference.
- Engineering methodology guides/01-engineering-methodology.md: required complete sections Roles and Shared Invariants (81–101), Two-Contributor Workflow (102–153), Autonomous Mode (326–550; complete named section). guides/07-implementation-prompt-authoring.md: full 524 lines in contiguous portions; CC intake contract and pre-edit source-cited readback applied.
- Rust Guidelines 2.0.0 SKILL.md: complete 611 lines in bounded portions. Rust guides/14-cli-tools/06-testing.md: complete 564 lines, specifically CLI-34 through CLI-38 including all examples and strength labels. guides/02-api-design.md API-19 (565–599) and guides/12-project-structure.md PS-21 (630–669) read in full. No process supervisor, unsafe code, or product-process ownership is introduced, so conditional process/concurrency/unsafe guides do not trigger.
- Testing guides/01-testing-discipline.md and guides/03-validation-gates.md, both complete. Applied behavior-level contracts, native commands, exact populations, retained failures, and proposed-done evidence strength.
- X crates/oxurack/Cargo.toml, complete 65 lines. tests/app_cli.rs: required imports/constants 1–40; run/run_with_env 617–868; hook/TempDir/resource 869–941; complete bodies of the seven named tests at 1910, 1944, 2350, 2376, 2433, 2498 and 3841; cfg/test attributes included. Results were partitioned at lines 1880–2035, 2320–2545, 2500–2590, and 3840–3940; no read of unrelated full-file semantics was claimed.
- Required caller query over this one test file: rg -n 'run_with_env\(|run\(|TempDir|struct Temp|fn .*hook|remove_var' .../tests/app_cli.rs. The post-move query returned and preserved all 50 matches in artifacts/cc-initial/app-cli-callers-query.log. The seven assigned bodies were the only test removals; retained specialized callers and helper definitions remain visible in the complete query result.
- Local resolved dependency source directories exist for assert_cmd 2.2.2, predicates 3.1.4, assert_fs 1.1.4. Inspected assert_cmd cargo helper, stdin, timeout, assert, code/stdout/stderr APIs and assert_fs TempDir/child/write/persistence/close APIs. Cargo.lock currently contains assert_fs 1.1.4; assert_cmd/predicates need lock resolution.

## Contract readback before edits

CL01 requires exactly seven existing ordinary public CLI/config/finite cases to move to one private family module and use direct assert_cmd/predicates plus assert_fs; keep specialized owned-process consumers in app_cli.rs for slices 02/03. The test target remains one integration binary via private path module wiring (PS-21). Add the three exact dev pins only; verify normal dependency edges remain unchanged.

CL02 means preserving empty-session unloaded behavior (exactly two unloaded statuses, no save, empty stdout), inactive config acceptance and early explicit-input rejection without probing endpoints, exact 15-row MIDI and CSV oracles, CLI help/argument behavior (Clap exit 2), UI diagnostics startup/default-off failures, and default/custom config formatting, unknown-field and 65,537-byte rejection. Add missing and malformed --patch checks at the compiled binary boundary with runtime exit 1, useful stderr and empty stdout. Direct runtime assertions are necessary: a selector that runs zero cases, a help-only test, or mere substring checks would not preserve these contracts.

CL03 requires command-local HOME/XDG and removal of the three existing test hooks where applicable, normal finite command timeout, direct fixture ownership until assertions finish, and no custom run/Output/PID/collector framework. Opt-in OXURACK_TEST_KEEP_FILES persistence must print its actual path; assert_fs 1.1.4 makes close() a no-op after persistence. Normal successful nonpersistent fixture ownership may close explicitly. Diagnostics default off and list conflict remain no-output/no-side-effect cases.

CL04 confines source changes to Cargo.lock, package Cargo.toml, app_cli.rs, and new app_cli/cli.rs; README and unknown cache remain protected, and the forbidden audit remains untouched. No product, Make, Python, Scope, renderer, transport, endpoint, push, merge, release, or later-slice work.

CL05 names the full serial gates exactly as in the prompt: fmt; app_cli cli:: both graph configurations; app binary tests; no-default-feature library check; strict all-target Clippy; normal-edge cargo tree; plus a filtered finite case and one actual persistence-mode focused validation. Preserve raw commands/results and all failed attempts; inspect full test summary blocks and nonzero selected populations. Host-authorized execution is required for all Cargo app/PIPE/PTY test and Git write commands. No known restricted IPC retry.

CL06 requires proposed per-row evidence, exact source/planning commits, allowlist staging, protected-hash/status checks and release of ownership for CDC independent review. Self-review and green commands do not independently accept this candidate.

Guidance rationale: CLI-34 SHOULD exercises the real binary with assert_cmd; CLI-35 MUST keeps argument combinations/failures; CLI-37 SHOULD asserts exit codes and meaningful diagnostics; CLI-38 CONSIDER uses isolated fixtures. Exact seeded wire/CSV bytes remain deliberate contracts, so CLI-36 does not require snapshots. API-19 avoids panic-prone teardown; persistence is an explicit irreversible diagnostic mode. PS-21 keeps one Cargo integration target and private module. This is consistent with CL01–CL06 and the source callers; no unresolved design choice blocks implementation.

## Execution evidence and attempts

All Cargo source commands below ran from X on the named task branch. The offline app-bin cargo check resolved 22 development-related lock entries (including only the requested assert_cmd 2.2.2, assert_fs 1.1.4 and predicates 3.1.4 direct pins) and passed; no runtime dependency edge was added. The normal-edge cargo tree command passed and its complete raw output contains no assert_cmd, assert_fs or predicates entries. The exact resolved package versions are present in Cargo.lock.

Successful required gates, with command and raw output in artifacts/cc-initial:

- cargo fmt --all -- --check: exit 0.
- cargo test --locked -p oxurack --features app --test app_cli cli::: 8 passed, 0 failed, 47 filtered; all 8 module cases executed.
- cargo test --locked -p oxurack --no-default-features --features app --test app_cli cli::: 8 passed, 0 failed, 47 filtered.
- cargo test --locked -p oxurack --features app --bin oxurack: 168 passed, 0 failed, 0 filtered.
- cargo check --locked -p oxurack --lib --no-default-features: exit 0.
- cargo tree --locked -p oxurack --features app --edges normal: exit 0; no direct test-library packages in normal edges.
- OXURACK_TEST_KEEP_FILES=1 cargo test --locked -p oxurack --features app --test app_cli cli::finite_run_matches_the_seeded_legacy_midi_trace -- --exact --nocapture: 1 passed, 54 filtered. It printed retained fixture /var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/.tmpYGf5iq. The directory is intentionally persistent; assert_fs close does not remove it after persistence.
- An earlier selector-only run of the same finite MIDI test passed 1/1, 54 filtered. It preceded the assertion-only change below. It is retained in finite-midi-persisted.log; the fresh final focused run is the nocapture log.

Preserved failed attempts: attempt-00-fmt-duplicate-dep.log records an initial cargo fmt failure caused by an accidental duplicate dependency insertion; the duplicate was removed and formatter passed. attempt-01-cli-family-failed.log records 7/8 passing on the first full module run: the absent patch's actual runtime stderr says “oxurack: patch error: I/O error: No such file or directory (os error 2)” and does not echo the path. The test was narrowed to the useful existing “patch error” diagnostic, not production code, and both final feature-graph runs passed 8/8. The first filtered compile also warned about the original now-unused SEEDED_MIDI constant and scope_panel_for_status helper; both were newly dead only after the assigned moves and were removed. The subsequent focused compile/test has no warnings.

Strict gate cargo clippy --locked -p oxurack --all-features --all-targets -- -D warnings failed (exit 101) with 30 distinct source/rule findings and is not claimed complete. The full output is clippy-all.log. Grouped by affected path and lint:

- tests/app_cli.rs: 25 findings in retained/specialized tests: int_plus_one (1), for_kv_map (1), clone_on_copy (11), double_ended_iterator_last (1), needless_borrow (1), needless_range_loop (2), too_many_arguments (1), collapsible_if (4), obfuscated_if_else (1), and useless_vec (2).
- src/app/live/control.rs: too_many_arguments on run and run_supervised, plus drop_non_drop (3).
- src/app/live/completion.rs: single_char_add_str (1).
- src/app/live/input.rs: redundant_pattern_matching (1).

The test-target compilation reports 25 app_cli findings and five other source findings. The regular binary target repeats the run_supervised too_many_arguments finding; it is the same source/rule finding and is not double-counted. No diagnostic points into new app_cli/cli.rs. Those reported locations are outside the new module or untouched product source; they were not repaired because this assignment allows no unrelated product or specialized-support cleanup. CL05 therefore remains open for independent disposition, not green.

CDC's direction after reviewing the captured Clippy population is to carry these 30 retained-region findings to slices 03/04, not repair them in Slice01; the final Arc16 strict gate remains owed. This attribution is by unchanged source-region review, not a separate pristine-baseline build. Preserve the complete failed gate for CDC's independent disposition.

Source self-review: the new module contains seven moved cases and one added missing/malformed patch case; original seven bodies are absent from app_cli.rs. The module selector population is eight. Specialized run/run_with_env/Output/TempDir, collectors, and process helpers remain for later slices; RTA-04 is partial as prescribed. Source changes are confined to the four allowlisted paths. README opening/final digest is fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79; unknown cache remains uninspected/unmodified.

## Source commit and freeze

Source commit: 50c1546bbafa68cf386e1e593f3b6e17d7902176 on codex/terminal-tech-debt-cleanup, parent fe5916157e582b4d22ef1063ffe78a8ba3c83608. The verified staged allowlist was exactly Cargo.lock, crates/oxurack/Cargo.toml, crates/oxurack/tests/app_cli.rs and crates/oxurack/tests/app_cli/cli.rs; cached diff whitespace check passed. Source status after commit is otherwise clean apart from the protected README modification and unknown untracked cache. README digest matches the opening value exactly. Slice records/artifacts are being committed separately from W; independent CDC review remains pending.

Source file digests at freeze: Cargo.lock f1e3f50bf64b4ef5302a273ef95c0c2f8fce849fba74a0af6c1ee0ce0c315600; crates/oxurack/Cargo.toml 22d67e0ff560ee5c314bd3b5ec488bde605dfb28f381d9ec32c9e8dc065b5a22; crates/oxurack/tests/app_cli.rs 4d9e3b326877e03b504ac4790d55590d01ed6175d5cbb535c384e18e7cef2891; crates/oxurack/tests/app_cli/cli.rs c109c7070cc159a145b75eb0acd15f991b2700d1df01d1b64ef099d639735ee2.
