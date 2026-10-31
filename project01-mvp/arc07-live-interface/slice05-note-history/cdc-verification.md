# CDC independent review — Slice05

**Current: accepted2026-10-31, all8NHdone at9b593c218f4d03af252ec86216149f365d056e4c;1/5 corrections.** Initial review/failures below remain historical; final disposition is the correction01 section.

2026-10-31. Author/verifier: /root/cdc_slice02, requested gpt-6.1-sol/high, actual backend beyond tool configuration unknown. Implementer /root/cdc_slice02/arc07_slice05_cc requested gpt-6-luna/high. Two Contributors/Autonomous; parent /root is transport. CDC wrote no product repairs. Reviewed immutable initial prompt898dd95/SHA49cce7921133823f37995d79b4cf2408a09a4c006d052c90724f9350055a2b9f against stable clean candidatea836cd80ee7448b1f0177fa022d0aa8fd0934750, CC planningb0704869a6ebf9962a84589b2eb2cc160b5cc95b.

## Initial review — superseded by correction01 acceptance below

**Changes required: NH-07 independently done; NH-01–06/NH-08 open.** Source behavior inspected/exercised so far is coherent; no runtime defect demonstrated. Missing assigned permanent public-route checks and API/user documentation prevent full acceptance. Initial native gates pass with the honest restricted-run caveats below. Correction01 supplies only already-issued proof/docs, no runtime redesign or new investigation;0/5 corrections executed at issuance,1/5 when CC executes it.

## Actual inspection and reproduced evidence

Read complete new core notes.rs1–939 and facade notes.rs1–166, all17 changed-path diffs against95d5085, entire CC return/ledger and execution/intake append. Inspected relevant current loader/candidate/command/private test access, handle and MIDI/Scope APIs. Bevy0.18.1 installed primary source confirms Messages::get_cursor_current and MessageCursor::read for independent non-draining typed readers. No unstable source inspection during CC ownership; the earlier test-path reconciliation used pinned95d Git objects only.

The implementation has one private Legacy/Journal store, explicit mixed/version validation before application, clone-before-commit writes, checked counters, source-owned receipts, single live PatchVersion and current facade/CLI wiring. The approved observations.rs exception preserves original21 payload/order assertions and adds exactlyone legacy NoteLoaded, giving22; label_count13 unchanged. No engine/RT/RNG/dependency/lock/fixture production changes.

Actual independent commands from S at a836cd8, sequential Cargo execution, logs `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-note-cdc-review-24s3k_2f/` (results.json records argv/exits/elapsed/source;00–10.log):

- `cargo test --locked -p oxurack-core --all-features`:458unit+5integration+9seeded+2doctests=474passed.
- `cargo test --locked -p oxurack-graph`:68unit+1integration=69passed; zero doctests reported separately.
- `cargo test --locked -p oxurack --all-targets`:251passed across22summaries; no-default249 across22; lib71/69 respectively. Both include the real full200/1000/2000 continuing/fresh musical regression.
- Both locked example builds, `make lint`, exact core/graph/facade all-features/all-targets Clippy with-Dwarnings, warning-denying rustdoc and `git diff --check`: exit0.
- Restricted `make test`:exit2, RT145passed/5failed/3ignored, not CC's earlier146/4/3. Four failures were CoreMIDI initialization. Separate timing::tests::test_monotonic_clock_advances saw equal timestamps41/41. No cause inferred for the latter; no RT repair/inquiry commissioned.
- ONE actual unchanged `require_escalated` host `make test`:exit0;1122passed/0failed/3ignored across37summaries, RT150/0/3. `/tmp/arc07-slice05-cdc-host-make.log`. This is independent CURRENT-candidate evidence, unlike CC's pre-late-test host receipt, which stays at its actual earlier boundary.

Read actual failures and terminal summaries; zero-selected groups are not behavior proof. Existing no-default unused_mut and block0.1.6 future incompatibility remain visible. Host success is not a causal explanation of the restricted timing observation.

Actual CLI/public checks (same temporary root, literal script/stdin/stdout/stderr preserved):

- Extracted/executed the shipped README two-process block verbatim, then its fresh finite2000 playback. Exit0,15 MIDI rows, saved1.1/next4, multiline/named/empty/tombstone data retained. Current saved bytes SHA3007ba45d7dd221c7df5e625c19c64d944923ae302ccb470ffdec90ec76fb97f. Different whole-file hashes across saves are possible because existing parameter HashMaps serialize in unspecified order; do not claim whole-patch canonical byte identity.
- Real rack-live load of15 malformed journal variants: mixed fields, wrongversion, zero/duplicate/reverse IDs, next0/<=max, empty revisions, initial tombstone, zero/gapped/duplicate/huge revision, edit after deletion and blank author. Every case produced domain `invalid notes` rejection, no parse false-positive, no Core mutation receipts, and byte-identical complete minimal Patch snapshots (no unordered parameter maps) after every failed load. Valid baseline includes a tombstone; its history survived all failures. This supports runtime validation, not a claim that CC delivered the assigned regression matrix.
- Seven actual malformed/unknown CRUD/grammar commands produced seven recoverable errors, unchanged note wire/version, then one successful ID2 creation plus one compatibility LabelChanged, stdout empty, sample0. A first reviewer assertion of WHOLE before/after Patch byte equality failed due existing parameter-map ordering; the failure/diff is retained. Corrected the oracle, no product change, no claim of whole typed-Patch equality from that byte check. Complete typed state assertions remain assigned correction work.
- Current finite MIDI2000:15rows, SHAa92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe; LFO10000:78rows, SHA0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8. Exact binary/fixture/sample commands match initial prompt. `/tmp/arc07-slice05-cdc-{midi2000,lfo10000}.stdout/.stderr`.

No endpoint selected/connected, no musical witness inferred. No new durable supporting archive; closest canonical record plus existing/tmp logs suffice.

## Findings against the issued contract

1. **Required public regression coverage missing (NH01–05).** Core tests largely exercise private validate_config and a subset of cases; facade has one history/save test. No tests establish the promised full public malformed/version matrix, exact whole six-step histories/equal edit, typed CRUD dual-reader/owned cursor parity, queued/CoreCommand source ordering, tombstone load or note-specific restart/unload/candidate rollback. CC explicitly leaves those assigned checks to CDC in its return. Current CLI checks support runtime behavior; they do not erase the missing delivered regression obligations. Correction01 gives finite source-grounded scenarios.
2. **CLI promised failure-path regression is helper-only (NH06).** note_grammar test calls note_id_tail/ron parsers, not handle_input_with_watch's actual recovery path. CDC's current real CLI checks pass; add the specified permanent handler check without changing runtime.
3. **Required public docs missing (NH08).** Five core fallible note functions lack #Errors sections. Newly added CoreCommand/OwnedChange fields and named NoteError fields lack field documentation under the issued DC01/DC05 contract. Warning-denying rustdoc does not test this prose obligation.
4. **README second-process evidence mismatch (NH06).** Prose promises ID1's two revisions in the second process, whose commands only request list and history2. Add history1 there; ensure both executables are built for this standalone rehearsal, and document the D4-authorized RackMeta.notes/RackConfig struct-literal migration. No old-reader promise is changed; its unsafe-roundtrip warning already exists.

## Row walk / retention

| Row | Current disposition and evidence |
| --- | --- |
|NH01|open: runtime15-case load rejects as intended; required public programmatic/RON/apply regression matrix incomplete.|
|NH02|open: migration/save behavior exercised; explicit arbitrary-version/read-without-migration and failed-first-write public regression missing.|
|NH03|open: source/counter subset coherent; full fixed histories/equal-edit/replacement and public complete-state rollback not delivered.|
|NH04|open: new exact legacy-load record supported; CRUD dual typed readers/independent cursors/queued source/tombstone-load proof missing.|
|NH05|open: version source/snapshot/freshsave supported; note-specific lifecycle/failed-candidate state and admission matrix missing.|
|NH06|open: actual CLI/literal rehearsal works; permanent actual-handler failure test and second-process history request/docs incomplete.|
|NH07|done,reproduced a836cd8/2026-10-31: both facade feature suites execute full retained200+1000/2000 comparisons; manually constructed expected1.1 journal, nonempty MIDI/Scope and unchanged negative preserved. All musical engine inputs/code unchanged.|
|NH08|open: native/current strict gates independently green; required docs and remaining regression delivery/return await correction.|

Retain NH07 and current native/runtime checks only after inspecting correction delta. A test/doc-only repair can retain a836cd8's production/native/finite/actual CLI behavior at this source/date when dependencies/code/conditions are unchanged; new/changed tests, docs and runbook need fresh checks. No silent gate waiver: correction prompt binds exact fresh versus retained set. Historical Arc14 and Arc07/02 evidence retains original pins/dates; do not relabel it current.

## Provenance and bubble-up

CC report's use of parent95d means two-commit review BASELINE. Actual a836cd8 immediate parent is fd871c688d484b6616519ed036cefe1448fd5125; fd871c6's parent95d5085. CC ledger phrase 'stdout diagnostic-only' is imprecise: independently observed note replies on stderr and empty stdout while paused; finite stdout contains MIDI only. Preserve original return and this clarification, not another source repair for historical wording.

CDC source95d→a83617paths reviewed, planning owns only this review/current status/prompt; maincd3119c protected, W original audit remains untracked/read-only. Both Arc07/project open rows stay open. No architecture change/new inquiry or successor implementation; completion/controller/transport scope remains. After bounded01 review/eligible05 closure, stop at the separately unbudgeted06 PTY gate.

## Correction01 independent acceptance —2026-10-31

Same CDC /root/cdc_slice02, requestedSol/high; actual backend beyond configuration unknown. CC requestedLuna/high, no substitute contributor. Reviewed immutable [correction01](cc-prompt-iteration01.md), issuance2aa4e567/SHA6888d86bd5ac03a17e1bd78bd035ea87527427fc2f4be08e889dd0bacb695f54, against clean source9b593c218f4d03af252ec86216149f365d056e4c (parenta836cd80). CC execution return2a1687cc, then report-only completiond30c2f41. CDC wrote no product/test repairs. All8 rows now **done**;1/5 corrections executed, no deferrals/no-ops or denominator change.

Read the complete six-path diff: README, core notes/event/observation, facade notes and actual rack-live handler tests. Outside cfg(test), changes are doc comments and formatting only. A mechanical prefix comparison initially rejected four optional rustfmt trailing commas; inspected each difference and corrected that structural comparison's normalization. This was a reviewer-check limitation, not a runtime mismatch. No dependency, engine, RNG, fixture, MIDI buffer or lifecycle production edit occurred. The newly delivered public-boundary tests cover the original gaps; unchanged shared envelope/handle-invalidation mechanics remain exercised by the existing full integration suites rather than duplicated in another verifier.

### Fresh independent reproduction at final source

Sequential commands from S, after all source edits, all exit0. Logs and exact argv/exit/elapsed/source: `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-note-cdc-correction01-za7k14vi/`, results.json, populations.json and00–09.log.

- `cargo test --locked -p oxurack-core --all-features`:463unit+5integration+9seeded+2doc=479passed;4summaries.
- `cargo test --locked -p oxurack-graph`:68unit+1integration=69passed;3summaries including zero doctests.
- `cargo test --locked -p oxurack --all-targets`:254passed/22summaries, lib73. Same command with `--no-default-features`:252passed/22summaries, lib71. Real note/CLI/lifecycle and full200/1000/2000 musical tests run in these populations, not zero-selected filters.
- Both `cargo build --locked -p oxurack --examples` variants, `make lint`, `cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings`, `RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps`, and `git diff --check`:0. Existing block0.1.6 future-incompatibility and no-default cables.rs unused_mut remain visible.
- Extracted and executed the entire shipped README note block literally, including build, two fresh rack-live processes and fresh finite2000. All exit0; second process shows ID1's original plus Duncan multiline revision, ID2's Marjorie tombstone, ID3 anonymous empty text, schema1.1/next4/sample0. Saved current file `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/tmp.Ho9Est7vh0/notes.ron`, actual SHA90e6135f43f71ed17d12c83319286a7c88d456758e64dad2a80f4e269db3894f. MIDI stdout15rows/SHAa92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe; Scope2000signals/15generated/0sent/2015retained/0overwritten. literal-runbook.sh/stdout/stderr/root/results retained in the temporary log root above. No endpoint selected or musical witness inferred.
- Additional actual public CLI schema1.1 WITHOUT journal: virtual reads and saves succeed, add/edit/delete each return UnsupportedMigration, complete minimal Patch before/after save bytes identical and no journal introduced. legacy-1.1 stdin/stdout/stderr and before/after RON in the same root. This supplements the permanent arbitrary-version regression at the representation/version boundary; no new codec inquiry or product edit.

### Final row walk

| Row | Independent disposition |
| --- | --- |
|NH01|done: real public RON roundtrip→validate→apply positive plus15 domain-invalid candidates; sentinel notes/version/handle and typed load records unchanged. Checked IDs/revisions, Someempty/None and author distinctions, schema/mixed rejection reviewed.|
|NH02|done: permanent duplicate/empty/absent/custom-version legacy cases, virtual non-migrating reads and failed-first-write preservation; actual1.1-no-journal rejection/save check; fresh process retains migrated1.1 histories/counter. Legacy wire omission and old-reader data-loss limit documented.|
|NH03|done: full literal six-step history/equal edit and exact next7/new IDs5–6; public-loaded nextMAX add/replacement atomic rejection, existing deletion and empty replacement behavior. Existing unknown/deleted/author precedence tests retained and rerun.|
|NH04|done: two independent typed CRUD/Label/Loaded readers; independently paged owned cursors, direct/CoreCommand/queued provenance, failure consumes no ID/receipt; actual active/tombstone-only load ordering and label_count. Prior22record load oracle retains all original21 assertions.|
|NH05|done: actual running/pending/drained candidate admission errors, complete typed Patch/PatchInfo/lifetime/notes/cables/Scope/bound knob rollback; exact MIDI vector retained through designated owner drain versus matched control. Restart/reset/removal/unload/reload preserve journal/version; full lifecycle integrations retain shared handle/cleanup contracts.|
|NH06|done: actual handler seven failures→successful empty noteID2 and exact receipt pair; list/history/status recovery; complete shipped fresh-process rehearsal and precise source/wire compatibility guidance.|
|NH07|done: original independent acceptancea836cd8 retained; both current feature suites again run full200pre/1000continuation/2000fresh music/Scope/reference/negative comparisons. No engine/RNG change.|
|NH08|done: final current affected matrix/strict public docs/diff allgreen, CC return/row walk complete; prior workspace host evidence retained at actual pin/date with explicit applicability below.|

### Retention, errata and verified bubble-up

Retain CDC a836cd8/2026-10-31 full host1122/0/3 (RT150/0/3), restrictedRT145/5/3 including fourCoreMIDI failures and separate equal41/41 timing assertion. The latter has no established cause. Earlier CC146/4/3 and pre-late-test host150/0/3 remain historical at their original boundaries. The correction changes only tests/docs; no production/dependency/input change invalidates that broader evidence, while every affected package/feature/build/lint/doc/runbook gate was freshly reproduced on9b593c2. No broad make/host rerun or gate waiver was needed. CC's final test alias followed some CC facade/build receipts; CDC's matrix above is entirely after that alias. Do not relabel retained architecture/RT proof current.

The immutable recipe wrongly attributed SilenceBatch::events to MidiOutputBuffer. CC exposed this; pinned source confirmed it; CDC prospectively authorized the same-path test-only control/drain oracle before repair. It compares nonempty complete event vectors at the designated owner drain, with intermediate pending/fault checks and no early subject drain. This is an author error, not a product bug or extra iteration. CC return's final 'Arc06/PTY' wording means **Arc07/Slice06**; scope/authority is unchanged. Its six-file inventory is the correction delta; the initial17-file delivery remains enumerated above/in the original return. These clarifications preserve original wording rather than manufacturing another repair for history.

Verified [CC per-row walk/inventory/bubble-up](closing-report.md) against actual source and retained inputs: Slice05 delivers directive14D4's usable persistent note history through the real rack session, all8 rows accounted for. No scope/drop/deferred behavior or new structural arc dependency found; history and stream API limitations are explicit. Supporting-artifact inventory is **none**: only canonical slice documents/issued prompts, product code and temporary command receipts; no new maintained supporting archive or protected audit modification. [Retrospective](cdc-retrospective.md) is separate from this acceptance.

Arc-plan/status now record accepted05; no resequencing/design change beyond the already authorized05→06→03→04 order. Both A07 composition rows and P01–06 remain open; prior acceptances/P07 retain original pins. Accepted source is clean/unintegrated on its existing branch, maincd3119c protected; main/source diverge2/19 (two main-only docs commits). No merge/push/PR/release/endpoint action. **Stop before06:** real Tab/edit/history/watch/redraw/terminal restoration needs separately agreed PTY budget before any probe or prompt/CC dispatch. No such budget is supplied by this closure.
