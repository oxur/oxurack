# CRC review — Arc07 Slice02 session observation

2026-10-15. Sofie/CRC, Three-Contributor Workflow, Expedited Mode.
**Current verdict: changes required at4e450c0; SO-01/SO-02 accepted,
SO-03/SO-04/SO-05 open.** Correction01 executed/reviewed; correction02 issued,
not executed (1 of5 corrections executed). See the dated correction01 review below.
No source repair, slice/arc acceptance, merge or MIDI endpoint operation by CRC.

The initial review below remains historical evidence at10270f9; its all-open
verdict and next-action statements are superseded by the dated review at the end.

## Candidate, authority and method

Source `10270f9595c960702ab90c578e0cbce1e2f826d3`, parent e582aed, branch
codex/oxurack-module-behavior-installation. CC planning return f87067d follows
d7cad8f/fd3129f; Operator's subsequent planning refresh13dd24a does not change
its implementation contract. Source/root/planning were clean at review intake;
main remains cd3119ca7ca3884d4a6705904cb1dc42f9d87bad.

Read the entire issued 573-line prompt, current plans/ledger/CC report and binding
directive14 D1–D3. Inspected all 21 changed source paths, including actual producers,
packet/publication/lifetime state, command aliases, queries and CLI integration.
Used framework 2.7.2 prompt/review/proportionate-proof guidance and Rust 2.0.0:
API-02/03,TD-02/03,EH-01,CA-01/02/07,CLI-27 and anti-pattern index/summary. Applied
owned identity/paths, recoverable input failure, actual ownership and stream
separation; no async/runtime/library substitutions.

Reproduced native gates on the actual source checkout. For the identified boundary
regressions, extracted a git archive of this exact commit into
`/tmp/oxurack-crc-arc07-slice02/witness`, verified target files byte-identical,
and **appended tests only**. This permits private counter tests without editing
the implementation worktree or exporting test controls. Public cases use the real
facade and fixtures; the large-remove case removes 1100 actual incident cables.
[Exact appended patch](artifacts/crc-initial-regressions.patch) and
[raw observations](artifacts/crc-initial-observations.txt) preserve the method and
failures. The patch is a regression specimen, not a product validator or repair.

## Findings — actual defects, P2

Paths/line numbers below are relative to the source checkout at 10270f9.

1. **F-01 — retirement and initial-empty identity are wrong** (SO-02).
   `crates/oxurack/src/lifecycle.rs:197–216` sends the retirement prefix through
   `publish_staged(lifetime,0,...)`, which applies the candidate envelope to it.
   Real load→300 samples→stop/drain→replace yields retirement `(sample 0,lifetime 2)`;
   expected `(300,1)`, followed by candidate `(0,2)` in the same batch.
   `crates/oxurack/src/observation.rs:249` also initializes lifetime 1 rather than0: reset of a new
   empty facade reports1. Both regression assertions fail at this candidate.
2. **F-02 — structured CLI grammar differs from directive14** (SO-04/05).
   `crates/oxurack/examples/rack_live/control.rs:511–526,868–930,1001–1019,1108–1119` uses dotted
   selectors, colon transforms, raw strings, comma/semicolon splitting and word
   tag lists instead of typed RON tails. Actual `label set rack description
   "hello world"` stores quote characters; `notes ["alpha", "beta"]` becomes one
   literal string; tags/search agree only because both store/query the wrong
   bracket/quote text. The approved Affine RON command is rejected. Most seriously,
   `scope-select [("lfo_main", "bipolar_out")]` exits1 through owner error rather
   than executing or recovering. Ordinary scalar/path tails must remain unchanged.
3. **F-03 — session view/memory is absent** (SO-04).
   `crates/oxurack/examples/rack_live/control.rs:505–507,565–618,1122–1142` passes the startup path and reconstructs
   preferences from the current capture. Actual configured 64-record/LFO capture→
   unload→load the same fixture becomes 100000-record/MIDI-only; loading a different
   fixture still prints the startup path. Empty status only says snapshot failure.
   Scope fallback treats every failure as a selector error instead of preserving
   the allocation/other-failure distinction. Required SessionView was not supplied.
4. **F-04 — live staging overflow silently loses positions** (SO-02/03).
   `crates/oxurack/src/observation.rs:432–458` drops emitted count/positions and republishes only
   the retained payloads. `crates/oxurack-core/src/observation.rs:169–172` retains cumulative count
   across packet drains. A real valid LFO fixture with 1100 modulation cables loads;
   removing LFO emits 1101 changes, retains 1024, but reports no gap. The cursor was
   at1130; expected gap `[1130,1207)` and final sequence2230. Publication must reserve
   all 1101 positions rather than renumbering the surviving suffix.
5. **F-05 — exhaustion leaks into unrelated contracts** (SO-02/03/04).
   `crates/oxurack/src/observation.rs:282–286` checks exhaustion before cursor ownership: a foreign
   reader gets CounterExhausted rather than WrongFacade. Test fails. Restart reads
   origin from `observation.current` (`crates/oxurack/src/lifecycle.rs:108–113`), which stops updating
   after exhaustion: load fileA→exhaust→load fileB→restart incorrectly restores A's
   origin in authoritative LoadedIdentity. Test fails. Core's boolean unavailable
   state also erases CableId versus StagePosition distinction (source inspection;
   no public near-u64 cable run claimed). Initial `watch on` propagates observation
   failure as a terminal owner error; it needs the same explicit disable/reply
   boundary as later watch reads. Fix within the existing terminal-observation
   contract; no new failure-containment subsystem.

## Remaining proof / intake disposition

**E-01 — required integration evidence incomplete, not a separately reproduced
product defect.** CC explicitly did not supply the issued 200+1000 live musical
control and nonempty 2000-sample independent saved replay. Its10 observation tests
also leave typed-reader compatibility, dirty retirement, multi-incident removal,
public mutation continuity after exhaustion and watch-failure/backlog combinations
partly or wholly unproved. Complete the named real tests, reusing existing helpers;
passing unit totals and two CLI traces do not substitute for these claims.

**E-02 — initial intake remains partially attested.** The ledger says not every
required read extent was recorded and does not claim complete re-reading. CRC
cannot reconstruct pre-edit reading or infer comprehension from green gates.
F-02/F-03 also show the delivered readback did not result in the binding CLI/view
contract. Preserve this initial limitation. Correction 01 requires complete,
source-cited forward intake for its bounded manifest before dependent edits;
no fabricated historical receipt and no separate ceremonial intake-only iteration.

## Reproduced checks and limits

[Validation matrix](artifacts/crc-validation-results.tsv); raw native logs at
`/tmp/oxurack-crc-arc07-slice02/`:

- Core 467 passed/4 groups; graph 69/3; facade all-target default 227/21 and
  no-default 225/21. Existing no-default unused-mut remains visible.
- Both example builds, make lint, strict all-target Clippy, warning-denying docs
  and source diff check pass. Dependency delta is only the permitted ron edge.
- Restricted `make test` exit2: RT 146 passed,4 CoreMIDI initialization failures,
  3 ignored. Unchanged authorized host retry exit0:36 groups/1063 passed/0 failed/
  3 ignored, including RT 150. Block0.1.6 advisory retained.
- Five regression tests compile and fail as described:2 inline private-boundary
  assertions and3 public-path assertions. These are failed acceptance checks,
  not gate passes. The first archive setup used an unsupported Python keyword;
  corrected extraction succeeded without changing source.
- Actual stdin-open default/no-default EOF and dirty SIGINT runs exit0 with 4 MIDI
  rows each, including note-off/CC123/CC120. Replies/watch stay on stderr. A first
  0.6s EOF attempt produced 0 rows at 131 samples; preserved as inadequate musical
  evidence, then repeated with a wait for actual note output. No hardware claim.
- Fresh finite MIDI2000:13 rows/hash
  `98e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b`.
  LFO10000:70 rows/hash
  `988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c`.
  These prove static preservation, not missing session-edit composition.

## Row walk and return

| Row | Disposition | Reason / next evidence |
| --- | --- | --- |
|SO-01|open|Actual 21-record order/basic aliases reproduce; complete owned-field/equal-write/independent typed-reader proof in correction; changed packet transfer requires recheck.|
|SO-02|open|F-01/F-04/F-05 and missing dirty-removal/failure interaction checks.|
|SO-03|open|Large candidate/ordinary eviction tests pass, but F-04/F-05 break live overflow/error semantics; current counter tests are private Journal-only.|
|SO-04|open|F-02/F-03/F-05; ordinary EOF/SIGINT/native/fairness gates work, remaining combined writer/backlog/cleanup proof required.|
|SO-05|open|F-02 corrupts typed input; E-01 leaves musical current-session/persistence proof incomplete.|

What worked: actual producer staging preserves ordinary interleaved load order;
private failed candidates and surviving parallel cable identity have useful real
coverage; native gates, ordinary cleanup and static musical fixtures reproduce.
CC disclosed gaps and retained restricted failures honestly. Preserve that work.

Bubble-up: in-scope correction, no architecture/scope change. The 2.7.2 planning
refresh remains appropriate: finish the promised usable session through existing
entrypoints and checks. No note schema/editor/controller/transport work is added.
Accepted01/P-07 and earlier arc evidence retain original revisions/dates; no newly
accepted SO rows. Arc07/project rows stay open;05 remains held behind 02 acceptance
and its own design/entry conditions. CRC issues
[iteration01](cc-prompt-iteration01.md); Duncan relays, CC repairs, CRC reviews.
Artifacts are this record, the test-only patch/raw receipts/matrix above, plus the
preserved CC report/ledger and source runbook/fixture. No new permanent tool.


## Correction01 independent review — 2026-10-15

### Candidate and result

Reviewed source `4e450c06fe8af9813884ce05f74beb334ab6b310`, parent10270f9,
and CC planning `4209ecbbe88fb2513a3601ca90847a4ec3802868`. Issued iteration01
SHA256 `23ef90ce97d13cf12a7a2573a4efca82bbf29fc5d650079132181d68f013bf41`
is unchanged. Source/planning/main clean at intake; main remains cd3119c.
Inspected all nine changed source paths against the ten-path correction allowlist;
lib.rs changes are test-only, optional session.rs was not added. No unauthorized
dependency/fixture/core-emitter/graph/engine/Scope/playback changes.

**SO-01 and SO-02 accepted at this revision/date.** The five original compiled
regressions now pass: empty lifetime0, retirement at actual300/1 then new0/2,
live1101-emission removal with exact[1130,1207) gap/final2230, WrongFacade before
exhaustion without cursor mutation, and authoritative B origin after
A→exhaust→load B→restart. Existing native tests reproduce failed candidate privacy,
same-name lifecycle boundaries, parallel IDs, real direct/command aliases and
mutation continuity. This is progress in the existing design, not a redesign.

Independently appended one actual fixture test: the literal21 owned payloads
include exact values/previous/source, labels/ports/cableID1/occurrence0/transform,
PatchLoaded stem/origin/counts; every sequence/batch/lifetime/sample/final marker
is checked. After public reads, two independent Bevy typed cursors both see their
unchanged2 module/4 parameter/1 cable/13 label/1 summary messages. A subsequent
real core setter still works after removing the optional staging resource; both
typed readers see the additional parameter message. Core/graph suites also pass.
This completes the previously missing SO-01 proof without another CC assignment.

### Remaining items — bounded correction02

Paths/line numbers are at4e450c0. These are already assigned requirements.

- **F-05 residual, P2: first terminal cause overwritten (SO-03).**
  `crates/oxurack/src/observation.rs:260–261::mark_unavailable` assigns Some(counter)
  unconditionally. A compiled test causes real sequence exhaustion through publish,
  then a staged CableId failure: expected Sequence, actual CableId. Fix the shared
  setter to retain its first value, not only one caller's guard. No playback defect
  or natural near-u64 run claimed. Original first-failure requirement applies.
- **Public enum policy omission, P3 (SO-03).** PatchOrigin43, ObservationStart115,
  ObservationCounter148, TagMatch199 omit the originally prescribed non_exhaustive
  attributes. Mechanical addition with the two required external SessionView match fallbacks
  in control.rs; no new enum/schema or API audit.
- **Gap recovery guidance omission, P3 (SO-04).** `control.rs:838–844` prints exact
  gaps and watch off/on, but omits directive14's status/cables/label current-state
  recovery guidance. Actual1100-Clock load/EOF emits1024 retained records with
  gap[31,110), final Reset and exit0; bounded shutdown itself works. Add the help
  text and test actual flush_watch rather than a detached formatter.
- **E-01 residual, missing prescribed test variant (SO-05).** The real continuing/
  save-replay test atcontrol.rs:2533–2776 now has adequate full nonempty MIDI/Scope
  comparisons, independent original-Patch reference and untouched negative control.
  However, it omits specifically assigned TM write_probability0.25 in subject,
  direct control and independent reference (all remain fixture0.5). Add that edit
  and real getter/saved-value assertions, preserving the useful existing test.
  No TM production defect is reproduced and no engine changes are needed.

[Correction02](cc-prompt-iteration02.md) permits only observation.rs and
rack_live/control.rs. Source-grounded snippets, exact real tests and native gates;
no further architecture question, investigation or broader proof campaign.

### Fresh validation and attempts

[Matrix](artifacts/crc-correction01-results.tsv),
[appended test-only patch](artifacts/crc-correction01-regressions.patch) and
[raw/excerpted observations](artifacts/crc-correction01-observations.txt).
Full temporary logs: `/tmp/oxurack-crc-arc07-slice02-correction01/`.
The pinned witness archive contains production bytes from4e450c0 and only appended
CRC tests; the actual implementation checkout remains unchanged.

- Core468 passed/4 groups; graph69/3; facade all-target default236/21 and
  no-default234/21. Both example builds, lint, strict all-target/all-feature
  Clippy, warning-denying rustdoc and source diff check pass.
- Restricted make test exit2: RT146 passed/4 known CoreMIDI initialization failures/
  3 ignored. Unchanged authorized host retry exit0:36 groups/1069 passed/0 failed/
  3 ignored, including RT150/0/3. Existing block0.1.6 and no-default unused-mut
  diagnostics remain visible; nothing suppressed.
- Private archive probes2 passed/1 failed: original foreign-cursor and origin
  regressions pass; new first-cause regression fails as above. Public archive
  probes4 passed, including the three original public regressions and literal
  payload/independent typed-reader/core-without-staging test.
- One CRC test-oracle error is preserved: initial PatchLoaded name expected full
  path; actual established loader uses file stem session-observation. Corrected
  test-only expected value to that contract, then all four public probes pass.
  This is not a product defect. Both failed attempt and passing final output remain.
- Actual stdin-open default/no-default sessions, separate EOF and dirty SIGINT
  runs all exit0, each produces4 MIDI rows including note-off/CC123/CC120.
  Typed RON notes decode to alpha/beta, Affine patch/unpatch works, malformed
  input recovers,64-capacity/selectors survive reload, other fixture fallback and
  current origin/empty status/rejected play/failed load are truthful. MIDI stdout
  and diagnostics/watch stderr remain separate. No endpoint/listening result.
- The real1100-Clock shutdown backlog case above verifies1024 records, gap and
  bounded termination, exposing only the missing recovery text.
- Fresh MIDI2000:13 rows, SHA256
  `98e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b`.
  Fresh LFO10000:70 rows, SHA256
  `988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c`.
  Static preservation is distinct from the remaining exact TM-edited test variant.

### Intake disposition, row walk and bubble-up

**E-02 remains a process failure.** CC discloses that some required clipped text
was recovered after edits began. Pre-edit contract readback does not establish
complete prior receipt; later reading cannot repair the order. Preserve both
attempts' actual timing. No ceremonial intake-only iteration or discard of valid
product evidence. Correction02 requires single-file bounded contiguous reading
and recovery before dependent edits, in the existing ledger. Carry the repeated
clipping/order issue to CDC's closing retrospective; it is not a new design gate.

| Row | Current disposition | Evidence / precise residual |
| --- | --- | --- |
|SO-01|done — reproduced at4e450c0/2026-10-15|Literal21 owned payloads/envelopes, independent typed readers, core without staging, native producer/graph/alias suites.|
|SO-02|done — reproduced at4e450c0/2026-10-15|All original transition/live-removal/origin regressions pass; actual lifecycle/candidate/parallel/native integration tests pass.|
|SO-03|open|Independent cursors/gaps/counter ownership reproduce; first terminal cause still overwritten and four prescribed attributes missing.|
|SO-04|open|Actual typed commands/session preferences/fairness/cleanup/default-no-graph sessions and bounded final backlog reproduce; add prescribed gap recovery guidance.|
|SO-05|open|Current tags/labels/save/control/replay and static hashes reproduce; add the exact TM.25 edit to the existing three-way musical setup.|

Retain accepted SO-01/SO-02 evidence at its actual revision/date after checking
the next diff's applicability; never relabel receipts as rerun. Other fresh passes
are useful scoped evidence, not whole-row acceptance. One correction executed of
five; correction02 issued/not executed. Slice02 and both Arc07 composition rows
remain open; Slice05 remains held. P-07 and earlier accepted arcs/LC rows unchanged;
P-01–P-06 remain open. No architecture/scope/roadmap amendment or source repair.
User-facing docs already ship with the candidate; this delta needs only the real
gap diagnostic, no new runbook project. CDC retrospective follow-through remains
pending until performed. Duncan relays correction02; CRC reviews its return.


CRC packet checks before issue: source/main tips and clean state rechecked;
original/iteration01 prompt hashes unchanged; all five criterion/Verify/significance/
origin cells unchanged; exact two-done/three-open disposition; local links resolve;
LF validation matrix has23 checks; test-only patch applies to4e450c0 without source
edits. Exact11-path planning scope and staged diff whitespace checks pass.
Correction02 SHA256:
`77a6f9e9e7ee3c5e5ddb3ad1975118a79b997928a435ee49294db1123b7ffa7e`.
