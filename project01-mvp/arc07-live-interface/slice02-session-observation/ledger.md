# Session observation — acceptance ledger

Opened 2026-10-15 before implementation. **Current (2026-10-29): SO-01–SO-05 done;
Slice02 implementation accepted at095494e.** Assigned CDC independently reviewed
the historical CC correction02 under the scoped framework 3.0.1 Two-Contributor
Autonomous/Expedited authorization. Two corrections executed of five; no new
repair was needed. [Active verdict/row walk](cdc-verification.md) and
[CDC retrospective](cdc-retrospective.md). Historical CRC/CC records below retain
their original dates and verdicts. Parent status reconciliation is pending shared
worktree ownership; stop before any successor.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SO-01 | Actual producer chronology reaches an owned public journal without breaking typed messages or graph consumers | Real21-record interleaved load vector; direct/command delta/source order, no duplicates; independent typed readers/default graph and core without staging | correctness-grade | Directive14 D1/common-order residual | done | reproduced: retain CRC4e450c0/2026-10-15 literal21/typed-reader/no-staging proof; CDC095494e current gates and explicit delta-applicability in cdc-verification.md. | Accepted producer chronology remains unaffected; retain original identity/date rather than relabeling it as a rerun. |
| SO-02 | Lifetime transitions, failed candidates and cable identity are truthful across replacement/removal | Same-name replace/restart/unload twice; actual retirement/sample/origin and failed-private-candidate preservation; incident removal and surviving parallel ID | correctness-grade | Directive14 D1/D2; PatchUnloaded residual | done | reproduced: retain CRC4e450c0/2026-10-15 lifecycle/candidate/removal/parallel-ID proof; CDC095494e current native regressions and explicit delta-applicability in cdc-verification.md. | Lifecycle identity, envelopes, candidate privacy and cable staging implementations are unchanged by correction02. |
| SO-03 | Independent cursors and bounded retention expose exact gaps and checked exhaustion | Now/Oldest/clone/foreign cursor, page split,1025 changes and1101-emission candidate; typed exhaustion without mutation rollback | correctness-grade | Directive14 D1 retention/readers | done | reproduced: CDC095494e/2026-10-29 first-terminal-cause regression, four attributes and downstream feature builds; current cursor/counter/gap suites; retained applicable prior boundary proof. | Sequence survives later staged CableId and direct StagePosition; successful rack mutation/playback remains usable after observation failure. |
| SO-04 | Usable session commands/watch preserve one MIDI owner, Scope boundaries and command/sample fairness | Real owner/fake sender cleanup, explicit fallback/unloaded recovery,32-record watch bound, actual default/no-graph stdin-open session and native gates | correctness-grade | Directive14 D3; accepted01 integration | done | reproduced: CDC095494e/2026-10-29 actual1025-write flush_watch test, exact one-record gap/32 records/current-state help and current owner suite; retain unchanged prior real CLI/termination/backlog proof. | One MIDI owner, Scope/cleanup and fairness preserved; no endpoint audition. Full native gates and both restricted/host results are in cdc-verification.md. |
| SO-05 | Current metadata/tag queries and watch/save compose with unchanged music and legacy persistence | Exact Any/All across rack/modules/parallel cables, malformed-input preservation; live direct control and nonempty fresh replay; pinned musical hashes | correctness-grade | Directive14 D3; metadata/query residual | done | reproduced: CDC095494e/2026-10-29 three-way TM.25 getter/saved-value and full nonempty1000-continuation/2000-fresh MIDI/Scope comparison with untouched negative control; fresh13/70-row full hashes. | Current metadata/tag/native query suites pass. Full-list notes remain02; persistent note history05 and completion06 retain future ownership. |


## Execution notes

CC records actual pre-edit required-reading extents/source state and contract
readback here, then concise commands/results including failures/retries and each
row's proposed evidence. The closing report links this record and adds self-review,
artifact inventory and bubble-up. No prefilled completion/CRC acceptance.

## Historical scope reconciliation

This initial open set implements directive14's approved runtime/current-metadata
scope only. Persistent note identity/authorship/revisions remain05 with actual
RON compatibility probes before its prompt. Terminal completion remains06 with
actual PTY/stdout-stderr/shutdown probe before its prompt. Hierarchical tag and
formatter/config policy remains03; external transport04; richer port/graph/typed
catalog and exact checkpoints Arc13; physical timing/coverage/soak/release Arc08.
Both Arc07 composition rows and P-01–P-06 remain open. P-07 retains acceptance.

### CC pre-edit intake — 2026-10-15

Source checkout rechecked at `e582aed6e87c234799921cc66a5dd55214f76afd`, branch `codex/oxurack-module-behavior-installation`, clean before edits. Planning checkout is `fd3129fb22e014fd4759ae52f2dea5d72dbfeb3a`, branch `planning`, clean before edits. The assigned prompt, slice plan, ledger, directive14, current project direction/roadmap and Arc07 current executable plan were opened. The prompt is 573 lines; its required reading manifest and producer/facade/session recipes govern this work. Planning `AGENTS.md` is in the planning worktree root and directs this exact prompt/source split; project status confirms CRC issued this prompt after acknowledging directive14.

Source reconnaissance at the pinned tree confirmed the named integration points: core `apply_patch_to_world` emits typed messages directly and initializes modules/cables/rack metadata in patch order; `set_module_parameter` and `set_label_value` emit after successful setters; topology connect/disconnect/removal has a prepared incident-cable path; facade `build_base_app` owns app setup; lifecycle replacement builds a private candidate then commits it; snapshot reads the live ECS; the existing rack-live owner loop and Scope cleanup are in the prompt's allowlist. The prompt's own observed-order corrections are binding: sort only parameter notification iteration, and rack labels are DisplayName, Description, Tags, Notes. Stable cable identity is logical and must be staged independently of ECS entity identity.

Contract readback before implementation: candidate observation packets remain private and are discarded on failure; the old rack, its cursor stream and MIDI state remain authoritative until candidate commit. Staging/journal overflow or checked counter exhaustion makes observation unavailable but must not fail an otherwise successful mutation or falsify loaded membership/origin. Cursors are independent pull positions; reads are bounded, return exact half-open gaps, and advance only after success. Lifecycle change batches use one lifetime boundary and source order, never publish candidate records before commit. For replacement/restart, the accepted MIDI cleanup is delivered against the old owner before Scope is configured for the new owner; a Scope allocation/selector failure after commit is reported as MIDI-only capture fallback and cannot roll back the successful load. Slice05 note history and Slice06 terminal completion remain out of scope.

Initial implementation gate commands and row evidence are appended below; all SO-01–SO-05 remain open for CRC. The contract readback above was recorded before production edits. At closeout, CC found that complete manifest-wide read extents were not all independently recorded in this ledger. Treat intake evidence as partial and include this process deviation in CRC review; no planning acceptance is implied.

### CC execution pass — 2026-10-15

Source began at pinned base `e582aed6e87c234799921cc66a5dd55214f76afd` and
was committed as `10270f9595c960702ab90c578e0cbce1e2f826d3` using the explicit
source allowlist. Planning began at `fd3129fb22e014fd4759ae52f2dea5d72dbfeb3a`
and its execution records were committed separately; the final planning tip is
returned with this report.
The source and planning worktrees were clean before implementation. The named
manifest/prompt and contract readback above informed the work; targeted Rust
guidance sections API-02/03, TD-02/03, EH-01, CA-01/02/07 and CLI-27 were applied.
However, this ledger does not claim complete independent re-reading of every
full/section entry in the prompt manifest. CRC should decide whether this needs
a corrective intake pass.

#### Proposed evidence by row — all statuses remain open

- **SO-01:** The real session fixture emits the exact 21-record two-module,
  one-cable load batch. Tests assert patch/module order, sorted parameter
  notifications, Rack DisplayName/Description/Tags/Notes order, a split page
  with the true final marker, envelope sequence/batch/lifetime/sample, and
  PatchLoaded counts. Direct/command parameter and label/cable/BPM/reset paths
  assert one record per accepted call and provenance. Existing core/graph tests
  pass. CRC should independently inspect the typed-reader compatibility and
  standalone-core-without-staging cases against the exact row oracle.
- **SO-02:** Lifecycle integration covers restart origin retention, unload and
  repeated empty unload, explicit retirement reasons, failed file loading, and
  a candidate that fails after an earlier module was privately spawned. The
  nine-cable LFO fixture confirms cable IDs 2 and 10 remain distinct when the
  latter shifts to occurrence zero. A fake MIDI sender test covers same-session
  cleanup across restart and unload. CRC should still inspect dirty-sample
  retirement envelopes and multi-incident cable-removal order against the full
  row oracle.
- **SO-03:** Integration tests cover independent/cloned cursors, wrong-facade
  immobility, a 7+14 page split, exact `[22,23)` eviction after 1025 writes,
  and the 1101-emission candidate gap `[1,78)`. Counter tests cover sequence,
  batch, lifetime, cable ID and staging-position exhaustion without wrapping.
  CRC should inspect empty Oldest/Now behavior and mutation continuity after
  public journal exhaustion.
- **SO-04:** The live owner still uses one synchronous rack/session path.
  Tests cover a 32-record watch limit with an advancing diagnostic writer and
  one sample per due owner turn, failed-load preservation, and the same fake
  sender across restart/unload after an active voice. Timed default/no-graph
  subprocess smokes exited zero, kept MIDI rows on stdout and diagnostics/watch
  on stderr, and produced nonempty traces (20 rows in each final run). No MIDI
  endpoint was opened. CRC should inspect cleanup-on-remove, watch-writer
  failure plus shutdown cleanup, and EOF/Ctrl-C with retained watch backlog.
- **SO-05:** Exact tag matching/deduplication, malformed tag rejection,
  rack/module/cable label staging, current cable listing and the ordinary
  save/replay regression suites pass. The runbook documents a playable
  two-fixture session. A new controlled 200-sample edit/watch/query/save versus
  unchanged control and fresh 2000-sample replay was not added in this pass;
  CRC should treat SO-05 as open pending that exact current-integration proof.

#### Commands, results and preserved attempts

- `cargo test --locked -p oxurack-core --all-features`: passed (451 unit, 5
  integration, 9 seeded-spawn and 2 doctests).
- `cargo test --locked -p oxurack-graph`: passed (68 unit and 1 integration).
- `cargo test --locked -p oxurack --all-targets`: passed after final edits;
  includes the observation integration suite and rack-live owner tests.
- `cargo test --locked -p oxurack --all-targets --no-default-features`: passed
  after final edits; the existing `cables.rs` unused-mut warning remains visible.
- `cargo build --locked -p oxurack --examples` and the same command with
  `--no-default-features`: passed.
- `make lint`: passed. Strict
  `cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings`:
  passed. Strict RUSTDOCFLAGS cargo doc command from the prompt: passed.
- `git diff --check`: passed before record/commit preparation.
- Restricted `make test`: reproduced exactly 146 passed, 4 failed, 3 ignored;
  the four failures are the pre-existing CoreMIDI initialization failures in
  `oxurack-rt` (both port listings and both nonexistent-port checks). The
  unchanged, prompt-authorized host retry passed (“All tests passed”). Final
  temporary logs were kept under `/tmp/oxurack-slice02-make-test-*-final2.log`.
- Default and no-graph rack-live subprocesses used timed stdin, retained stdout
  and stderr separately, and terminated successfully. A first short no-graph
  attempt paused before any sample and produced zero stdout lines; it is
  preserved as a failed attempt, then rerun with enough play time and produced
  20 MIDI rows. The default captured run produced 4 MIDI rows. These were
  software traces only, not hardware or listening evidence.
- Strict Clippy first failed on counter-test initialization and CLI parser
  complexity; those were corrected and strict Clippy passed. An initial
  parallel-cable test fixture lacked the intended LFO instance; it was changed
  to the existing LFO/Turing fixture and passed. No failed attempt was removed
  from the record.

#### Scope and self-review

Implemented source changes stay within the 25 allowed paths: two observation
modules, query helper, producer/facade/CLI integrations, one fixture, one
integration test, README and runbook, plus the allowed ron dev-dependency lock
edge. No graph, Scope, playback, workbench, note schema, terminal editor,
endpoint, release process or future-slice source was changed. No hardware
endpoint was opened. CRC should use the evidence and the explicit per-row gaps
above; there is no CC acceptance or closure claim.

Artifact inventory: source fixture and tests at their named paths; user runbook
`docs/user-testing-rack-session.md`; this ledger and the closing report. No
durable scratch logs were added; transient run logs remain in `/tmp`.


## Planning refresh — 2026-10-15; framework 2.7.2

All five SO rows remain **open**. Source 10270f9/planning d7cad8f/f87067d is CC's
initial return awaiting CRC. The [remaining-work section](slice-plan.md#remaining-work--delivery-review)
in the current slice plan identifies concrete review/proof targets from that
return; it does not independently confirm them or issue new CC work. Existing
row criteria and issued prompt remain unchanged. Use real existing checks without
duplicate tooling, preserve unmet proof/intake limitations, and distinguish an
accepted candidate from its later integration into main.

## CRC initial review / correction01 —2026-10-15

[CRC review](crc-verification.md) covers all five open rows; no done/deferred/no-op
is claimed. Source10270f9/planning f87067d reviewed against framework2.7.2 current
plans, unchanged initial assignment and directive14. Five compiled failing boundary
tests plus actual CLI commands establish F-01–F-05. E-01 remains missing proof;
E-02 initial reading coverage stays partially attested, not retrospectively repaired.
[Iteration01](cc-prompt-iteration01.md) is the current CC assignment: fixes plus
complete forward intake and original real integration checks,0 corrections executed.
Native gates/host retry/static hashes/ordinary EOF-SIGINT successes are baseline
receipts at10270f9; no newly accepted row is eligible for retention as a whole.
Artifacts: crc-initial-regressions.patch, crc-initial-observations.txt and
crc-validation-results.tsv in this slice's artifacts/. Row criteria remain unchanged.

## CC correction01 forward intake — 2026-10-15

Assignment identity: `cc-prompt-iteration01.md`, SHA-256
`23ef90ce97d13cf12a7a2573a4efca82bbf29fc5d650079132181d68f013bf41`.
Before source edits, source worktree was clean at
`10270f9595c960702ab90c578e0cbce1e2f826d3` on
`codex/oxurack-module-behavior-installation`; planning worktree was clean at
`38d12b9204e1804bd3736b2fc6c5604efdbb7b00` on `planning`. Main was not modified.
The first combined output clipped several long reads; those specific portions
were recovered in bounded follow-up reads. Historical initial-intake gaps remain
as recorded above and in the CRC review; no earlier receipt is reconstructed.

### Required text and source extents inspected

- Planning authority and rows: `AGENTS.md` full; this assignment full;
  `slice-plan.md` lines 1–223; `ledger.md` lines 1–164 before this note;
  `crc-verification.md` lines 1–147. The active correction and all five open
  SO rows agree; no acceptance or scope expansion is authorized.
- Design and predecessor: `cdc-directive14.md` D1 through D3 (lines 1–340,
  stopping before D4); the initial `cc-prompt.md` full (lines 1–573). Directive
  D1 requires optional facade-owned staging, bounded independent cursors,
  non-wrapping IDs and non-destructive observation failure. D2 requires one
  retirement/new-load batch and candidate privacy. D3 retains one synchronous
  MIDI owner, decoded structured tails, truthful Scope transitions, bounded
  watch and cleanup-first shutdown. D4/D5 remain deferred.
- Current roadmap: `project-plan.md` v3.52 through Version History (lines 13–110);
  Arc07 `arc-plan.md` current executable plan through practical constraints
  (lines 61–170). Slice02 remains the current delivery; 05/06 and 03/04 retain
  their owners and order.
- Framework and domain intake: collaboration-framework 2.7.2 full (553 lines),
  project-management guide README full (184 lines), implementation-prompt
  authoring guide full (524 lines), Rust-guidelines 2.0.0 full (611 lines).
  Named Rust sections read: API-02/03 (API guide lines 33–94); TD-02/03
  (type guide lines 43–128); EH-01 (error guide lines 6–42); CA-01/02/07
  (concurrency guide named sections); CLI-27 (output/UX lines 632–686).
  Applied choices are owned records and concrete `PathBuf`, semantic ID/error
  types, recoverable user parse/selector failures, existing thread/channel
  ownership, and MIDI stdout versus diagnostic stderr.
- Pinned source (clean at the stated commit): core staging
  `crates/oxurack-core/src/observation.rs` lines 88–185; facade journal and
  cursors `crates/oxurack/src/observation.rs` lines 165–476; public facade
  initialization, app construction, start/stop, Scope, samples and reexports
  `crates/oxurack/src/lib.rs` lines 1–550; lifecycle production
  `crates/oxurack/src/lifecycle.rs` lines 1–300; persistence identity and
  snapshot/save production `crates/oxurack/src/persistence.rs` lines 1–365;
  command/source aliases `commands.rs` lines 125–300, `labels.rs` lines 1–60,
  and `cables.rs` lines 1–100. The test seam for CRC private counters is the
  already private `Journal`; no public test hook is needed.
- CLI and reused helpers: `rack-live.rs` full (lines 1–308), `input.rs` full
  (lines 1–205), `control.rs` production and named owner/watch/parser/test
  regions (lines 1–1166, plus existing relevant tests at 1428–1609,
  1683–1715, 1968–2010, 2279–2435, 2442–2855); Scope selector/errors/configure
  (`scope.rs` lines 1–300); playback `Session` and finish/send behavior
  (`playback.rs` lines 90–160); workbench `write_view` (`workbench.rs`
  lines 1–180); README live-rack section and user runbook full. These establish
  where one persistent view can live, how cleanup stays on one Session, and
  which Scope errors mean invalid selection versus unavailable capture.
- Test/evidence surfaces: `tests/observations.rs` full (508 lines),
  `docs/user-testing-rack-session.md` full (75 lines), both pinned musical
  fixture files full, and the complete small regression patch plus the named
  failure/transcript sections in `artifacts/crc-initial-observations.txt`
  (264 lines). Five compiled assertions fail at baseline: retirement is
  `(0,2)` instead of `(300,1)`, initial lifetime is 1 instead of 0, large live
  removal loses its gap, foreign-cursor exhaustion precedence is reversed, and
  restart can recover the wrong file origin after observation exhaustion.

### Source-cited contract readback before correction

`ObservationStaging::take_packet` currently drains records but retains cumulative
`emitted` (`core observation.rs:169–175`); facade `flush_staging` then discards
that total/positions (`facade observation.rs:432–458`). The repair must reset only
the per-operation emitted position, preserve cable identity/failure state, and
publish original retained offsets while reserving the full emitted range. For
lifecycle batches, `Journal::default` currently starts lifetime 1 and
`publish_staged` applies one envelope to every record (`facade observation.rs:
230–250, 365–405`); capture old `PatchInfo` and completed sample before App drop,
publish the retirement prefix with its old envelope, and number candidate records
at new lifetime/sample zero in the same batch. Empty unload creates no publication.

Observation is explicitly non-authoritative: `Oxurack::has_patch` reads
`loaded_identity`, while `restart` currently consults `observation.current`
(`lib.rs:493–510`, `lifecycle.rs:105–113`). Therefore origin must come from
`LoadedIdentity`; a terminal observation counter may make patch_info unavailable
but cannot alter membership, origin, successful load/restart, or playback. In
`Journal::read`, owner identity must be checked before unavailable state and
before moving the cursor (`observation.rs:282–318`). Core staging's boolean
failure must become a typed CableId/StagePosition reason.

The CLI currently creates only local `WatchState` and reconstructs Scope
preferences from the disposable capture (`control.rs:44–59, 505–507,
1122–1144`); `rack-live.rs:154–190` creates the single sender Session outside the
owner loop. Keep one owner-local SessionView beside that loop, with origin/display,
selector/capacity preferences, cursor and last successful save path. Reconfigure
only after successful lifecycle commits and old cleanup delivery. Invalid selector
errors allow MIDI-only fallback; `ScopeError::Allocation`, `InvalidPortState` and
other non-selector errors mean committed rack/capture unavailable, not fallback.
Parsing errors are user-recoverable (`control.rs` command dispatch); use RON for
complete structured tails while preserving scalar/path tail parsing. Observation
read/watch failures disable watch with a reply, whereas diagnostic writer failure
still reaches existing combined cleanup (`control.rs:149–169, 747–788`).

This readback maps CRC F-01/F-04 to packet-local offsets and per-record envelopes;
F-05 to authoritative lifecycle identity and typed nonterminal observation
failure; F-02 to exact RON tails; and F-03 to persistent CLI view state. It also
maps E-01 to real interaction/control comparisons, native fake-sender cleanup,
stdin-open default/no-graph use, and the unchanged complete gate list. No edits
were made before this intake entry.

## CC correction01 return — proposed evidence, 2026-10-15

Assignment: `cc-prompt-iteration01.md`, SHA-256
`23ef90ce97d13cf12a7a2573a4efca82bbf29fc5d650079132181d68f013bf41`.
Source began clean at `10270f9595c960702ab90c578e0cbce1e2f826d3` on
`codex/oxurack-module-behavior-installation` and the candidate is committed as
`4e450c06fe8af9813884ce05f74beb334ab6b310`; planning began at
`38d12b9204e1804bd3736b2fc6c5604efdbb7b00` on `planning`. The correction is
implemented and returned for CRC review. All SO-01–SO-05 remain **open**; no
independent acceptance, main integration, endpoint operation or release is claimed.

### Intake coverage correction

The contract readback above preceded source edits. However, its initial evidence
statement overstated what the executing context had received: the first combined
tool output clipped parts of the required collaboration-framework and Rust-guideline
files, and those full reads were completed only after implementation had begun.
This is a process deviation from the prompt's before-dependent-edits intake order;
the later reads do not repair or backdate it. No earlier receipt is reconstructed.
At return, the previously clipped required texts have now been read in bounded
complete ranges: collaboration-framework `SKILL.md` lines 1–553; project-management
guides `README.md` lines 1–184; engineering-methods implementation-prompt guide
lines 1–524; Rust-guidelines `SKILL.md` lines 1–611. Named Rust sections were
re-read completely with examples/rationale: API-02/03 (API guide lines 33–84),
TD-02/03 (type guide lines 43–127), EH-01 (error guide lines 6–42), CA-01/02/07
(concurrency guide lines 8–34, 38–67, 187–217), and CLI-27 (output/UX lines
632–752). Project-management iteration filename/handoff and closing-slice
sections plus work-verification ledger/evidence/row-closure guides were also
loaded for this return. The active prompt, plan, ledger, CRC review, directive D1–D3,
source/read ranges and contract readback are retained in the preceding intake entry;
the initial full-manifest pre-edit coverage remains partial, not complete.

### Proposed evidence by row

- **SO-01 — open:** `cargo test --locked -p oxurack --all-targets` and
  `cargo test --locked -p oxurack-core --all-features` pass. The actual public
  observation fixture asserts its literal 21-record ordered load batch and alias
  provenance. Changed core staging keeps the existing `take_packet()` return
  shape and adds typed failure inspection. CRC should inspect the named tests and
  typed-message/default-core compatibility against the complete row, not infer
  acceptance from aggregate gates.
- **SO-02 — open:** the 12-test observation integration suite passes. New checks
  assert retirement `(sample 300,lifetime 1)`, candidate `(0,2)`, initial empty
  lifetime zero, exact `[1130,1207)` gap/final sequence 2230 on removal of an LFO
  with 1100 actual incident Clock cables, plus exhausted-observation restart from
  the newly authoritative origin. Existing failed-file/private-candidate tests
  remain green. CRC should independently inspect ordering, failure preservation,
  reset/no-op boundaries and old/new envelopes.
- **SO-03 — open:** facade tests check foreign-cursor `WrongFacade` precedence,
  unchanged cursor on read errors, typed CableId/StagePosition exhaustion, and
  exact retained offsets using 1100 actual registered Clock modules. Existing
  independent cursor, candidate-gap and 1025-write tests remain green. CRC should
  check the complete empty/Now/Oldest/exhaustion behavior and mutation continuity.
- **SO-04 — open:** all 49 rack-live example tests pass, including the persistent
  SessionView unload/reload/fallback test, recoverable malformed RON, production
  fairness, same-session fake-sender cleanup, and diagnostic-writer failure with
  shutdown cleanup. Actual stdin-open default and no-graph runs each emitted six
  MIDI rows on stdout through samples 639/626; diagnostics/watch stayed on stderr.
  Both ran the documented labels/tags/find, affine patch/unpatch, watch/Scope,
  save/restart/unload/rejected play/failed load/reload/quit sequence. A corrected
  review of the default stderr log confirmed malformed RON reported
  `Expected end of string` and the following status succeeded. Separate actual
  no-graph EOF and default SIGINT runs exited 0 and each emitted note-on, note-off,
  CC123 and CC120 cleanup rows. No endpoint was opened. CRC should inspect the
  exact transcripts/owner path and final watch bound; the files are temporary
  `/tmp/oxurack-arc07-correction01-*.{stdout,stderr}` scratch, not durable artifacts.
- **SO-05 — open:** the rack-live musical interaction test compares subject and
  uninterrupted direct control after 200 samples and through the next 1000;
  it compares independent fresh replay and separately prepared edited source over
  2000 samples, and retains a divergent untouched control. Results are asserted
  on complete nonempty MIDI/selected Scope traces. The malformed RON owner test
  asserts invalid values leave live metadata unchanged. CRC should independently
  inspect the oracle setup and the actual runbook grammar. No physical routing or
  listening is claimed.

### Commands, exits and preserved attempts

Final-source commands were run from S:

| Command | Result |
| --- | --- |
| `cargo test --locked -p oxurack-core --all-features` | pass: 452 unit, 5 integration, 9 seeded-context, 2 doctests |
| `cargo test --locked -p oxurack-graph` | pass: 68 unit, 1 integration, 0 doctests |
| `cargo test --locked -p oxurack --all-targets` | pass, including all example tests and 12 observation integration tests |
| `cargo test --locked -p oxurack --all-targets --no-default-features` | pass; the pre-existing `crates/oxurack/src/cables.rs:255` unused-mut warning remains visible |
| `cargo build --locked -p oxurack --examples`; same with `--no-default-features` | both pass |
| `make lint` | pass (Clippy and format) |
| `cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings` | pass on final source |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps` | pass |
| restricted `make test` | exit 2: 146 passed, 4 CoreMIDI initialization failures, 3 ignored; both port listings and both nonexistent-port checks fail because MIDI support cannot initialize in the restricted run |
| unchanged prompt-authorized host `make test` retry | pass: 150 passed, 0 failed, 3 ignored in `oxurack-rt`; workspace reports all tests passed |
| `git diff --check` | pass before commit preparation |

Preserved failed attempts: strict Clippy first reported `needless_lifetimes` in
the command-tail helper; the explicit lifetime was removed and the final strict
gate passes. The first default CLI assertion script expected the diagnostic to
contain the malformed input's word `unterminated`; the parser correctly emitted
RON's `Expected end of string`, so that harness assertion failed. The full
default run itself exited 0; checking its stored transcript with the actual parser
diagnostic then passed every declared behavioral check. Restricted CoreMIDI
failures were retained and followed by the unchanged authorized host retry.
Build/doc output retained the existing `block v0.1.6` future-incompatibility
advisory. No failed attempt was removed from source history.

### Scope, self-review and artifacts

Source changes are limited to the nine modified paths printed by `git diff --name-only`:
core observation staging; facade observation/lifecycle/persistence; lib.rs tests;
rack-live control; observation integration tests; README and the user runbook.
No manifest/lockfile, graph producer, Scope/playback/workbench, fixture, endpoint,
note schema or later-slice code changed. Final source diff passes whitespace check;
strict Clippy, warning-denying rustdoc and both all-target feature configurations
pass. A final allowlist review is made against the committed diff below. No issue
was deliberately redirected outside scope.

Product artifacts remain the already named session fixture,
`crates/oxurack/tests/observations.rs`, README live-rack section and
`docs/user-testing-rack-session.md`. No durable supporting result was added under
`D/artifacts/`; CLI transcripts remain temporary files under `/tmp`. No new
verification tool or reporting hierarchy was created.

### Row walk and bubble-up — CC proposed return, not closure

| Row | Current CC disposition | CRC review still needed |
| --- | --- | --- |
| SO-01 | open; proposed exact chronology/compatibility evidence above | inspect complete producer vector and ordinary typed-reader/core compatibility |
| SO-02 | open; proposed retirement/removal/restart/failure checks above | reproduce old-envelope, exact gap and lifecycle preservation claims |
| SO-03 | open; proposed cursor/counter/retention checks above | reproduce ownership, boundaries, typed failure and mutation continuity |
| SO-04 | open; proposed CLI/fairness/shutdown evidence above | inspect real command transcripts, same-owner cleanup, Scope fallback and final watch bound |
| SO-05 | open; proposed controlled musical comparison above | inspect complete nonempty traces, independently prepared source and negative control |

Against the Arc07 executable plan, this candidate proposes to deliver the usable
session-observation/runtime interface through the existing rack-live entrypoint,
with editable metadata/cables, persistent Scope preferences, honest lifetime
boundaries and software MIDI continuity. It is a source candidate, not main
integration; CRC must confirm the promised task and preserved behavior. This work
revealed no new architecture need. It did expose an intake-order process deviation
that must remain visible for CRC disposition. Silent-drop review: all current
iteration source paths were within its allowlist; user docs/tests are included;
SO criteria, accepted Slice01 evidence and the future note/editor boundaries were
not rewritten. All five rows remain open and Slice05 stays held.


## CRC correction01 disposition / correction02 — 2026-10-15

Source4e450c0/planning4209ecb reviewed independently; see the dated correction01
section in [crc-verification.md](crc-verification.md) and its three named artifacts.
SO-01/SO-02 are done/reproduced at4e450c0/2026-10-15. SO-03–SO-05 remain open for
the exact two-file [correction02](cc-prompt-iteration02.md): preserve first terminal
cause, restore four prescribed enum attributes, add actual gap recovery guidance,
and add TM.25 to the existing musical three-way setup. Native/host/CLI/trace passes
and one failed CRC test-oracle attempt are recorded separately from acceptance.
The new compiled terminal-cause test fails; no TM engine defect reproduced.

The disclosed clipped-reading recovery after edits began remains a process
violation. Later reading does not establish pre-edit compliance. Forward correction
uses single-file bounded contiguous reads with recovery before affected edits; no
backdating or intake-only return. CDC closing retrospective should examine this
repetition without turning it into an architecture/advancement gate by itself.
One correction executed of five; correction02 issued/not executed. SO-01/02 retain
their actual revision/date subject to next-diff applicability. Slice02/Arc07 open;
Slice05 held, original criteria and practical roadmap unchanged. CC records its next
actual intake/readback/commands/results below; no completion is prefilled here.

## CC correction02 pre-edit intake and contract readback — 2026-10-15

Assignment identity: `cc-prompt-iteration02.md`, SHA-256
`77a6f9e9e7ee3c5e5ddb3ad1975118a79b997928a435ee49294db1123b7ffa7e`.
Before dependent source edits, S was rechecked clean at
`4e450c06fe8af9813884ce05f74beb334ab6b310` on
`codex/oxurack-module-behavior-installation`; W was clean at
`798b88fa858b222d4c6022a32d3f168bf1bc93dc` on `planning`; protected main is
`cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. No required-data queries are assigned.
The earlier correction01 reading-order violation remains historical; no receipt
below backdates or repairs it.

### Required text and source extents actually loaded

- Planning authority/current assignment: W `AGENTS.md` lines1–87; correction02
  full lines1–209; this slice plan lines1–281; ledger lines1–436 as it stood
  before this entry. Required current CRC review: `crc-verification.md`
  correction01 section lines154–278. Regression specimen
  `artifacts/crc-correction01-regressions.patch` lines1–131; after an initial
  combined read also displayed part of the patch, the artifact was re-read alone
  in contiguous bounded ranges1–120 and121–131. The appended
  `crc_correction_review` first-cause test is at patch lines38–58; it fails
  Sequence→CableId preservation on the pinned source.
- Governing design/recipes: `cdc-directive14.md` D1 lines43–130 and D3 lines170–249;
  initial `cc-prompt.md` Recommended public/internal shapes lines77–172;
  immutable iteration01 section2 lines21–54 and its full musical recipe paragraph
  lines225–239. D1/D3 retain bounded independent cursors, non-destructive
  observation failure, explicit current-state guidance after gaps, diagnostic
  stream separation and one owner. No D2/D4, later-slice design, or extra query
  was loaded as a new requirement.
- Current plans: `project-plan.md` current direction through Version History,
  lines13–118; Arc07 `arc-plan.md` current executable plan through practical
  delivery constraints, lines61–173. Correction02 remains the active two-file
  candidate; SO-01/02 accepted at4e450c0, SO-03/04/05 open, Slice05 held.
- Required skills: collaboration-framework `SKILL.md` lines1–553;
  project-management `guides/README.md` lines1–184; engineering-methods
  `guides/07-implementation-prompt-authoring.md` lines1–524; Rust-guidelines
  `SKILL.md` lines1–611. Named domain patterns were received with complete
  examples/rationale: EH-01 lines1–50, TD-07 lines258–300, CLI-27
  `14-cli-tools/04-output-and-ux.md` lines632–738. Applied strengths remain
  EH-01 MUST (typed recoverable terminal errors), TD-07 SHOULD (the already
  prescribed public-enum policy), and CLI-27 MUST (diagnostics on stderr).
- Pinned source at4e450c0: facade `crates/oxurack/src/observation.rs` full
  lines1–734 including all facade public enums, `Journal::mark_unavailable`,
  `publish_staged`, callers and inline tests. In
  `examples/rack_live/control.rs`, loaded imports lines1–18, complete
  `SessionView` and impl lines185–234, `flush_watch` lines822–866, test imports
  and helpers (`patch_path`, `build_rack`, `command`,
  `direct_sample_with_scope`) lines1227–1348, watcher test
  `watch_cursor_starts_now_and_off_releases_it` lines3109–3159, and the complete
  musical test `scope_and_save_leave_live_control_continuous_and_replay_matches_for_2000_samples`
  lines2533–2775. Both real fixtures were loaded fully:
  `turing-machine-lfo.ron` lines1–62 and `turing-machine-midi.ron` lines1–48.
  Additional required definitions: core `StagingFailure` in
  `crates/oxurack-core/src/observation.rs` lines90–135 and facade
  `Oxurack::parameter` in `crates/oxurack/src/persistence.rs` lines45–82.

### Source-cited contract readback before implementation

`Journal::mark_unavailable` is the single terminal-state writer
(`observation.rs:260`); `publish`, `publish_staged`, and checked lifetime/batch/
sequence paths all route failures through it. It must preserve the first counter
with a shared first-write operation, so later CableId or StagePosition failures
cannot rewrite an earlier Sequence exhaustion. The real inline regression must
publish at `u64::MAX`, then stage CableId failure and directly mark StagePosition;
Sequence remains the exact error throughout. Observation failure is terminal for
the journal only: `Oxurack::has_patch` and `LoadedIdentity` remain authoritative,
and successful rack mutation/music is not rolled back or terminated.

The four facade data enums `PatchOrigin`, `ObservationStart`,
`ObservationCounter`, and `TagMatch` receive only the prescribed
`#[non_exhaustive]` attribute; names, variants and fields do not change. The two
external `PatchOrigin` matches in `SessionView::refresh` and `display_path` must
add an explicit `<unknown-origin>` fallback while retaining File/InMemory/None
rendering.

On the real `flush_watch` path, a retention gap remains the exact half-open
`[FROM,TO)` interval and now says history cannot be reconstructed, offers
`status`, `cables`, and `label get <target> <kind>` for current-state inspection,
and retains watch off/on as the resume-at-now operation. The assigned fixture test
uses a Now cursor and 1,025 accepted alternating Clock BPM writes; it checks the
exact `[base,base+1)` gap, first retained sequence `base+1`, exactly32 records,
and unchanged sample/running state. It uses actual facade writes and `flush_watch`,
so diagnostic text is not detached from real cursor behavior. D1's sequence,
retention and ownership semantics remain unchanged.

The existing long musical test already compares live subject to uninterrupted
direct control after200 and through another1000 samples, then compares fresh saved
replay against a separately edited original-patch reference over2000 samples,
with nonempty full MIDI/Scope traces and an untouched negative control. Iteration01
specifically requires TM `write_probability=0.25`; correction02 adds that write at
sample200 to subject CLI, direct control, and independent Patch construction,
then asserts live getters, saved value, and fresh getters before playback. Preserve
Clock90/LFO1/metadata/cable edits and all full-trace assertions. No fixture or TM
engine change is in scope.

Positive preservation: accepted SO-01/SO-02 evidence is retained at its actual
4e450c0/2026-10-15 revision after the two-file final diff applicability check;
it is not described as rerun. Producer chronology, lifetime transitions, exact
cursor/gap policy, and successful mutation after observation exhaustion remain
unchanged. SO-03–SO-05 stay open pending CRC; no acceptance, main integration,
endpoint operation, or Slice05 advancement is authorized by this candidate.

## CC correction02 return — proposed evidence, 2026-10-15

Assignment `cc-prompt-iteration02.md` remains unchanged at SHA-256
`77a6f9e9e7ee3c5e5ddb3ad1975118a79b997928a435ee49294db1123b7ffa7e`.
Source began at `4e450c06fe8af9813884ce05f74beb334ab6b310` and is committed as
`095494e54f6bb7b62e40563c8abb681f6515bce7`; its final worktree is clean.
Planning began at `798b88fa858b222d4c6022a32d3f168bf1bc93dc`; its records are
committed separately. Main remains `cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`.
No acceptance, merge, endpoint operation or release is claimed.

### Proposed evidence by row

- **SO-01 — accepted at4e450c0/2026-10-15; retained, not rerun by this delta.**
  Final source changes are confined to facade terminal-error stability and a
  frontend test/diagnostic; they do not alter core producer chronology, typed
  readers or the accepted 21-record payload. The fresh core/graph/facade/workspace
  gates also pass on the candidate.
- **SO-02 — accepted at4e450c0/2026-10-15; retained, not rerun by this delta.**
  The change does not touch lifecycle identity, candidate commit/rollback,
  retirement envelopes, cable staging, or MIDI cleanup. Existing accepted
  transition proof remains applicable at its recorded revision/date.
- **SO-03 — open.** `first_terminal_failure_is_preserved_across_later_failures`
  drives sequence exhaustion through `publish`, then invokes actual staged
  CableId failure and `mark_unavailable(StagePosition)`; the exact error remains
  `CounterExhausted { Sequence }`. The four assigned enums have
  `#[non_exhaustive]`; native downstream/example builds pass. Existing cursor,
  counter, retention and mutation-continuity evidence remains at its earlier
  source revision. CRC still owns complete row disposition.
- **SO-04 — open.** The actual fixture-backed `flush_watch` test starts a Now
  cursor, performs1,025 accepted alternating Clock BPM writes, and observes exact
  gap `[base,base+1)`, first retained sequence `base+1`, exactly32 record lines,
  the non-reconstructible-history diagnostic and `status`/`cables`/`label get`
  recovery commands. Sample position and running state remain unchanged. Watch
  off/on retention/resume text remains. The test is in the existing rack-live
  test module, uses public writes and the production watcher, and passes in both
  final all-target runs.
- **SO-05 — open.** The existing long musical comparison now edits TM
  `write_probability` to0.25 at sample200 in the CLI subject, direct control and
  independently modified original-Patch reference. Subject/control getters,
  saved RON value, and fresh replay/reference getters assert0.25 before their
  continuations. Its complete nonempty MIDI/Scope comparisons, 200+1000-sample
  continuity, 2000-sample fresh replay and untouched negative control all remain
  and pass. No engine or fixture change was made.

### Final-state commands and preserved attempts

- `cargo test --locked -p oxurack-core --all-features`: pass,452 unit +5
  integration +9 seeded-context +2 doctests.
- `cargo test --locked -p oxurack-graph`: pass,68 unit +1 integration.
- `cargo test --locked -p oxurack --all-targets`: pass on final formatted source;
  includes the new watcher test and the corrected 50-test rack-live example suite.
- `cargo test --locked -p oxurack --all-targets --no-default-features`: pass;
  the existing `crates/oxurack/src/cables.rs:255` unused-mut warning remains.
- `cargo build --locked -p oxurack --examples` and the same with
  `--no-default-features`: both pass.
- `make lint`: first attempt failed only on rustfmt layout in the new independent
  getter assertion; formatting was corrected. Final attempt passes Clippy and
  format checks.
- Strict `cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack
  --all-features --all-targets -- -D warnings`: pass.
- `RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-core -p
  oxurack-graph -p oxurack --all-features --no-deps`: pass.
- Restricted `make test`: exit2 with RT146 passed,4 known CoreMIDI initialization
  failures,3 ignored (both port listings and both nonexistent-port checks).
  The prompt-authorized unchanged host-access retry passes: RT150 passed,0
  failed,3 ignored; Make reports all workspace tests and doctests passed.
- `git diff --check`: pass before commit. Both issued correction prompts and the
  initial prompt retain their hashes; no prompt was modified.

The correction01 CRC finite trace evidence is retained at its actual source and
date: MIDI2000,13 rows, SHA-256
`98e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b`; LFO10000,
70 rows, SHA-256
`988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c`. The final
diff has no module, fixture, core producer, sample, Scope or playback behavior
change; the musical variant is added to the prescribed real comparison. These
hashes are retained, not presented as reruns.

### Scope, artifact inventory and bubble-up

The source diff contains exactly `crates/oxurack/src/observation.rs` and
`crates/oxurack/examples/rack_live/control.rs`. No fixture, manifest, lockfile,
docs, core staging, lifecycle, persistence, playback, Scope, graph, MIDI endpoint
or later-slice path changed. Durable artifacts are the two named source files,
this existing ledger, existing slice plan and existing closing report; no new
artifact or reporting hierarchy was created. The initial lint formatting failure
and restricted CoreMIDI failure remain visible above.

Against the Arc07 plan, this candidate completes the exact current correction and
keeps the live session usable; it discovered no new design need. SO-01/SO-02 stay
accepted only at their recorded revision/date; SO-03–SO-05 remain open for CRC.
The correction01 clipped-reading/order issue remains a historical process
deviation despite the complete forward intake/readback recorded above. Slice02
and Arc07 stay open, Slice05 stays held, and no scope/sequence/release gate
changed. CRC is the next owner for independent diff, test and row review.


## CDC independent disposition — 2026-10-29

All five original criteria are done for candidate095494e through the fresh and
retained independent evidence in [cdc-verification.md](cdc-verification.md).
Every required current native gate and both finite examples passed; preserve the
restricted make failure (RT146/4/3) and unchanged authorized host pass (RT150/0/3,
workspace1070/0/3). No product repair/new CC context was needed; budget remains2/5.
Original criteria/Verify/significance/origin, immutable prompts, historical failed
attempts and CRC/CC records remain preserved. [CDC retrospective](cdc-retrospective.md)
completes the repeated intake/evidence-utility analysis without rewriting history.

Slice-level bubble-up is complete in the active review. Shared parent/header
reconciliation is pending ownership coordination with the separate planning
writer; no shared parent file was changed by this closeout. Arc07 A-07-01/A-07-02
and P-01–P-06 remain open; prior accepted arcs/LC/P-07 remain accepted. Stop before
Slice05, Arc14 or another slice; no main integration, remote action or endpoint.
