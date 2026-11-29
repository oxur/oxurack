# Slice02 independent verification — accepted

2026-11-29, final execution checked by10:17UTC. CDC `/root/cdc_controller_config`, selected gpt-6.1-sol/high, **accepts all six Slice02 rows at source `0b4be59c3ab1dc8b4294031500c9d87540e88654`** after two corrections and distinct CC's committed release (`c367c3332c08840233a8a57b9c618e76b16f0d1e`). Shared maintenance count is2/5; no reset. No product implementation was repaired by the reviewer. Acceptance uses the existing root-approved retained-lint carry to03/04, not a claim that the strict whole-package gate passes.

## Independent final evidence

After release I rechecked exact X cwd/branch/HEAD, empty index and protected README SHAfd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79. The complete3808 ui.rs and final18-line diff were inspected. Final UI SHA isadf1229e00b0914214efcca08aeafb27b07a0dc640624d449310ba90b2d5d3f4 before and after validation. Original prompts and failures remain preserved. Raw command output was redirected from outset into `artifacts/cdc-iteration02/`; all app tests and Clippy used the authorized HOST route, serially, with no endpoint selected.

| Actual command | Result and raw record |
| --- | --- |
| `cargo fmt --all -- --check` | exit0; fmt.log |
| `cargo test --locked -p oxurack --features app --test app_cli ui::` | 4passed/0failed/0ignored/53filtered,9.38s; ui-graph.log |
| Same UI family with `--no-default-features --features app` | 4/0/0/53,9.53s; ui-no-graph.log |
| `cargo test --locked -p oxurack --features app --test app_cli cli::` | 12/0/0/45,9.39s; cli-graph.log |
| `cargo tree --locked -p oxurack --features app --edges normal` | exit0; tree.log excludes termlens/portable-pty/filedescriptor/vt100/vte0.15 |
| `cargo clippy --locked -p oxurack --all-features --all-targets -- -D warnings` | exit101; clippy.log has21 retained test sites and six product occurrences (five distinct product pairs); none in ui.rs |

The UI family is three actual public workflows plus one literal control; cli:: adds the eight accepted ordinary CLI cases. The control discriminates filled Ready, menu description tokens, menu-cursor versus separate current draft, malformed/duplicate PID rows and wrong parent identity. CC's `cc-iteration02/decoder-controls-before-fix.log` shows both false selected-description matches true under the unchanged old matcher, then the corrected control passes. The final first-token matcher and exact completed bipolar selector preserve the actual port-selection proof. Fresh status again checks wrap-aware current `sample=0 running=false` after the submitted-response fence.

Current code and reproduced tests establish admitted repeated responses, history trimming/reopen/edit and error preservation, completion/editing/Unicode/occurrence/note/label/selector workflows, watch draft/menu coexistence, save/fresh-reload state, natural terminal Eof and post-exit stdout checks. Known-child checks validate the actual app parent, exact PID set and editor/trace roles, followed by ESRCH and empty code1 pgrep. File sinks are an ordinary UI adaptation, **not** pipe-pressure/FIFO EOF, arbitrary-descendant exclusion, before-parent-exit Termios restoration or whole-screen integrity proof.

## Retention, row walk and limits

UI01–UI06 are reproduced/done. Manifest pins and lock additions are dev-only; existing normal versions are disambiguated, not silently upgraded. Two old completion bodies and five menu helpers were removed; the old mixed history body retains only sync-failure/Termios. `app_cli.rs` is+1/−1154; the final direct-library ui.rs is1202 lines with actual domain assertions and small direct helpers, plus four private nested module-wiring lines. There is no net test-source reduction claim at this stage; removal of remaining generic runners is03. Caller evidence and the unchanged remaining lifecycle/controller/diagnostic/frame/CSV source preserve their03/04 owners. No audit finding or TD row globally closes here.

The inspected retained `.tmp04nBn1` fixture belongs to source3808: parent40532, trace40533/editor40534, actual current sta/STATUS plus sample300 grid,312-byte nonempty MIDI and fresh zero-byte MIDI. Its PID/stream facts are dated source-qualified observations, not a reconstructed current run. Final correction changes only selected-token matching and the restored state assertion; current independent family execution supplies final functional proof. No redundant persistence run was added. Product/bin168 and sync-failure/Termios proof retain their prior unchanged-source qualification; final assembled matrix remains04.

Historical FileExists startup cause remains unknown. Its failed PID/fixture were not retained, and later passes do not resolve it. No unknown-directory scan, deletion or cause claim occurred. Current launch metadata makes future failures diagnosable. Initial formatter auto-review rejection was handled by scoped formatting and read-only workspace check. A nonmutating CDC lookup guessed a nonexistent source-hash artifact filename; it supplies no evidence. Actual before/after hashes and current raw gates are recorded above. No raw grids/logs were whitespace-normalized or checked as authored prose.

Signed: CDC `/root/cdc_controller_config`. Source accepted for this child capability; Arc16 remains open, shared2/5. Scope11 stays parked, original03 human witness remains open, main delivery waits for the completed arc. Prior reviews below remain historical evidence.

---

# Historical Slice02 independent review — correction required

2026-11-29. CDC `/root/cdc_controller_config`, selected gpt-6.1-sol/high, reviewed committed source `c973fe5a7d14a05c2019da40ba1095ed49c09d54` after distinct CC's explicit release at W `f066a04f033b28ec43fe3af6b95fba40c9480c94`. **Not accepted.** No CDC product repair or fresh Cargo gate has run. The reviewer authored the original design and earlier coordination, so this is implementation review, not a claim of design independence. Root's separately reported source checks agree with the central findings.

Identity/status/index and protected README SHA were rechecked. Only the original README modification and unknown bytecode remain in X; W retains only the forbidden original audit untracked path. That directory was not traversed. The complete1197-line new ui.rs, manifest/wiring changes, immutable initial prompt, current execution notes and failed raw CLI population were inspected. New helper/library use is direct, but the assertions do not yet establish the prescribed behaviour.

| Finding | Actual checkpoint evidence | Required disposition |
| --- | --- | --- |
| UI-F01 serious: stale response/filled prompt false success | ui.rs94 and repeated407–620: `contains("[ready]> ")` also matches a filled draft; reused full_text values/messages lack a submitted-response fence | Small current-empty/submission helpers; apply to all repeated business replies and fresh reload |
| UI-F02 correctness: numeric menu false match | ui.rs51–56 uses selected.contains(candidate), so10 matches1; specified literal negative controls absent | Exact numeric token matching and snapshot controls |
| UI-F03 correctness: weak known-child identity | ui.rs378–420 silently filter_map-drops invalid pgrep lines; ps count/whole-output role substrings do not validate every PID/PPID | Strict leaf decode, exact set/parent/roles, query errors explicit |
| UI-F04 correctness: completion overclaim | Explicit terminal Eof only on history-open error; fresh stdout checked before quit near1180 | Natural terminal Eof where claimed and final post-exit empty-stream checks |
| UI-F05 parity: unrecorded input change | ui.rs589–624 edits history value to.57; initial recipe requires.75 | Restore approved existing input, no new scenario |

The final `artifacts/cc-initial/cli-graph.log` has11 actual names under cli:: (eight CLI and three nested cli::ui tests),10passed/1failed. Reopened history reports product-prefixed `oxurack: File exists (os error17)`, not evidence of shell noclobber. Its normal fixture auto-cleaned and this launch PID was not recorded; no exact historical directory check is possible from this receipt. Source uses three distinct stdout filenames. An isolated retained pass does not resolve it. Immutable product trace.rs812–825 can return a bare create-directory error for `/tmp/oxurack-trace-{PID}-{nonce}`; this is a possible source path, **not established cause**. No directory scan/deletion, product mutation or runtime retry was performed by CDC.

Initial UI3/3 graph modes, retained sync-Termios1/1 and persisted complex1/1 remain CC receipts with their actual source/method qualifications, not independent acceptance. The persisted watch predicate improvement establishes co-observed current draft/menu and event; it does not establish the cause of the earlier immediate-snapshot failure. Normal dependency and fmt receipts pass; broad Clippy remains carried. Two old completion bodies and five menu helpers were removed; the mixed history test retains its sync-only owner. app_cli.rs is+1/−1154, ui.rs adds1197, and private nested wiring adds4 lines. This is direct-library adoption, not a net source-line reduction yet.

Issue immutable iteration01 as the first shared corrective execution (1/5 when acknowledged/executed). All six slice rows remain OPEN. No renderer/Scope feature or library-veto change is authorized. After correction, independently inspect and reproduce affected gates before any acceptance.

## Independent3808 review — two finite residuals

After source3808 was committed, CDC read its complete1188-line ui.rs through immutable Git objects while CC finished W evidence. Final W release is960802c56d7ed83a729f742a1dde30c02f6517f9. Central current-empty/fresh-response/EOF/PID improvements are supported; the new normal/continuation draft helper and literal controls address the actual observed menu-cursor association. No mutable source inspection, build or repair occurred during CC ownership. Root independently identified the same two remaining issues.

UI-F02 remains incomplete: selected_row_matches65–72 compares any token in the selected row, so `>10) reference 1` still satisfies1, and a description word can satisfy a different selected candidate. UI-F05's original.75 input is restored, but fresh STATUS near1171 now asserts sample0 without the original running=false state. These are source-proven assertion gaps, not product bugs or runtime reproductions. Canonical `cc-prompt-iteration02.md` repairs exactly these two under shared2/5 on execution. No knowingly invalid independent Cargo run was added.

CC's exact final UI hashfd852ad7891bfcf6fdcf419e38d0b472146f9922bf2d9fedbfd0e727b904bcad has UI4/4 in both graph modes, cli::12/12, pure1/1 and persisted complex1/1; these remain attested pending independent final reproduction. Actual retained fixture.tmp04nBn1 records parent40532, trace40533/editor40534 and natural post-exit pgrep1 with empty streams. Strict Clippy has27 retained occurrences (21 test+six product; one product source pair repeats across targets), none in ui.rs. Five then one redundant-closure diagnostics and earlier source-qualified predicate failures were corrected before that final hash; earlier provisional passes are not relabeled final.

Initial correction filename iteration01-cc-prompt.md deviates from canonical cc-prompt-iterationNN.md. Its issued bytes/path remain preserved; correction02 uses the canonical name. This process deviation does not alter the correction allowance. All rows stay OPEN until corrected candidate review/reproduction.
