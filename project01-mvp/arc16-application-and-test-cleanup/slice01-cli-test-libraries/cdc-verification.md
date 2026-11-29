# Slice01 independent verification

2026-11-29. Reviewer: CDC `/root/cdc_controller_config`, selected gpt-6.1-sol/high; implementer: distinct CC `/root/cdc_controller_config/arc16_slice01_cc`, selected gpt-6-luna/high. **Accepted within the scoped lint carry described below**, source `50c1546bbafa68cf386e1e593f3b6e17d7902176`, parent `fe591615`; CC planning return `d20a8264d7d8708c04b3204704459b748741a7f2`. Shared corrections remain0/5. No product implementation was repaired by the reviewer.

## Reproduced evidence

After explicit CC release I verified X cwd/branch/HEAD, empty source index and protected README hash, then inspected all four changed source paths, full cli.rs, the removed bodies and actual dependency changes. Cargo.lock adds224 lines with no deletions; manifest changes are three dev-only pins. The normal-edge Cargo tree excludes assert_cmd/assert_fs/predicates. All commands below ran serially on the authorized HOST route, from exact X, with stdout/stderr redirected from command outset into `artifacts/cdc-initial/`. No endpoint was opened.

| Actual command | Result / raw output |
| --- | --- |
| `cargo fmt --all -- --check` | exit0; fmt.log |
| `cargo test --locked -p oxurack --features app --test app_cli cli::` | 8 passed/0 failed/0 ignored/47 filtered; cli-graph.log |
| Same family with `--no-default-features --features app` | 8/0/0/47; cli-no-graph.log |
| `cargo test --locked -p oxurack --features app --bin oxurack` | 168/0/0/0; bin.log |
| `cargo check --locked -p oxurack --lib --no-default-features` | exit0; no-app.log |
| `cargo tree --locked -p oxurack --features app --edges normal` | exit0, no new dev libraries in normal edges; tree.log |
| `OXURACK_TEST_KEEP_FILES=1 cargo test --locked -p oxurack --features app --test app_cli cli::finite_run_matches_the_seeded_legacy_midi_trace -- --exact --nocapture` | 1/0/0/54; persist.log. Actual retained `.tmpShZIbW` under the reported host temp root was checked present, not cleaned. |
| `cargo clippy --locked -p oxurack --all-features --all-targets -- -D warnings` | exit101; clippy.log. All30 distinct source/rule diagnostics inspected, none in cli.rs; one repeats across targets. |

The eight named CLI tests exercise the seven old cases plus missing/malformed patch rejection. Exact15-row MIDI/CSV literals, unloaded session behaviour, public config/formatter and error codes1/2 are retained. Normal parallel execution and the exact filtered finite selector both ran nonzero populations. Failure diagnostics use assert_cmd's ordinary command/code/stdout/stderr report; the retained first-family failure excerpt demonstrates useful output without another runner.

## Lint disposition and review qualifications

Root explicitly approved carrying diagnostics in unchanged regions to03/04 rather than expanding01. The25 retained test diagnostics are int_plus_one, for_kv_map, clone_on_copy, double_ended_iterator_last, needless_borrow/range_loop, too_many_arguments, collapsible_if, obfuscated_if_else and useless_vec. The five product source/rule pairs are two control.rs argument-count sites, its test-only drop_non_drop, completion.rs single-character insertion and input.rs redundant matching. Product bytes are unchanged; retained test regions are unchanged except shifted line numbers. This is source attribution, **not a pristine-fe baseline Clippy execution**. No lint was suppressed, the broad command is not reported passing, and final Arc16 strict quality remains mandatory.

CL05 is explicitly amended for this slice: affected functional/format/dependency gates and honest measurement/carry of the broader lint failure. Was: all applicable gates including full package Clippy pass. The broader quality result remains OPEN under Arc16 TD07 and03/04. Root's recorded disposition authorizes this scoped acceptance; no original product criterion or final gate is waived.

`scope_panel_for_status` was already unused at fe591615: the complete symbol query finds only its definition1479. CC's statement that it became dead because of these moves is inaccurate. Its removal loses no executed assertion; full same-capture Scope/frame/CSV composition remains owed04. SEEDED_MIDI's only two old callers were the moved finite cases. The pure config case now lacks the old Unix-only cfg; it contains no Unix API, broadens rather than removes selection, and makes no Windows execution claim. Other relevant cfg boundaries are retained.

CC intake/readback was reviewed as attestation against the manifest and source, not independent proof of every original tool delivery or comprehension. The caller artifact is a post-move query. Two initial failure files contain authored summaries/excerpts, not complete original raw streams; they remain identified as such, without invented reconstruction. Fresh CDC final command logs are original raw outputs. This evidence qualification is not a product repair or correction pass.

## Row walk and bubble-up

| Row | Independent disposition |
| --- | --- |
| CL01 | done/reproduced: seven old bodies replaced, direct library APIs, no duplicate ordinary runner |
| CL02 | done/reproduced: both feature runs and exact domain assertions, error contracts and absence checks |
| CL03 | done/reproduced: per-case child environment and library fixtures; normal close plus actual opt-in persistence |
| CL04 | done/reconciled: source allowlist, dev-only tree, no-app check and unchanged protected hash |
| CL05 | done/reproduced under explicit scoped amendment above; full strict lint remains owed by the arc |
| CL06 | done/reconciled: exact committed handoff, six-row accounting and independent review |

Slice01 delivers its assigned ordinary-CLI increment, not full harness cleanup. Remaining run/Output/custom TempDir/PTY owners and the nine audit findings remain with02/03/04. Source uses Cargo's compiled binary, no new public API/example/runtime dependency or product changes. Root may inspect immutable commits while CDC prepares02; no source writer is active. Source dirt remains exactly protected README (opening hash unchanged) and unknown cache; forbidden audit remains untouched. No Scope, hardware, main, CI or higher-scale acceptance is implied.
