# CRC review — Arc07 Slice02 session observation

2026-10-15. Sofie/CRC, Three-Contributor Workflow, Expedited Mode.
**Verdict: changes required. SO-01–SO-05 remain open.** Initial return reviewed;
correction 01 is issued, none executed. No source repair, slice/arc acceptance,
merge or MIDI endpoint operation by CRC.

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
