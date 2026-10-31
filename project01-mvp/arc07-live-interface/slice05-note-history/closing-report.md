# CC return — Arc07/Slice05 persistent note history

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
