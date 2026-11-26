# CC correction01 — complete the existing06 grammar/UTF-8/history contract

## Identity and authority

Execute first corrective iteration for Arc07/Slice06, `arc07-live-interface/slice06-terminal-completion/cc-prompt-iteration01.md`. Predecessor immutable `cc-prompt.md` SHA3815f6b22e212e80f0ad719dc7cdf764f17f809b7959948411f8b86d3ff60c42. Current initial return7c4d44bb6a4da5089981dc866443cc8c7ce2fb36 is NOT accepted; all8TC rows stay open. Four finite F01–F04 findings in current `cdc-verification.md` govern this correction, not a new inquiry or scope extension. Zero corrections executed before this dispatch; one of five on execution.

Same explicitly selected Two-Contributor Autonomous roles: CDC `/root/cdc_terminal_scope_planning` gpt-6.1-sol/high independently reviews; resumed CC `/root/cdc_terminal_scope_planning/arc07_slice06_cc` gpt-6-luna/high implements; parent coordinates only. No model/provider/settings substitution or renewed budget question. Stop after06 independent acceptance/close/retro/bubble-up, no future08/09/03/04. Source X remains `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations` on actual dedicated branch codex/arc07-terminal-completion, clean7c4d44b. W remains separate planning. Protect mainbcb/S9b/I7f/acceptedArc15ref and sole original untracked audit; never consume/edit/stage/remove/normalize it. No main mutation/merge/push/PR/release/endpoint/research merge/memory edits/external messages/new investigation/dependency.

On dispatch CC alone owns X/index and named06 execution/ledger/CC-close/new artifacts; CDC/root hold mutations/unstable-source review until stable clean committed handback. Allowed product changes ONLY completion.rs, editor.rs, completion_regression.py under X/crates/oxurack/examples/rack_live/. Add focused tests in these existing files. No source repair by CDC. If a necessary change exceeds these paths/binding decisions, return exact evidence first. No optional matrix expansion, parser redesign, fork, new worker/platform/public API or generic library inquiry.

## Required reading and prospective intake

Read before affected edits and record actual extent/source state plus source-cited contract readback in slice-plan.md's new iteration01 intake section. Recover all clips; hashes/greps are not body reads. On context recovery reload unavailable governing text. Same installed framework3.0.1/Rust2.0.0 and original preservation/ownership/ledger/independence contracts govern.

| Order/input | Required extent |
| --- | --- |
| This iteration prompt, slice-plan.md, ledger.md, cdc-verification.md | Required-full current assignment, all8TC, actual initial failure evidence and four findings; initial CC closing report is reference-only history, not acceptance |
| Initial cc-prompt.md | Required-section Assignment/authority; Required-reading/preflight manifest (honor still-applicable normative inputs, reload if lost); Source reconnaissance/applied guidance; Binding behavior/recipe; Discriminating checks/final gates; Mutation allowlist/commit/return. Current3-file repair allowlist above narrows original9file scope; all original behavior/gates remain |
| W/AGENTS.md current Nov25 authority; project-plan.md Current amendment/Version3.92; Arc07 arc-plan.md current header/Version3.17 | Required-section current endpoint/roles/correction ownership; giant unchanged history reference-only |
| Installed framework authoring07 guide Corrective iterations; PM02 Slice iteration filenames/preservation and PM03 Issuing/executing iteration; work-verification05 Evidence during correction review | Required-sections preserved assignments, no reset, no self-acceptance, exact source/date retained claims |
| X current7c4d44b completion.rs | Required-full508lines; all positional candidate branches, token boundaries/filter/span and six tests. This is the core correction surface |
| X editor.rs LiveCompleter/run_tty/menu construction; full completion_regression.py | Required-section complete LiveCompleter/menu builder/call integration and history construction; required-full210-line existing PTY script, especially105–110 incomplete history proof and all real selection helpers |
| Published local /Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/reedline-0.52.1/src/menu/mod.rs | Required-section InputMode/MenuBuilder with_input_mode and effective_input_mode; default CursorPrefix versus public FullBuffer. lib.rs343–346 confirms InputMode export |
| Same released src/menu/menu_functions.rs | Required-section completer_input/resolve_completer_input206–254, CompletionDisplay accept473–479, replace_in_buffer+commit_buffer_replacement536–595; understand current real span application |
| D/artifacts/cdc-review/focused-probes.json and same-token-suffix.json; paired terminal files | Required-data inspect complete three-case JSON and suffix JSON, expected/observed/exit; terminal payloads relevant panic/no-records/usage witnesses. Review scripts .py.txt as exact reproduction references. Preserve first diagnostic Escape/CtrlU setup failure separately, not product cleanup evidence |

Readback must explicitly explain why merely adding UTF-8 test strings, changing menu InputMode alone, or observing Up keypresses cannot close these findings. Identify full-token span versus cursor-prefix filter and actual accepted/executed selection. No new permission request after coherent intake.

## Four binding repairs and concrete route

**F01 / TC01–02.** At current candidates(), `patch SOURCE PORT` has a validated source-output→target-input-module arm; `unpatch SOURCE PORT` is absent. Add the exact parallel alternation (not a broad wildcard that swallows later positions):

```rust
["patch", source, source_port] | ["unpatch", source, source_port] => { /* existing validated patch body */ }
```

This sketch is source-checked, not compiled drop-in. Preserve all existing source/target port direction and exact route occurrence checks. Add both command families to the same position matrix, with expected target modules `tm_main` and `λfo.main` for sample snapshot's clock_main/pulse; wrong source/input must still return empty. In actual PTY begin `unpatch clock_main pulse t<Tab>`, accept TM_MAIN, complete `cl<Tab>` to CLOCK, complete occurrence0, then Enter and verify disconnected0. Do not type full target name manually and call the target-module category covered.

**F02 / TC04.** `rfind(char::is_whitespace)` returns a byte index; adding1 is invalid for U+00A0/U+2003/U+3000 delimiters. Compute start with char_indices and the matched character's len_utf8, keeping checked cursor boundary validation and end at next whitespace byte boundary. Representative uncompiled shape:

```text
start = line[..pos].char_indices().rev().find(is_whitespace)
        .map(index + character.len_utf8()).unwrap_or(0)
end = first whitespace in line[pos..], otherwise line.len()
fragment = &line[start..pos]
whole_token_span = start..end
```

Test all named multibyte delimiters at valid byte cursors and the existing invalid cursor offset. Exact module suggestions must be returned without panic. Actual TTY `get` + U+2003 + `tm_m<Tab>` must select tm_main and a parameter and execute a valid getter, process remains usable/normal exit. Existing ASCII/non-ASCII/dotted names stay supported. This fixes an inherited minimal-completer bug under the already-issued full06 UTF-8 requirement, not a broad parser repair.

**F03 / TC04.** Configure the existing ColumnarMenu with verified public `.with_input_mode(reedline::InputMode::FullBuffer)` using existing MenuBuilder import. The released default CursorPrefix hides same-token right text and cannot support a full enclosing-token span. Keep current menu name/ownership/ACK/callbacks/credit logic. In complete(), prefix-filter candidates using `line[start..pos]`, NOT the whole enclosing token. Span still covers start..end, so wrong right fragment is replaced; preserve unrelated trailing arguments. Avoid adding redundant whitespace before an existing separator (append only when needed); no replacement of the whole command and no stripping free-value/RON arguments. Existing span UTF-8 validation/caps/deterministic candidates remain.

Discriminating helper case is `get tm_main inv|ZZ`: it must offer inversion_probability, span both invZZ and applied text becomes the valid getter. Another `set tm_main inv|ZZ 0.375` must preserve literal ` 0.375`. Existing unit with cursor inside already-correct inversion_probability is insufficient. Real PTY must Tab-select/accept/submit those wrong-tail cases and verify getter .25 / setter .375 respectively (arrange known prior scalar explicitly); no surviving ZZ, extra argument/usage rejection or duplicated parameter fragment. Menu visibility alone is not proof. Use the released full-buffer/span behavior; no dependency patch or new editor architecture. If actual released API behavior contradicts this precise route, report the exact bounded case rather than inventing a workaround or starting an inquiry.

**F04 / TC05 oracle.** Keep the valid separate1001-entry in-memory eviction test. Strengthen actual history proof: submit a known `set tm_main inversion_probability 0.5`, start from empty input, Up recalls exactly that prior mutation, edit its numeric text using actual cursor/Backspace keys to0.75, Enter, then a fresh getter must read0.75. Separately Up/Down must restore the saved draft (an empty draft is sufficient, explicitly assert the empty prompt after Down before typing the next command). Do not merely press Right at line end and Down, then execute a new unrelated command. Existing Left/Right/Backspace/partial-watch/ID2/tombstone/Scope/refresh cases remain; reset fixture scalar to its required value before watch to preserve later expectations.

## Proof, preservation and final return

Add focused tests before fixes where practical and retain the failing old7c discriminator results; CDC's actual old PTY repros already establish F01/F02/F03, so do not build another negative-control platform. Existing six matrix tests and complete prior actual-PTY positive are preserved; new source tests address exact missing positions/delimiters/wrong same-token tail. The F04 change is evidence strengthening; do not claim an underlying history production defect.

Only ordinary source-guided repair/validation is authorized, no expanded investigation. Development runs are allowed and retained. Freeze repaired Rust+harness before FINAL proof; no optional refinements after freeze. Rerun all original current affected gates: default/no-default facade all-target tests and doctests; make lint; strict all-feature/all-target workspace Clippy; warning-denying docs; four prescribed example builds; full new completion/canonicalPTY/sixtrace/eightshutdown scripts, fresh DEFAULT rack-live build immediately before EACH complete script. Actual known local IPC restrictions authorize direct require_escalated host runtime execution without manufacturing another expected sandbox failure. Record actual modes, commands/exits/populations and source identity; preserve every real failed/setup/restricted/retry attempt, raw receipt bytes, warnings and source/date limitations. No unchanged retry without diagnosed setup/source difference. No hardware endpoint.

Original core479/graph69/fullhost1129/0/3 at0a/Nov4 and distinct restricted1115/4/3 may remain exactly dated evidence after unchanged consumed-input walk; they are not new runs. No newly proposed row is independently accepted yet. After repair CDC must independently reproduce all8row acceptance, including current full feature/process integration; do not carry initial CC attestation as acceptance. Retain original99 runtime tests/assertions (currently108 with additions), all protected outcome/paint/publication/credit/watch/trace/cleanup invariants and pre-existing regular-file README recipe. No changes to controller/transport/visual work or core/RT/fixtures/manifests.

Artifacts home: NEW D/artifacts/cc-iteration01/ for this intake/execution/frozen gate evidence. Do not overwrite cc-initial or cdc-review observations. Append dated iteration01 sections to current CC closing-report/slice-plan/ledger, preserving earlier proposed cutoff and failures; no retrospective/independent acceptance signature. Commit only actual changed three source paths with exact `git commit --only --` paths, no amend/rebase of earlier81cd/7c commits. W commit only named slice execution/ledger/CCclose and explicitly enumerated NEW iteration01 artifact files, preserve all unknown/index state. Prompt is immutable after issuance; further instructions require next numbered prompt.

Return exact current assignment/hash/issuance ref, source/planning refs and changed paths, all8row proposed disposition with F01–F04 answers, full actual gate populations/raw logs, intake/readback, artifact inventory/bubble-up and explicit clean committed X/W/index ownership release. Do not stop at a description of the repair; implement, validate, commit and return. No successor work.

## CDC author readiness before issue

Actual initial source/508-line helper/210-line harness and independent negative traces inspected; four findings map to existing criteria. Public released0.52.1 FullBuffer/MenuBuilder and span application are verified locally; no library decision is open. Byte-boundary algorithm and prefix/span distinction, exact missing pattern, real selected wrong-tail outcomes and actual edited-history execution are specified. Same original finite snapshot/native/ACK/lifecycle/quality/source-date contracts retained;3-file mutation scope and all8rows unchanged. Packet is finite and source-specific, with actual readback/evidence home and no giant-history reread mandate. No unresolved scope/architecture/acceptance choice; local helper/test mechanics remain CC discretion.
