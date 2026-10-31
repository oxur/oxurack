# CC return — Arc07/Slice05 persistent note history

> Current CDC disposition2026-10-31: accepted all8NH at9b593c2,1/5 corrections; [signed review](cdc-verification.md), [retrospective](cdc-retrospective.md). CC returns below preserve their original dates/status and are not rewritten as independent acceptance.

Date: 2026-10-31. Disposition: source candidate returned for CDC review; proposed-done, not independently accepted. All eight NH rows remain open and no correction was executed.

## Candidate

Source worktree `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-oxurack-module-behavior-installation` is clean on `codex/oxurack-module-behavior-installation` at `a836cd80ee7448b1f0177fa022d0aa8fd0934750`, parent `95d50851d07dd9cbcf0c2150c6dd03431db6a9ff`. The two commits are `fd871c688d484b6616519ed036cefe1448fd5125` (`Add persistent rack note history`) and `a836cd80ee7448b1f0177fa022d0aa8fd0934750` (correct the literal RON `\\n` in the README rehearsal to an actual RON newline escape; exact two-process snippet reran successfully). Together they contain exactly these 17 paths:

- `README.md`
- `crates/oxurack-core/src/error.rs`
- `crates/oxurack-core/src/event.rs`
- `crates/oxurack-core/src/label.rs`
- `crates/oxurack-core/src/lib.rs`
- `crates/oxurack-core/src/notes.rs`
- `crates/oxurack-core/src/observation.rs`
- `crates/oxurack-core/src/patch.rs`
- `crates/oxurack/examples/rack_live/control.rs`
- `crates/oxurack/src/commands.rs`
- `crates/oxurack/src/lib.rs`
- `crates/oxurack/src/lifecycle.rs`
- `crates/oxurack/src/notes.rs`
- `crates/oxurack/src/observation.rs`
- `crates/oxurack/src/persistence.rs`
- `crates/oxurack/tests/observations.rs`
- `crates/oxurack/tests/turing_machine.rs`

The `observations.rs` change is the only bounded prompt path exception. Before editing, CDC authorized a test-only update because one required `NoteLoaded` staging record changed the existing event count for fixture `notes:["one"]`. The test retains its previous order/payload assertions, adds the exact virtual note record and `PatchSource::File` chronology before rack Notes, and advances the two-page and eviction-gap expectations by one record. No production change or historical evidence rewrite was included.

## Implementation and direct evidence

`NoteStore` is the canonical private Legacy/Journal runtime representation; legacy notes remain the wire `Vec<String>` and `LabelValue::Notes` projection. Optional schema-1.1 journals retain IDs, exact authors/text, revisions and tombstones. Candidate validation runs before world mutation, and a single `PatchVersion` resource feeds snapshot, status and lifecycle metadata. The core and facade expose reads/CRUD; command dispatch routes the same operations; journal full-list replacement preflights tombstones/fresh IDs. Owned typed note receipts are registered and staged at their producer, with load receipts before active Notes projection. Rack-live has list/add/edit/delete/history grammar, stable one-line diagnostics, status version output and recoverable parse errors. README carries grammar, compatibility limits and a copy/paste two-process rehearsal.

The facade test verifies duplicate/empty legacy virtual reads without migration, failed-write preservation, first successful 1.0→1.1 migration, authored/anonymous CRUD, snapshot/save/fresh reload of history and counter, and journal whole-list replacement with retained tombstones/new IDs. Core tests cover invalid author/unknown/deleted requests, journal validation diagnostics and ID exhaustion. The corrected `scope_and_save_leave_live_control_continuous_and_replay_matches_for_2000_samples` regression passes with note changes after sample200, 1000 live continuation, a fresh 2000-sample comparison, nonempty MIDI/Scope and unchanged negative control.

The literal live rehearsal at `/tmp/oxurack-note-final.RKObPz` used two fresh `rack-live` processes with no output endpoint. The first seeded legacy `alpha`/`beta`, listed, edited ID1 with Duncan and multiline text, added anonymous empty ID3, tombstoned ID2 with Marjorie, inspected history and saved. The second reloaded the file; list/history showed IDs1–3 and exact revisions, authors, empty text and deletion. Status showed `version=1.1`. The saved RON is 1.1 with `next_id:4`, SHA256 `0fbd330f8c913d4585622f9902461809f4b19b96e4a93c1e620299b651feb429`. Fresh `turing-machine-midi` playback ran 2000 samples, retained 2000 selected Scope signals and15 generated events, sent0.

The two requested current-run standalone MIDI receipts were also run with no endpoint: 2000-sample `turing-machine-midi.ron` produced15 output rows, SHA256 `a92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe`; 10000-sample `turing-machine-lfo.ron` produced78 rows, SHA256 `0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`. Raw output is in the same `/tmp` directory. These are current-run values, not copied historical evidence.

## Validation

After the last additive facade-test edit, the exact package/feature checks passed:

- `cargo test --locked -p oxurack-core --all-features`: 458 unit,5 integration,9 seeded and2 doctests passed.
- `cargo test --locked -p oxurack-graph`: 68 unit and1 integration passed.
- `cargo test --locked -p oxurack --all-targets`: all targets passed, including71 facade unit tests and the observations, lifecycle, persistence, musical and example tests.
- `cargo test --locked -p oxurack --all-targets --no-default-features`: all targets passed, including69 facade unit tests. The existing `unused_mut` warning in `crates/oxurack/src/cables.rs:414` remains.
- Both `cargo build --locked -p oxurack --examples` forms, with and without default features, passed.
- `cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings`, `make lint`, warning-denied rustdoc, and `git diff --check` passed.

The workspace gate pair was run once before the late additive facade test. Restricted `make test` exited2 with RT146 passed,4 failed,3 ignored. Its four failures were CoreMIDI initialization (`MIDI support could not be initialized`), preserved at `/tmp/arc07-slice05-make-test-restricted.log`. The single unchanged authorized host-access retry exited0 with RT150 passed,0 failed,3 ignored and all workspace tests/doc tests passed; log `/tmp/arc07-slice05-make-test-host-retry.log`. Per CDC direction, no second host retry was attempted. The new facade test then passed1/1 and every affected package/feature/build/lint/docs gate above was rerun. Thus the workspace RT host witness is real but temporally precedes that test-only addition; it is not described as after-last-edit evidence.

Warnings retained without unrelated repair: dependency `block v0.1.6` reports future incompatibility, and no-default tests report the existing unused `mut` noted above.

## CDC handoff

NH-01 through NH-08 remain **open**. CC attests the committed implementation and the cited command results as proposed-done evidence. In particular, CDC should independently examine the full malformed-journal and candidate-isolation matrix, typed NoteCreated/Edited/Deleted reader parity and cursor pagination, and note-specific lifecycle rollback. CDC owns stable-candidate reproduction, any verification verdict, row closure, closeout and retrospective. No main integration, push, PR, endpoint action, release or second inquiry was performed. Exact source and W planning worktrees are clean at their returned commits; CC releases S/index ownership and returns W/index ownership to CDC now.

## Correction01 CC return — 2026-10-31

Correction01 source candidate is clean at `9b593c218f4d03af252ec86216149f365d056e4c` on `codex/oxurack-module-behavior-installation`, parent `a836cd80ee7448b1f0177fa022d0aa8fd0934750`. It changes exactly the six listed files in the correction01 ledger section. Work is tests and documentation only: public API docs; typed and owned facade/load chronology assertions; lifecycle/candidate rollback with a complete MIDI-drain control; recoverable real rack-live commands; and README compatibility plus two-process rehearsal. No production behavior, dependency, engine, RNG, endpoint or fixture changed.

Correction gates passed: latest core all-features463+5+9+2; graph68+1; facade all-targets254 and no-default252, both full target populations; both example builds; `make lint`; format; exact warning-denied Clippy; warning-denied rustdoc; and diff check. The focused lifecycle, direct/queued/replacement, legacy reload and handler cases each passed1/1. Strict Clippy's single test type-complexity failure and named-alias repair are documented in the execution record. No-default's existing `unused_mut` warning and the dependency future-incompatibility notice remain unmodified.

The literal README save/reload ran two fresh CLI processes successfully and verified version1.1, IDs1–3, full authored/multiline/empty/tombstone histories and `next_id:4`. A finite fresh offline run generated15 events over2000 samples and retained2000 Scope records, sending0. Exact file/output hashes and temporary run location are in the ledger. CDC's separately reproduced a836 host/RT receipts and the earlier CC restricted/host pair retain their historical pins and dates; no second host or RT retry occurred at this correction candidate. Thus NH-08's correction-specific affected gates are attested here, while workspace host timing remains precisely qualified and all criteria await CDC disposition.

All eight NH rows remain open except NH-07, independently accepted by CDC at a836cd8. Correction01 is iteration1/5. This is CC proposed-done evidence, not independent acceptance or slice closure. No CDC verdict/retro is authored. I release S/index ownership and return W planning ownership to CDC with the clean candidate above; CDC may resume inspection and verification.

## Per-row proposed final walk and supporting-artifact inventory

This is CC's proposed final walk at source candidate `9b593c218f4d03af252ec86216149f365d056e4c` (2026-10-31), not a CDC disposition. I propose each row complete based on the cited implementation and receipts; only NH-07 is currently independently accepted by CDC. NH-01–06 and NH-08 remain open in the current verification record until CDC reviews this candidate.

| Row | CC proposed walk | Current independent disposition |
| --- | --- | --- |
| NH-01 — model, checked IDs/revisions, validated journal | Core model and actual candidate deserialize/validate/apply checks, including invalid/mixed/version/counter inputs; public error docs added. | Open; proposed complete. |
| NH-02 — legacy reads, save preservation, first-edit migration | Duplicate/empty legacy projection, failed-write preservation, 1.0 migration and actual save/reload history assertions; two-process runbook receipt. | Open; proposed complete. |
| NH-03 — CRUD/authorship/history and full-list atomicity | Exact revisions/tombstones, equal edit, author validation, exhausted counters, public facade and command routes, preflighted replacement. | Open; proposed complete. |
| NH-04 — typed/owned receipts and order/provenance | Paired independent typed readers, owned pagination, exact command/direct/load chronology, file provenance and tombstone-only load. The CDC-approved test-only `observations.rs` adjustment remains the sole path exception from initial issuance. | Open; proposed complete. |
| NH-05 — snapshot/status/restart/load/unload and admission | Candidate rejection and lifecycle state preservation, history/version continuity, MIDI pending/drain control vector, scope/handle and explicit unload/reload boundaries. | Open; proposed complete. |
| NH-06 — CLI commands and documentation | Actual handler recovery and success receipts; compatibility/error docs plus literal two-process list/history/status rehearsal. | Open; proposed complete. |
| NH-07 — musical preservation | Existing 200/1000/2000-sample music, Scope, and negative-control regression retained and passed; no engine/RNG edits. | CDC accepted at a836cd8; remains the only accepted row. |
| NH-08 — gates and truthful return | Current focused/package/feature/build/lint/Clippy/rustdoc/diff receipts are recorded above, with the full workspace host-retry timing explicitly held at its earlier candidate. | Open; proposed complete for correction-specific gates, workspace host chronology remains qualified. |

Supporting-artifact inventory: no new durable artifact was created outside the canonical Slice05 `slice-plan.md`, `ledger.md`, and this `closing-report.md`. The S implementation is the six-file commit enumerated above. The literal runbook output and temporary saved RON were kept in `/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/tmp.FnerSrJXAI`; these are run receipts, not a new maintained supporting artifact. No artifact was added beneath the protected original audit directory.

## Bubble-up to Arc07

**Assigned capability and revision state.** Slice05's persistent rack-note capability is represented in source candidate `9b593c2` on the existing `codex/oxurack-module-behavior-installation` branch: stable note identity, full revision/authorship history and tombstones, compatible legacy projection with versioned migration, typed and owned receipts, facade/command/lifecycle routes, and rack-live interaction. The candidate is clean and its affected gates are green as detailed above. It is not integrated into protected main `cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`; no PR, push or merge was made. CDC review is pending. Arc07 and Slice05 remain open; no acceptance is inferred from this CC return.

**Surprises and resequencing.** Correction01 confirmed that its outstanding work was missing durable public-route proof and documentation, not a demonstrated runtime defect. The issued recipe incorrectly named `MidiOutputBuffer::events()`; source inspection and CDC reconciliation replaced only that test oracle with non-draining pending-count/fault checks followed by full-vector comparison against a matched control at the designated drain. Strict Clippy also found one test-only type-complexity issue, repaired by a named alias. The only path extension was CDC's pre-edit authorization for the required `NoteLoaded` assertion in `crates/oxurack/tests/observations.rs`; it changed that test's derived sequence/gap counts by one and did not alter historical receipts. No additional correction or test expansion was undertaken.

**Scope drops and integration boundary.** No in-scope Slice05 behavior, documentation or changed-code gate was silently dropped; the source diff is the six enumerated files, plus only CDC's explicitly authorized `observations.rs` test assertion at the prior candidate. CDC's independently reproduced host/native receipt remains exactly at source `a836cd8`, dated 2026-10-31: host1122/0/3 and RT150/0/3. CC's restricted `make test` RT146/4/3 and single authorized host-retry RT150/0/3 are retained at their earlier pre-correction/test-edit boundary in the ledger; no post-correction host retry or RT inquiry was performed, as directed, so NH-08 does not claim a new workspace-wide receipt at `9b593c2`. Arc06/PTY remains gated and untouched. Both relevant Arc07 closeout rows remain open for CDC disposition; no parent-arc acceptance or retrospective is claimed here.

## CDC verified close and bubble-up —2026-10-31

CDC independently accepts all8NH at9b593c218f4d03af252ec86216149f365d056e4c,1/5 corrections; full [row walk/commands/retention](cdc-verification.md). Final review verifies the CC proposed walk, actual source/runbook, complete assigned D4 scope and supporting-artifact inventory (none beyond canonical docs/product source/tmp receipts). The six-path inventory above describes correction01; initial implementation has17 paths, all retained in the earlier inventory. The phrase Arc06/PTY in the CC bubble-up is a naming typo for Arc07/Slice06, with no authority change.

Arc07's usable persistent-note piece is delivered on the existing unintegrated candidate branch. No new structural arc scope/resequence/dependency is required; current arc/project/status headers are reconciled. Both A07rows remainopen for completion/controller/transport and composition. The separate06PTY budget remains unapproved; no successor probe/prompt/implementation, integration, push, PR, endpoint or release follows this close. [CDC retrospective](cdc-retrospective.md) records initial proof gaps, author/reviewer mistakes, qualified intake and proportionate retention separately from acceptance.
