# CC implementation — Arc07/Slice06 terminal completion

## Assignment, authority and stable inputs

Execute this INITIAL implementation assignment, `arc07-live-interface/slice06-terminal-completion/cc-prompt.md`, then return proposed-done to CDC `/root/cdc_terminal_scope_planning`. All eight TC rows govern; zero of five corrections executed. Duncan explicitly selected Autonomous Mode, CDC gpt-6.1-sol/high and CC gpt-6-luna/high. You are the fresh fork_none CC, sole implementer; actual backend beyond tool configuration unknown. The parent coordinates only. No inherited/default substitution. The authorized execution endpoint is ONLY06 independent acceptance/close/retro/bubble-up, then STOP, not whole Arc07.

R=/Users/oubiwann/lab/oxur/oxurack; X=R/.worktrees/codex-arc15-interactive-runtime-foundations, actual dedicated branch `codex/arc07-terminal-completion`, clean input bcb56c5cb1f6c36128b10445227842faa0e14788. The pathname is reused from accepted Arc15; do not rename it or rewrite the retained accepted branch. W=R/.worktrees/planning, branch planning; P=W/project01-mvp; D=P/arc07-live-interface/slice06-terminal-completion. Confirm current assignment/hash/issuance commit and branch before editing. Drift/concurrent changes require reconciliation, not overwrite.

Deliver a usable local candidate: full current grammar completion, owned refreshed snapshots, editing/bounded history/live-watch UX with README and real tests. Main is the intended later integration destination; no main mutation/merge/push/PR/release/native endpoint/research branch merge/memory edits/external messages. Protect mainbcb56c5, acceptedS9b593c2, isolatedI7f0ab22 and W's sole original untracked `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/`: do not read/edit/stage/remove/normalize it. No future08/09/03/04 implementation or plan packet. No new dependency/library choice, experiment or unbounded investigation; routine source-guided implementation diagnosis/tests are authorized.

You solely own X/source/index plus D/slice-plan.md intake/execution notes, D/ledger.md proposed evidence, D/closing-report.md and NEW D/artifacts/cc-initial/ while running. CDC/root freeze W writes and unstable-source review until stable clean handback. Do not edit parent plans/AGENTS/current-status, CDC verification/retrospective or any historical record. On completion commit source first, then named execution evidence, report clean tracked/index states and explicitly release ownership. No substantive repair by reviewer is implied.

## Required reading and prospective intake

Installed K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/collaboration-framework; U=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines. These are actual accessible paths, not workspace-relative source. Required text is current issuance state unless pinned otherwise. This bounded manifest excludes unrelated historical megadoc bodies; a historical receipt is reference-only unless named below. Before dependent edits load every required extent, recover clipped output in contiguous small chunks, record source/visible ranges/gaps and a source-cited contract readback in D/slice-plan.md. Hash/grep/existence does not prove reading. Record dataset/query outputs separately; no sampling substitutes for their selected population. Resolve missing/conflicting inputs before affected work, otherwise proceed without new permission. Reload on context recovery.

| Order | Exact input | Scope and purpose |
| --- | --- | --- |
|1| K/SKILL.md | Required-full framework3.0.1; then PM guides/README.md required-full BEFORE planning directories; applicable required routes below |
|2| K/knowledge/engineering-methods/guides/01-engineering-methodology.md | Required-section Notes for Codex through Two-Contributor Workflow; complete Autonomous Mode through Workflow Selection and Transitions; preserve authority/independence/ownership |
|3| K/knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md | Required-section Required reading and CC intake through Review evidence at the right strength; pre-edit intake/readback contract |
|4| K/knowledge/project-management/guides/02-canonical-planning-worktree.md;03-planning-top-down.md | Required-section Existing records and supporting evidence; per-slice documents/artifact home; Slice iteration filenames/preservation; Issuing and executing an iteration. Load before evidence/commit/return |
|5| K/knowledge/work-verification/ENTRYPOINT.md;guides/01-ledger-discipline.md;02-evidence-strength.md;03-row-closure.md;05-independent-verification.md | Required-full ledger/proposed versus accepted/retention/return. K/knowledge/testing/guides/01-testing-discipline.md and03-validation-gates.md required-full |
|6| W/AGENTS.md | Required-section current Nov25 authority through next historical heading; CC implementation prompt authoring and Delivery-focused planning to EOF. Current authority supersedes dated old cutoffs only for06 |
|7| W/status/project01-mvp.md;P/project-plan.md | Required-section current Nov25 opening status; project metadata and Current amendment and bounded Autonomous authorization; retained Delivery roadmap and specific prerequisites/Working rules for remaining delivery; Version3.91. Earlier historical authority reference-only |
|8| P/arc07-live-interface/arc-plan.md;ledger.md | Required-section current header; Practical delivery constraints retained scope (entire section); Version3.16 and Graphical Scope outlines; arc ledger required-full for retained composition ownership. P/cdc-directive14.md D5 required-section with explicit Reedline/Arc15 supersession |
|9| This cc-prompt.md;D/slice-plan.md;D/ledger.md | Required-full current open set, prospective CDC readback, all8TC; before source edits |
|10| P/arc15-interactive-runtime-foundations/closing-report.md | Required-full accepted production contracts/qualification/source-date retained gates. Its historical STOP is superseded only by Nov25 authority. Signed cdc-verification.md sections Explicitly retained independent evidence and final Supported bounds paragraph required-section; other receipt payloads reference-only unless retention needs them |
|11| U/SKILL.md | Required-full Rust2.0.0. Load anti-patterns first: guides/11-anti-patterns.md AP01–10,AP33–34 and full summary/critical reminders; guides/04-ownership-borrowing.md OB06–08;07-concurrency-async.md CA04–05;14-cli-tools/04-output-and-ux.md CLI27–28 required-sections. Domain guidance applies to this private example without imposing a new async runtime/error framework |
|12| X source at bcb56c5 | Required-section complete symbols in source reconnaissance/recipe below and their construction/call sites/tests; required-data enumerate ALL DataMessage::Snapshot patterns/literals/handshakes and all command match arms, report selected files/symbols and update coverage. Read exact needed method bodies; a grep alone is not semantic reading |
|13| Published local /Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/reedline-0.52.1/src/completion/base.rs;history/file_backed.rs | Required-section Span/Suggestion/Completer/CompletionResult definitions, FileBackedHistory new/save; verify byte-span and in-memory bound from consumed pinned release before wiring |
|14| K/knowledge/project-management/guides/04-closing-slices.md | Conditional required-full before writing closing-report; actual closure/bubble-up contract. Existing original canonical/trace/shutdown scripts required-full before altering/running affected portions; no need to reread their historical raw logs |

## Source reconnaissance and applied guidance

At Xbcb, editor.rs1–82 has `CompletionSnapshot{generation,commands,modules,parameters,truncated}` and LiveCompleter: root verbs, remove/get/set modules and dotted parameter strings; all other contexts wrongly fall back to verbs. control.rs1009–1110 constructs bounded32module/64parameter snapshots and fits serialized16384 bytes; run_supervised414–446 republishes after each successful command. editor.rs1475–1495 applies newest generation from a latest slot, run_tty1587–1725 supplies real Tab menu, Emacs bindings, FileBackedHistory::new(1000), callback/watch/ACK lifecycle. protocol.rs DataMessage::Snapshot is the private owned wire. supervisor snapshot class already coalesces safely including immutable partially written frames. Reuse these, not a parallel owner or request-to-rack completer.

control.rs handle_input_with_watch_typed is the authoritative current grammar; parse_pair/set/patch/unpatch, handle_label, handle_note/note_id_tail, parse_find/scope_select define actual arguments. Oxurack::snapshot_patch gives loaded modules/parameter names, ::cables current logical routes/occurrence, ::notes includes tombstones. Current `rack-live.rs` installs ONLY ClockModule/LfoModule/TuringMachineModule/MidiOutModule; their existing Module::port_schema supplies ports/direction/kind without graph feature or new facade API. Use loaded module KIND to select one of these four static schemas; unknown kinds must mark omitted/truncated, never fabricate generic plugin discovery. Dots in names are exact data, not delimiters. Accepted scope.rs/workbench stay unchanged.

Guidance applied: OB06–08 SHOULD deliberately clone owned presentation data across process/thread boundaries; CA04 MUST short local snapshot lock, released before formatting/completion/menu; CA05 CONSIDER handle poisoned advisory cache explicitly (empty bounded completion, no rack panic, do not recover broken core state). AP02/AP09/AP33 AVOID use borrowed string/slice helpers, fallible UTF-8 validation, truthful omissions/errors. AP08 AVOID rebuild after command transitions rather than sample hot loop; no per-keystroke rack/serialization. CLI27 MUST all UI remains editor stderr, strict MIDI stdout. CLI28 CONSIDER keep accepted renderer paint/write acknowledgment rather than ad hoc eprintln/flush.

## Binding behavior and recommended recipe

1. **Owned snapshot model.** Recommended add private `rack_live/completion.rs` for serializable owned row types/pure completion grammar, declared in rack-live.rs under compatible cfg. Put a `CompletionSnapshot` in the private protocol or import it there; `DataMessage::Snapshot { snapshot }` is a clean replacement. Shape sketch, NOT compiled drop-in:

```text
Snapshot { generation:u64, commands:Vec<String>, modules:Vec<ModuleRow>,
           cables:Vec<RouteRow>, notes:Vec<NoteRow>, truncated:bool }
ModuleRow { name:String, parameters:Vec<String>, inputs:Vec<String>,
            outputs:Vec<String>, scope_ports:Vec<String> }
RouteRow { source_module:String,source_port:String,target_module:String,
           target_port:String,occurrence:usize }
NoteRow { id:u64, active:bool }
```

All names and IDs come from actual current loaded state; note history gets tombstones, edit/delete only active IDs. Preserve independent exact names (no `module.parameter` split). Port rows use current four installed static schemas; scope_ports only accepted scalar/Bipolar/Gate/Raw types, never held Midi. For cable completion, route context must select existing matching occurrences, not arbitrary IDs. No public facade/patch/engine API change. `snapshot_patch` absent means empty current membership/note/routes and truthful advisory status, not stale prior data. Reuse success refresh and generation/latest-slot ordering including unload/restart/load; read-only queries may continue refreshing as today.

Keep finite limits: <=32modules, <=128 entries per module member category, <=64cables/64notes/64suggestions, tokens<=128Unicode scalars, serialized snapshot<=16384bytes. Omit overlong/unrepresentable whitespace-token names with `truncated=true`; names with dots and valid non-ASCII are supported. Whole rows/budget trimming deterministic; drop dependent routes if a module is omitted, never slice strings mid-codepoint. Trim optional rows/member entries then module rows as needed, preserving commands whenever possible. Attach a clear truncation description to returned suggestions; README says use status/cables/note list for omitted state. Tests force serialized overbudget, truncation and no dangling routes. This is a bounded advisory cache, not exhaustive history. Preserve all existing IPC frame/publication limits. Private UI protocol may bump2→3 for changed snapshot shape; update actual eight controlled handshake literals ONLY as necessary, keeping every assertion. Trace protocol unchanged.

2. **Grammar-aware completion.** Pure helper `suggestions(snapshot:&Snapshot,line:&str,pos:usize)->Vec<Suggestion>` or equivalent; snapshot cloned under short editor-local lock first. Match case-sensitive actual parser tokens. Compute byte spans from checked char boundaries, replace the complete enclosing token (including right-of-cursor fragment), preserve other arguments/suffix. Prefix-match/deduplicate/deterministically sort results, cap64. Invalid cursor offsets return empty without panic. Completion never submits or changes generation/sample/rack state. No fallback root verbs in a raw path/value/unknown context. Table is binding:

| Context | Candidate source |
| --- | --- |
| root/partial verb | all23 existing verbs, exact help grammar |
| remove/get/set first argument | current modules |
| get/set parameter after exact module | that module's actual parameter names |
| watch first arg | on/off |
| find first arg | any/all |
| label first/target-kind/field | get/set/clear; rack/module/cable; display_name/description/tags/notes in correct position |
| label module NAME | current exact module names; then fields |
| patch/unpatch and label cable | source modules with outputs, source output ports, target modules with inputs, target input ports; unpatch/label occurrence from matching actual route |
| note first arg | list/add/edit/delete/history |
| note edit/delete ID | active IDs; history ID includes tombstones; list/add raw payload no irrelevant IDs |
| scope-select first argument | complete one-selector RON list templates for each current scalar selector, e.g. `[("lfo_main", "bipolar_out")]`; use RON serializer for escaping. Preserve manual multi-selector RON editing; do not guess arbitrary RON AST interiors |
| raw PATH, parameter VALUE, RON payload/transform/tags/note text/author, completed no-arg command or unknown grammar | no candidates; normal editing remains |

Directional suggestions do not promise type/cycle-valid topology; existing command validator remains authority and must reject invalid selected routes unchanged. Scope template completion replaces only the current argument span, never changes capture until Enter. Multi-selector editing remains current grammar, not a new quoting language. No filesystem/enum/free-value completion requirement is invented.

Representative spine: after `label set cable clock_main pu<Tab>` choose pulse, then tm_main/cl<Tab> choose clock, then actual occurrence0, then tags and manual RON. `note history <Tab>` includes deleted1; `note edit <Tab>` excludes it. `get dotted.name inv<Tab>` chooses inversion_probability using structured exact name, without truncating to dotted. `set tm_main inversion_proba|bility 0.5` completion replaces whole parameter and leaves literal ` 0.5` intact. Work these real paths before scaling the grammar matrix.

3. **Editor/history integration.** Adapt LiveCompleter and TtyCallback newest-snapshot install; leave parent outcomes/credits/painter callbacks/watch/health/trace/shutdown untouched. Existing Emacs Left/Right/Backspace and Up/Down history should be reused and proved. Name the1000 history capacity constant/helper so a focused test feeds1001 distinct entries to the SAME configured history construction and shows oldest evicted/newest retained/no file; no new persistence/configuration. No process-wide redirect, direct parent stderr after editor starts, shared rack lock, detached raw worker or new worker. Keep full-session CtrlC and current EOF/quit semantics.

4. **Real entrypoint proof and README.** Add narrowly scoped completion_regression.py using existing PTY/foreground-host conventions and strict trace predicate, covering missing actual06 cases. Existing helpers may be imported; do not build a general verifier platform or production instrumentation. Use real Tab/menu selection and Enter plus actual resulting getter/state/reply assertions. Merely seeing candidates or calling helper counters is insufficient. README explains keys, contextual examples, history bound/nonpersistence, truncation, raw values/paths/RON, watch coexistence and truthful candidate/platform limits; execute the literal documented sequence. Preserve existing regular-file MIDI trace recipe and current text Scope; no plotting in06.

## Discriminating checks and final gates

Pure matrix exercises EVERY table context and negative raw/unknown context, exact expected values/spans/applied-line results, wrong direction/module/note status/route-occurrence exclusions, whitespace/trailing args/non-ASCII/dotted names, invalidUTF8cursor and overbudget snapshots. Source tests construct actual racks/commands, add/delete note1/addnote2, duplicate/remove cable occurrences, remove lfo, unload/load/restart and inspect freshly rebuilt owned snapshots. No invented public accessor solely for a test. Snapshot partial-write/coalescing/protocol tests stay green.

Actual PTY sequence must prove:

- root `sta<Tab>` selected/Enter produces status; module/parameter `set tm_m<Tab> inversion_p<Tab> 0.5` selected/Enter then real get=.5;
- directional source/target port and occurrence completion through actual patch/unpatch/label route and resulting cables/label getter; command rejection still continues;
- note add1→delete1→add2 refresh: history completion accepts1, edit/delete exclude1 and complete2, real selected note command yields expected history/text. Include remove module and unload/load/restart visibility via actual post-refresh menus (old names absent, current names present) and selected command result; no test-only snapshot RPC;
- Scope single-template selected/Enter then real scope reports exact selector; preserve manual multi-selector functionality through pipe existing tests;
- cursor moved into parameter, Tab replaces correct token without duplicating suffix, Left/Right/Backspace actually repair a typo, Up recalls and edits a prior command, Down returns current draft; execute/get exact final values;
- while play/watch are on, hold partial `sta`, observe actual current watch event with partial line repainted and increasing completed_samples, open/choose completion, prove Tab alone caused no command/mutation before Enter, then submit and observe one protected response. Existing sample300 deterministic fixture may be reused and clearly qualified, no new production hook;
- strict stdout is fullmatched MIDI trace with nonempty data during play, pipe line protocol unchanged, quit/EOF/CtrlC ordinary cleanup/reap/fulltermios preserved. External watchdog kill is failure; no native endpoint.

Freeze code/harness before FINAL gates. Record every failed/setup/restricted/retry command with actual source state, exit and logs in the allowed artifacts. Independent review reruns relevant evidence, not your conclusions. Commands from X:

```sh
cargo test --locked -p oxurack --all-targets
cargo test --locked -p oxurack --all-targets --no-default-features
cargo test --locked -p oxurack --doc
cargo test --locked -p oxurack --doc --no-default-features
make lint
cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps
cargo build --locked -p oxurack --example rack-live --no-default-features
cargo build --locked -p oxurack --example turing-machine-midi --no-default-features
cargo build --locked -p oxurack --example turing-machine-midi
cargo build --locked -p oxurack --example rack-live
python3 crates/oxurack/examples/rack_live/completion_regression.py
python3 crates/oxurack/examples/rack_live/pty_regression.py
python3 crates/oxurack/examples/rack_live/trace_regression.py
python3 crates/oxurack/examples/rack_live/shutdown_regression.py
```

Build default rack-live immediately before each complete script to establish binary substrate if intervening builds change it; serialize builds/mutations/runs. Use PYTHONDONTWRITEBYTECODE=1. Set receipt directories only to your owned artifacts/temp; preserve original outputs. Known restricted CoreMIDI/socket denials may need exact authorized require_escalated host retry; preserve both attempts and never select a device. Existing block0.1.6 future-incompat/no-default warning and one prior trace EOF assertion failure plus passing retries/cause-unassigned remain qualified, not silently fixed/suppressed. `make check` pulls dependency freshness/network install; not commissioned. Broad unchanged core479/graph69/fullhost1129/0/3 at0a6ec83/Nov4 may retain original independent proof with exact diff of all consumed library/module/RT/dependency/fixture inputs; otherwise rerun affected checks. All newly changed example/feature/music/process gates above are fresh; no coverage percentage/hardwareP99/Windows claim.

## Mutation allowlist, commits and return

Source allowlist: README.md; crates/oxurack/examples/rack-live.rs; rack_live/{completion.rs,control.rs,editor.rs,protocol.rs,supervisor.rs,completion_regression.py,pty_regression.py,shutdown_regression.py}. Only necessary snapshot literals/private-handshake updates in existing fixtures, no unrelated runtime refactor or weaker assertions. trace.rs/trace_regression.py, core/facade/modules/RT/manifests/lock/patch fixtures remain unchanged. If an unlisted necessary file appears, describe exact reason to CDC before mutation. No broad formatting churn. Use `git diff --check` on authored source/narrative, preserve raw ANSI/trailing bytes verbatim and qualify them separately.

Commit source with `git commit --only -- <EXPLICIT actual changed allowlisted paths>` on codex/arc07-terminal-completion, never git add -A/dot. Commit W only exact D/slice-plan.md,D/ledger.md,D/closing-report.md and explicitly enumerated new CC artifact files, protecting unknown/index state. A source commit before independent review is proposed-done. Keep actual failed attempts and prior issued assignments; any correction needs a new CDC-authored numbered prompt, not edits to this issued text.

Return prompt path/hash/issuance ref, exact source/planning commits, complete changed path lists, clean status/index and ownership release, intake/readback reference, all8TC per-row proposed dispositions with actual gate/log pointers and counts, self-review/deviations/blockers/limits, artifact inventory and Bubble-up to arc scope diff. Closing report remains CC-authored cutoff; do not pre-sign independent acceptance. CDC alone independently decides acceptance and then retrospective/bubble-up. STOP when handed back; no successor auto-start.
