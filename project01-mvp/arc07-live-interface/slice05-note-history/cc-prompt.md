# CC implementation — Arc07/Slice05 persistent note history

Initial assignment2026-10-31. Execute this preserved prompt and return to CDC /root/cdc_slice02. All8 NH rows open,0/5 corrections executed. This is implementation, not a new inquiry. Make the existing rack-live instrument support individual notes with identity/authorship/history and honest compatible save/reload now.

## Authority, roots and ownership

Duncan's2026-10-31 continuation and completed Arc14 acceptance authorize immediate05. Two Contributors/Autonomous, framework3.0.1: CDC requested gpt-6.1-sol/high; you CC requested gpt-6-luna/high, fork_turns none. Actual backend beyond tool configuration unknown. No fallback/model substitution/CRC/extra agent. Parent /root is transport. Do not ask unchanged model/permission questions.

R=/Users/oubiwann/lab/oxur/oxurack; S=R/.worktrees/codex-oxurack-module-behavior-installation on codex/oxurack-module-behavior-installation, exact clean95d50851d07dd9cbcf0c2150c6dd03431db6a9ff. W=R/.worktrees/planning on planning; P=W/project01-mvp; D=P/arc07-live-interface/slice05-note-history. Maincd3119ca7ca3884d4a6705904cb1dc42f9d87bad protected, never switch/merge/push/PR/release/deploy or connect/list an endpoint. No external notification. Main integration is Duncan/explicitdelegate later, not a prerequisite to05.

At handoff you solely own S edits/index. W mutation permission is ONLY D/slice-plan.md execution append, D/ledger.md attested evidence and D/closing-report.md; no parent/header/issued-prompt mutation. CDC makes no W/source mutation during your interval. Revalidate roots/branch/HEAD/dirty/index before work. Protect W's untracked P/artifacts/turing-machine-deep-dive-2026-10-28/ originals; never edit/stage/delete. Unknown staged paths/concurrent changes: stop index mutation, report and protect. Local scoped commits authorized; explicit actual paths with git commit --only, no blanket add/stage. For new files add only exact owned paths first. Do not remove an index lock. If linked index write is denied, inspect index/lock and use only the authorized exact commit escalation, preserving denial/retry.

## Required reading and preflight

K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills. All paths below resolve here. Load completely in bounded contiguous chunks and inspect output; recover clipping BEFORE dependent edits. Hashes/existence/headings/another context's summary do not establish reading. Compaction is permitted: preserve source-cited state, revalidate and reload governing contracts prospectively. No no-compaction requirement.

| Order | Path/state | Required scope and reason |
| --- | --- | --- |
|1| W/AGENTS.md; this cc-prompt.md, D/slice-plan.md, D/ledger.md at issuance commit | Required-full; active authority, ownership, all8 rows and recipe |
|2| P/project-plan.md | Required-section Active continuation authorization2026-10-31 and Current directionv3.65 (complete section); current user authority/roadmap |
|3| P/arc07-live-interface/arc-plan.md | Required-section Practical delivery constraints, Arc14 closed/immediate05v3.2 and Completed bounded codecv3.3; approved result/limits/continuation |
|4| P/cdc-directive14.md | Required-section D4 complete; D1 including Producer/commit spine and load-notification ordering, D2 and D3 complete (existing lifecycle/session semantics are retained). D5 reference-only, no06 work |
|5| K/collaboration-framework/SKILL.md; K/engineering-methods/guides/01-engineering-methodology.md | First required-full; latter required-sections Notes for Codex, Roles/shared invariants, Two-Contributor Workflow, Autonomous Mode. Explicit approved contributor execution |
|6| K/project-management/guides/README.md | Required-full FIRST before PM detail; then02-canonical-planning-worktree.md required sections Existing records/supporting evidence, per-slice documents, verification records, iteration preservation;03-planning-top-down.md required sections implementation-ready assignment and issuing/executing iteration |
|7| K/engineering-methods/guides/07-implementation-prompt-authoring.md | Required-section Required reading/CC intake through review-evidence subsection; no false intake attestation |
|8| K/work-verification/SKILL.md and guides/01-ledger-discipline.md,02-evidence-strength.md; K/testing/guides/01-testing-discipline.md,03-validation-gates.md | Required-full; evidence/gate discipline. K/work-verification/guides/03-row-closure.md conditional before proposed close report |
|9| K/rust-guidelines/SKILL.md | Required-full entry; required-sections guides/11-anti-patterns.md AP01–10;03-error-handling.md EH-01;05-type-design.md TD03,05–07;02-api-design.md API-39;13-documentation.md DC01,05;14-cli-tools/04-output-and-ux.md CLI-27, complete named patterns |
|10| Stable S95d source locations in recipe below | Required-section exact named types/functions and necessary dependencies, inspect actual callers/tests before edit. Source recipe is synthesis, not permission to skip actual source. Relevant facade sections, not entire thousands-line lib/tests |

Record actual loaded extents/source and gaps plus concise source-cited contract readback in D/slice-plan.md execution notes BEFORE dependent edits. Explain Legacy versus Journal/version/mixed rejection, atomicity/full-list semantics, event order and actual native/music gates. Do not attest completed reads before tool output arrives. Missing/contradictory contracts block affected edits; coherent preflight permits implementation without another approval.

## Binding design

The following shapes are engineering specifications, NOT compiled drop-in code. Public names/signatures, wire fields and observable semantics bind. Private helper names/borrow layout are local discretion. Challenge a mistaken recipe before affected work; no silent public redesign.

### Types, wire and runtime truth

Add core src/notes.rs. Plain owned config/event records derive Debug,Clone,PartialEq,Eq,Serialize,Deserialize:

```rust
#[serde(transparent)] pub struct NoteId(pub u64); // also Copy,Ord,Hash; get()->u64
pub struct NoteRevision { pub revision:u64, pub author:Option<String>, pub text:Option<String> }
pub struct NoteRecord { pub id:NoteId, pub revisions:Vec<NoteRevision> }
pub struct NoteJournal { pub next_id:u64, pub notes:Vec<NoteRecord> }
```

NoteId is a typed plain lookup/config key, not an unforgeable capability. Zero/unknown lookups fail, zero stored IDs invalid. Transparent serde keeps numeric wire IDs. Do not omit None author/text or collapse None and empty string. Public wire records are untrusted passive inputs validated before use. Add RackConfig.note_journal:Option<NoteJournal>, serde(default,skip_serializing_if="Option::is_none"); retain notes:Vec<String> and existing omission exactly. No untagged enum. Example valid journal rack (inside Patch version:"1.1"):

```ron
rack: Some((notes: [], note_journal: Some((next_id: 3, notes: [
    (id: 1, revisions: [(revision: 1, author: None, text: Some("same")),
                      (revision: 2, author: Some("Duncan"), text: Some(""))]),
    (id: 2, revisions: [(revision: 1, author: None, text: Some("same")),
                      (revision: 2, author: None, text: None)]),
])))),
```

One canonical runtime `NoteStore` has private representation enum Legacy(Vec<String>) / Journal(NoteJournal); pub struct wrapper, Default emptyLegacy, Clone/Debug/PartialEq/Eq. Expose `NoteStore::legacy(Vec<String>)->Self`, `From<Vec<String>>`, `active_texts(&self)->Vec<String>`, and `wire_fields(&self)->(Vec<String>,Option<NoteJournal>)` returning the owned legacy-or-journal wire projection. The validated from-config factory may remain crate-private. RackMeta.notes becomes NoteStore (same field name); no second mutable Vec projection. Migration field/type change is D4-authorized; mechanically update existing caller/test literals with .into()/None/default while preserving their assertions. Additive RackConfig field is likewise documented source compatibility cost; no crate release operation.

Add core `PatchVersion` Resource with private String, Default"1.0", public `as_str()->&str`, Clone/Debug/PartialEq/Eq; crate-private construction/mutation. Initialize CorePlugin; apply_patch_to_world sets it from patch.version after validation. It is the SINGLE live version authority. Remove version from facade LoadedIdentity; its observation_info accepts current version argument. snapshot_patch, old/new lifetime metadata and patch_info use actual current world PatchVersion. Successful notes migration updates this resource to1.1. Ensure flush_staging/current metadata and SessionView refresh cannot show initial1.0 after migration, even when mutation entered via command/core helper. No cached identity field may silently disagree. Seed/BPM/origin behavior unchanged.

Validate notes at start of validate_patch before spawning/emitting: journal+nonempty legacy rejects; journal requires exact version1.1; notes strictly increasing unique nonzero IDs (gaps allowed), next_id nonzero and greater than max; every revisions list nonempty, consecutive1..N, first textSome, deletionNone only final, all Some authors contain a non-whitespace character. Empty textSome("") valid. Journal empty next1 valid. No-journal versions retain current permissive behavior. Validation applies to programmatic Patch as well as RON; serde success is not domain acceptance.

### APIs, migration and failures

Expose core and curated facade types/errors. Core free functions:

```rust
notes(world:&World)->Result<Vec<NoteRecord>,CoreError>; // all stored notes incl tombstones, owned
note_history(world:&World,id:NoteId)->Result<Vec<NoteRevision>,CoreError>;
add_note(world:&mut World,text:&str,author:Option<&str>,source:ChangeSource)->Result<NoteId,CoreError>;
edit_note(world:&mut World,id:NoteId,text:&str,author:Option<&str>,source:ChangeSource)->Result<(),CoreError>;
delete_note(world:&mut World,id:NoteId,author:Option<&str>,source:ChangeSource)->Result<(),CoreError>;
```

Curated facade exports NoteId,NoteRevision,NoteRecord,NoteJournal,NoteError; core also exposes NoteStore/PatchVersion for existing World consumers. Facade same names without world/source (`&self` reads, `&mut self` writes); direct mutations use DirectApi. Add CoreCommand::AddNote{text:String,author:Option<String>}, EditNote{id,text,author}, DeleteNote{id,author}; core dispatch and facade execute/queued paths use Command provenance, no duplicate flush/events. AddNote command returns existing unit result; identity is in receipt/list, direct API returns NoteId.

All require active PatchHandle; absent→CoreError::NoPatchLoaded. Reads return deterministic legacy virtual records ids1..N/rev1/anonymous, no migration/version/messages/time effect; history includes tombstones, unknown ID errors. On FIRST successful per-note mutation only, Legacy version1.0 imports every string in order including duplicates/empty as IDs1..N/rev1/anonymous, nextN+1. Legacy OTHER versions (including1.1 with no journal) return UnsupportedMigration unchanged. Imported records do not generate fake historical create/edit/load notifications during migration: publish only requested actual operation and final compatibility label. Their history is available immediately. Legacy normal load emits NoteLoaded per deterministic virtual record; journal load emits per actual stored record incl tombstones.

Add non_exhaustive NoteError deriving thiserror/Debug/Clone/PartialEq/Eq: InvalidAuthor, UnknownNote(NoteId), DeletedNote(NoteId), IdExhausted, RevisionExhausted(NoteId), UnsupportedMigration{version:String}, WrongJournalVersion{version:String}, MixedRepresentations, InvalidJournal{reason:String}. CoreError::Note(#[from]NoteError) for operation errors; PatchError::Notes(#[from]NoteError) for candidate validation. Preserve error chains/#Errors docs. Validation diagnostics identify offending ID/revision/reason. No panic/wrap for user data/counters. Explicit author Some whitespace-only rejects; otherwise preserve exact supplied bytes (no trimming/inference/time).

Deterministic mutation error precedence: active PatchHandle, explicit-author validation, version/migration eligibility, requested ID lookup/deleted check, then allocation/preparation. No failure commits the migration. Reads use active PatchHandle then ID lookup; full-list Legacy writes retain existing label validation and do not check migration eligibility. Prepare entire operation on cloned NoteStore plus proposed version and owned delta list BEFORE touching world/messages/staging. Check all ID and revision allocations using checked_add, then swap store/version ONCE, then emit. For valid journal next_id=u64::MAX, add must fail before mutation (cannot allocate representable successor). Existing deletions may still succeed. Revision append checked; no saturation. O(history+text) control-plane copy is acceptable, no per-sample note work, new threads or unsafe code.

Per-note edit of equal text still appends revision; delete appends textNone. Deleted IDs cannot edit/delete again and are never reused. Failed unknown/deleted/author/version/counter writes leave Legacy/Journals/version/messages/staging/sample/MIDI/Scope unchanged. On migration error do not partially import. Do not catch OOM/user-hook panics or promise crash-safe file replacement.

LabelValue::Notes stays Vec active-text projection, ordercreation/ID. In Legacy, whole-list writes retain prior successful-equal behavior/oneLabelChanged and do NOT migrate. In Journal, whole-list write is replacement: prepare anonymous tombstones for EVERY active old note, then anonymous rev1 NEW IDs for EVERY supplied string, even equal strings; retain prior histories. Deleted old notes untouched. Check entire batch including allocations BEFORE committing any tombstone. Emit deletions in ascendingID, creations in suppliedorder, then one LabelChanged even replacementempty→empty. Refactor set_label_value Notes branch to delegate to this shared operation and return; avoid its old generic emission duplicating receipts. Existing other labels untouched.

### Receipts, load and observation

Add typed Message structs and matching OwnedChange variants at actual producer:
NoteCreated{id,revision,source:ChangeSource}; NoteEdited/NoteDeleted{id,previous:NoteRevision,new:NoteRevision,source}; NoteLoaded{note:NoteRecord,source:PatchSource}. All payloads OWN strings/revisions; no Entity/world borrows. Register all four typed messages. NoteCreated is requested creation only; no synthetic creates for legacy import. On each write emit note receipt(s), then exactlyone existing rack LabelChanged(Notes){previous:Some(oldprojection),new:newprojection,source}; stage alongside each typed emission in identical order. Full typed buffers and independent facade cursors must agree without draining one another. Common batch/sample/lifetime marks unchanged.

Loader order preserves existing modules/cables/rack DisplayName→Description→Tags, then NoteLoaded per stored/virtual record inIDorder, then Notes LabelChanged only if active projection nonempty, then PatchLoaded last. Tombstone-only journal still gets NoteLoaded, no false nonempty label. label_count counts LabelChanged only, not note receipts. No historical edit replay. Candidate failure discards staging/no active publication; note ID validity must be checked before core world mutation. New messages extend core-only users without requiring ObservationStaging.

## Source recipe at95d5085

1. core src/notes.rs: implement plain wire records/private NoteStore/NoteError/PatchVersion, validation/projection/read helpers and pure prepare/commit/emission functions. Reuse bevy_ecs World/Resource/Message and existing thiserror/serde, no new dependency. Export via core lib.rs; register resource/messages next to RackMeta/LabelChanged in configure_core.
2. core patch.rs RackConfig(50), validate_patch(131), apply_patch_to_world(539), rack metadata840–936: add wire field/early validator, construct canonical store, version, load receipts and active projection. Existing RackConfig serialization helpers retain old legacy omission. Error.rs CoreError/PatchError wrap NoteError. Do not redesign patch engine or save I/O semantics.
3. core label.rs RackMeta89 and label_value225/set_label_value262–376: canonical NoteStore/projection/shared replacement delegation. event.rs CoreCommand45, typed label messages238 and dispatch351: new commands/messages/shared calls. observation.rs OwnedChange54: owned note variants. Mechanical literal migrations in current core tests preserve old behavior assertions.
4. facade new src/notes.rs: thin methods to core, single successful flush. commands.rs execute_command172: route three new variants with Command source, existing queue unchanged. persistence.rs LoadedIdentity13–48/snapshot295/rack_config350: one version resource, derive wire fields; retain Some(rack) for journal even when all notes deleted. lifecycle.rs commit190–245: old version from oldworld, new version from nextworld. observation.rs flush446/patch_info508: current version coherent. lib.rs module/curated exports. Snapshot validates resulting wire before return, restart reuses ordinary candidate path; do not rebuild on note write.
5. examples/rack_live/control.rs existing handle_input_with_watch437–790, word946, handle_label989, observation_source862: wire grammar below, refresh SessionView after note mutations, print/read only diagnostics. No async output owner/terminal dependency/completion work.
6. Permitted source files are exactly the recipe files above, new core/facade src/notes.rs, crates/oxurack/tests/turing_machine.rs for mechanical RackConfig literal adjustment, root README.md and docs/user-testing-workbench.md. Other paths require source-grounded CDC reconciliation first. No Cargo.toml/lock, engine, RT, fixtures, RNG or graph production changes. Tests in core notes/patch/label/event, facade notes/lifecycle/persistence/commands and existing rack-live integration. Existing RackMeta literals now .into(); RackConfig additions None/default. Update only affected docs/root README and docs/user-testing-workbench.md, maintain all current instrument/runbook content.

## Exact CLI and usable docs

Grammar consumes COMPLETE RON tail; extras/malformed tuples reject recoverably. IDs decimal nonzero u64; operations remain paused/running metadata-only:

```text
note list
note add ("motif with spaces\\nsecond line", Some("Duncan"))
note edit 1 ("", None)
note delete 1 Some("Marjorie")
note history 1
```

Add/edit parse (String,Option<String>); delete parses Option<String>. No implicit author/default OS identity. list/history take no extra args; list shows ALL stored notes incl tombstones using lastrevision, history everyrevision. Stable each-row diagnostics shape `note id=1 revision=2 deleted=false author=Some("Duncan") text=Some("...")`, escaped RustDebug strings/Options so embedded newline stays on one output line. Mutation success replies distinguish add/edit/delete; add can say `rack-live: note added; use note list for ID`, edit/delete includeID. Errors are `rack-live: note failed: ...` and subsequent commands still run. All note replies/history/watch/help to stderr/diagnostic writer, stdout MIDI trace only. New observation_source arms include note source. Help and root README must explain grammar, IDs/anonymous/empty/tombstones/replacement/version/old-reader risks and non-checkpoint semantics.

Use these verified executable shapes (not pre-executed new behavior): `target/debug/examples/rack-live --patch crates/oxurack/examples/patches/turing-machine-lfo.ron` for first process; `target/debug/examples/rack-live --patch "$NOTE_SESSION_DIR/notes.ron"` for second; `target/debug/examples/turing-machine-midi --patch "$NOTE_SESSION_DIR/notes.ron" --samples 2000 --scope-view --scope-port lfo_main.bipolar_out` for finite fresh playback. NOTE_SESSION_DIR is a fresh mktemp directory; quote paths. Ship and actually execute a concrete copy/paste note rehearsal using existing corrected turing-machine-lfo.ron: start rack-live fresh with no --output flag, label legacy strings, list, edit/add/delete/history, save to fresh chosen temporary path, quit, start SECOND rack-live process from saved file and verify exact history/IDs/version, then finite turing-machine-midi savedpatch2000sample playback. Existing README finite invocation supplies exact flags; inspect rather than invent flags on rack-live. Use unique paths and check actual save success/current bytes; preserve existing no-overwrite Scope CSV policy. No endpoint lookup/connection or musical witness inferred. Retain earlier corrected musical runbook intact.

## Falsifiable tests and mandatory evidence

| Rows | Exact public-path check and expected observation / rejected error |
| --- | --- |
|NH01/02| Legacy notes["same","same",""] atversion1.0: notes/history yieldsIDs1,2,3 rev1 anonymous without wire/version/messages change; serialize loaded/saved canonical legacy retains absentjournal,duplicate/empty/version. Empty/noRack legacy works. Arbitraryversionlegacy loads/saves; per-note add/edit/delete errors UnsupportedMigration unchanged. Core/currentRON paths both tested. |
|NH01| Validjournal throughdeserialize→validate→apply and facade candidate. Independently mutate: nonempty mixedfields, wrongversion, id0, duplicate, reversedIDs, next0/<=max, no revisions, first tombstone, revision0/gap/duplicate, post-deletion edit, whitespace author. Each same production validator rejects before mutation. Do not rely on temporary prototype validator. |
|NH03| Startlegacy["same","same",""]; editID2→"B" authorDuncan: journal1.1,next4, ID2rev2 whileID1distinct. add"C"anonymous→ID4,next5; deleteID1 Marjorie→rev2None; equal editID2"B"anonymous→rev3. Replace label Notes["B",""]: oldactive2,3,4 tombstoneappend, newIDs5,6 rev1anonymous,next7; oldID1tombstone unchanged. Assert FULL explicit histories/projection["B",""] and no reused/matched IDs. Failed author/unknown/deleted requests unchanged incl pre-migration state. |
|NH03/04| Validjournal ID1rev1,nextMAX. Wholelist replacement["new"] fails IdExhausted BEFORE oldID1 tombstone/message; add fails too, deleteID1 succeeds even thoughcounterMAX. Public snapshots/typed readers/cursors unchanged on failure. Checked revision arithmetic helper MAX boundary may be inline unit-tested without manufacturing a validMAX-length history; public malformedhuge revision rejected by validator. |
|NH04| Observe direct CRUD: exactly [NoteEdited,LabelChanged], etc; fullreplacement exactoldactive deletes thennewcreates thenoneLabelChanged; sourceDirectApi vsCommand across core dispatch/facade execute/queue. Two independent typed MessageReaders and two facade cursors see same payload/order; paginated limit1 splits batch correctly. Loadjournalincltombstone: NoteLoaded perrecord beforeactiveNotesLabel beforePatchLoaded; label_countactualLabels only; no fake edits. Failedcandidate publishesnone. |
|NH05| Aftermigration snapshot.version/patch_info/CLIstatus1.1; reset/removal do notlose notes; stopped/drained restart reconstructs histories/counter atsample0,newlifetime, correct oldunload/newmetadata. Freshload exacthistory incltombstones. Invalidcandidate leaves active notes/version/handles/cables/lifetime/Scope/MIDI and cursor unchanged; retain existing running/pending-MIDI rejection precedence. No note operation advances samples, drains MIDI, clears Scope or resets modules. |
|NH06| Actualhandle_input_with_watch parses named/anonymous/empty/multiline anddelete; malformedRON/extraargs/id0/overflow/whitespaceauthor errors thenvalid command succeeds. stdout contains only MIDI. Execute literal shipped rehearsal in TWO processes, parse current saved1.1/nextcounter/history; no stale tmpfiles/pass-by-prose. |
|NH07| EXTEND existing control.rs scope_and_save_leave_live_control_continuous_and_replay_matches_for_2000_samples (2539–2833), retain original200boundary+full1000continuation+2000fresh nonempty MIDI/Scope and unchangednegative. Afterexistinglegacy alpha/beta at200, CLI edit1("alpha revised\\nsecond",Some("Duncan")),add("",None)→3,delete2Some("Marjorie"); mirror directcontrol. Independently construct expectedPatch journal: id1alpha rev1None, rev2namednewtext; id2beta rev1None,rev2namedtombstone; id3rev1emptyanonymous,next4,version1.1. Keep q.375,clock90,LFO1,rewireAffine-.25 and all exact musical oracles/populations. Only expectednotes representation changes; never reduce nonempty/Scope/cleanup claims or substitute same-output helper oracle. |
|NH08| Below final-source gates plus scoped actual commits/intake/return. Historical independent evidence remains original revision/date, no fake fresh receipt. |

From S, AFTER last source/docs/test edit, serialize Cargo work and run:

- cargo test --locked -p oxurack-core --all-features
- cargo test --locked -p oxurack-graph
- cargo test --locked -p oxurack --all-targets; again with --no-default-features
- cargo build --locked -p oxurack --examples; again with --no-default-features
- make lint
- cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings
- RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps
- make test restricted first. Preserve actual RT146pass/4CoreMIDI-initfail/3ignored class if observed; then ONE unchanged already-authorized actual host-access require_escalated retry, not a second restricted command labeledhost. ExpectedhostRT150/0/3. If unavailable/rejected report actualreason, no suppression/productworkaround. Retain both attempts and actual final workspace populations. Existing block0.1.6 and no-default unused-mut warnings remain visible, do not broaden repair scope.
- git diff --check; actual changedpath/API/export/Markdownlink checks and per-row walk. Strict gates may sharebuildcache, never claim unrun test population.
- Run `target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-midi.ron --samples 2000` and same binary `--patch crates/oxurack/examples/patches/turing-machine-lfo.ron --samples 10000`; derive actual stdout hashes/rows. Do not copy oldhashes undernewrevision. No endpoint flags. No need rerun unrelated crossarchitecture probe; retain Arc14 algorithm evidence at original source/date because musical engine files unchanged.

## Applied guidance and return

EH-01 MUST/AP09 AVOID→typed author/migration/counter errors, no user panic. API-39 MUST→actual Patch/candidate validation beforecommit, entirebulk preflight. TD03 SHOULD→distinct NoteId; TD05 MUST/AP06 AVOID→private runtime representation, plain wire exception explicit. TD06/07 SHOULD→mutually exclusive Legacy/Journal, extensible NoteError/OwnedChange; public wirestruct literals intentionally constructible. AP02 AVOID→borrowtext/author, ownedreceipts. DC01/05 MUST→public docs/#Errors inclcompatibility and no-time/lifecycle promise. CLI27 MUST→metadata/history/watch diagnostics, MIDI-onlystdout. Control-plane O(history)copy justified; no hot-path allocation/newasync/traits/RNG changes.

Return stable committed source and planning hashes, exact changedpaths, real command argv/exits/counts/log locations including failures/retries and actualafter-last-edit chronology. Proposed-done evidence for all8NH rows, fullhistory/event/readback/selfreview, deviations and bubble-up. Do NOT mark rows independentlydone or create CDCverdict/retro. Append current assignment return/ownership release; preserve prompt. Commit only your actual allowed paths. No successor directory/06probe/mainmerge/push/endpoint/release. Stop source mutations at return; CDC independently reviews and owns W again.
