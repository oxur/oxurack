# Arc14 / Slice03 verification ledger

Opened2026-10-30 before implementation. Current CDC review02 accepts all ten rows
at91844b3; closed,1/5 corrections executed. Five rows retain f96/date proof
with unchanged-input applicability; five repaired rows are current91844b3 proof.
The prior CC10/10 proposal is preserved in its receipt, not acceptance.
CC proposals do not close rows; CDC independently verifies stable source.
Accepted input0d5259e and planningab2795d. No prior03 acceptance exists.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E01 | Seven stages and four actual conjunctions match primary clocked truth | All256 first bytes × high/low through actual public engine; explicit0001/000a/0003-low and bit7-only counterexamples | correctness-grade | TM-04/17 | done | [CDC review02](cdc-verification.md),91844b3/2026-10-30. | Current independent correction proof; see exact row walk. |
| E02 | Five adjustable raw Volts weights use fixed normalization independently of quantizer | All five one-bit/one-weight, multi/zero vectors, ordered f32 bits, initial/reset/low and scale/root/range invariance | correctness-grade | TM-05/17 | done | [CDC review01](cdc-verification.md), f96c785/2026-10-30. | Retained f96/date after reviewed name-only diff; current gates corroborate. |
| E03 | Checked standalone weight API rejects invalid updates atomically | Index/type-free typed errors, NaN/±Inf/outliers and late bulk failure; getters/deep state and continued RNG/control agreement | correctness-grade | TM-05; accepted01 invariants | done | [CDC review01](cdc-verification.md), f96c785/2026-10-30. | Retained f96/date after reviewed name-only diff; current gates corroborate. |
| E04 | All51 rack ports and16 canonical parameters are wired through real phases | Complete45-output engine/adapter trace, initial/high/low/reset/move/pending behavior and all five getter/setters/defaults | correctness-grade | TM-04/05; propagation | done | [CDC review01](cdc-verification.md), f96c785/2026-10-30. | Retained f96/date after reviewed name-only diff; current gates corroborate. |
| E05 | Public rack/facade candidate failures preserve the entire live state | Spawn/setter/facade wrong type/range/nonfinite errors, complete candidate/output/pending/observation/time/Scope/MIDI and nonempty continuation controls | correctness-grade | Atomicity; TM-05 | done | [CDC review02](cdc-verification.md),91844b3/2026-10-30. | Current independent correction proof; see exact row walk. |
| E06 | New actual wired fixture delivers discriminating musical records and live edits | Clock/LFO/TM true2&4/Volts/MIDI literal prefix; weight edit, cable rewire, actual target Scope/MIDI, untouched negative control, cleanup | correctness-grade | TM-04/05/17 | done | [CDC review01](cdc-verification.md), f96c785/2026-10-30. | Retained f96/date after reviewed name-only diff; current gates corroborate. |
| E07 | Configured weights save, continue and fresh-process replay through public APIs | All5 typed values/default migration/version rejection; full nonempty1000 continuation and2000 fresh MIDI+Scope against independent original-Patch reference; no command-ack tick | correctness-grade | Persistence/lifecycle; TM-05/18 | done | [CDC review02](cdc-verification.md),91844b3/2026-10-30. | Current independent correction proof; see exact row walk. |
| E08 | Portable production traces include actual new outputs without altering old engine meaning | Versioned golden word/weight bits and arm64/x86-64 executed CSV equality under default/mixed/one-weight cases; preserve old main/RNG/15+78 fixture traces | correctness-grade | TM-16 partial/17 | done | [CDC review01](cdc-verification.md), f96c785/2026-10-30. | Retained f96/date after reviewed name-only diff; current gates corroborate. |
| E09 | Usable examples and explanations match actual hardware/software boundaries | Pure mk2-core --volts-weights validation/data, real rack fixture/runbook inspected/run offline; docs count/mapping/saved compatibility corrected together | correctness-grade | TM-18 partial | done | [CDC review02](cdc-verification.md),91844b3/2026-10-30. | Current independent correction proof; see exact row walk. |
| E10 | Required gates and honest reproducible return are complete | Fresh native/feature/host/lint/strict-doc/example checks; exact commits/commands/exits/log population/hash/source and retained evidence rationale | correctness-grade | Whole assigned slice | done | [CDC review02](cdc-verification.md),91844b3/2026-10-30. | Current independent correction proof; see exact row walk. |

## CC execution notes

See `artifacts/cc-initial-execution.md` for exact source/read chronology, the
CDC-authorized lifecycle-oracle exception, gate attempts and outcomes, retained
failures, scope limitations, and proposed evidence mapping. Source commit:
`f96c7855b92def9b105007e86ca5c8539cf7a193`. W execution-record commit is
`79a5e3e5cdc7f1a1f4871fdcbe61ad0b30dbf62e` (execution receipt); final W HEAD is
reported by CC. These statuses are proposals, not acceptance.

CC records actual bounded required reads, pins, gaps/recovery and source-cited
contract readback here BEFORE source edits. Then implementation/gates/failed
attempts and proposed row evidence, never independent acceptance. Final receipt
must identify actual source commit and separately scoped planning commit.

## Ownership and protected inputs

CDC issues the immutable prompt then serially transfers S/index and only D's
ledger execution notes, slice-plan execution notes, closing-report and explicitly
justified artifacts. Original audit and prior prompts/reviews remain read-only.
All6 arc composition rows and TM15/16/17/18 remain open regardless of this child.

## Current CDC assignment — 2026-10-30

Five supported rows are independently done at f96c785, five open. The immutable
[correction01](cc-prompt-iteration01.md) repairs the fixed and_* Rust field names,
actual failed-weight facade isolation,1000 played-save continuation/2000 fresh
full Scope/MIDI, affected docs and final formatting/receipts. No arithmetic,
fixture, RNG, dependencies, phase or arc scope change;0/5 executed before return.
Initial CC source/records/claims and all failures remain historical, not rewritten.

## CC correction01 pre-edit readback — 2026-10-30T10:40Z

Assignment identity was recomputed before edits: the immutable correction01 is
193 lines, SHA-256 `71ead76d1d35adb9a1ac2f2491a846cc84ab6f88c78b0ad69913d09a96ae2466`;
W is `3312be334991000ae9d8b2a41cf2bcfe2fd9029f` on `planning` with only the
original protected untracked audit directory, S is clean at
`f96c7855b92def9b105007e86ca5c8539cf7a193` on
`codex/oxurack-module-behavior-installation`, and protected main remains
`cd3119ca7ca3884d4d6705904cb1dc42f9d87bad`. No W or S source edit preceded this
record. The full active correction, slice plan (163 lines), ledger (50 lines),
CDC review01 (116 lines), initial CC prompt (272 lines), initial closing report
(32 lines), and initial execution receipt (133 lines) were read in bounded,
contiguous outputs. The original prompt, review and audit remain immutable.

Current applicable governance read in this context: collaboration-framework 3.0.1
entrypoint and canonical Autonomous/Two-Contributor methodology; project-management
README, canonical planning/iteration and execution handoff sections; work-verification
entrypoint and all five guides; testing entrypoint, testing discipline and
validation-gates guide; engineering-methods guide07; Rust entrypoint and complete
named EH-01/EH-04, TD-05/TD-07, API-02/03/04 and CLI-27 patterns. The governing
contracts keep these edits inside the current five-row correction, preserve the
remaining four correction opportunities, require CDC's independent disposition,
and reserve external actions and other slices. EH-01/EH-04 support typed,
recoverable library validation; TD-05/TD-07 permit the fixed passive public
record while preserving its approved `#[non_exhaustive]` extension boundary;
API-02/03/04 and CLI-27 are unaffected beyond preserving the existing caller
surface and structured CSV/stdout versus diagnostics/stderr.

Source extents read before dependent edits (all at S `f96c7855`):

- `outputs.rs` complete, 89 lines; `engine.rs` 1–180, 410–620, 1010–1310,
  including configured-weight getter/setters, indexed validator, nonadvancing
  output builder and all expander truth/weight oracles.
- `rack.rs` 1–175, 760–1145, 2240–2390, 4180–4380, covering output entities,
  config defaults, spawn schema, delayed Produce/Consume, initial/full output
  publication, expected-output helper, affected field constructors, and
  phase/atomicity tests. The adapter's string constants/port and serialized CSV
  names are distinct from the public Rust fields.
- `mk2-core.rs` complete, 164 lines, including five-value parsing, validation,
  public engine application and all CSV/header writers. `tests/expanders.rs`
  complete in contiguous 1–180, 181–360 and 361–471 reads.
- `tests/turing_machine.rs` 1–340 for the 45-output facade oracle and helper;
  1145–1485 for the complete public invalid-load preservation case and callees.
  This is the actual home of the prompt's `turing_machine.rs` helper/test; no
  corresponding `crates/oxurack/src/turing_machine.rs` exists. The full test
  carries complete snapshot/patch-info/time/Scope/MIDI/observation checks and
  actual 1000-sample continuation after rejected public loads.
- `tests/lifecycle.rs` 1088–1410 for the live edit/save/restart comparison and
  full expected-Patch construction; the existing five typed default insertions
  and their surrounding independent Patch oracle were read at 1128–1185.
  Only this existing test's already-authorized insertion may be formatted.
- `observation.rs` 95–215 and 240–325, 470–505 for public cursor/page/gap
  types, `Now` positioning, bounded reads and facade call behavior; `scope.rs`
  76–116 for mixed signal/MIDI capacity, overwrite count and record iteration;
  `lib.rs` 350–430 and `persistence.rs` 100–175, 310–340 for sample/Scope and
  snapshot/save nonadvancing behavior used by the real facade route.
- Root README lines 230–370 and module README lines 1–150 were read for the
  saved-configuration, Scope, current expander, live rack and user-facing
  boundaries. Exact affected field references were searched across all S Rust
  files; they are limited to `outputs.rs`, `engine.rs`, `rack.rs`, `mk2-core.rs`
  and `tests/turing_machine.rs`. `expanders.rs` has no direct PulsesOutputs
  field access. Public rack/fixture/CSV identifiers remain `pulse_*`.

Contract readback: the four public `PulsesOutputs` fields become exactly
`and_1_2`, `and_2_4`, `and_4_7`, `and_1_2_4_7`; arithmetic, stages, old
adjacent-bit outputs, rack ports and fixture strings are fixed. Failed facade
weight setters must be tested through the actual public `Oxurack` path after
400 played samples and followed by an edit-free 1000-sample comparison, with
Scope/MIDI/observation/time/configuration state equal to a same-seed control.
The lifecycle test must save the actually played subject at sample 400 after
the weight edit, compare all three rewired routes and five typed values to an
independently built original-fixture Patch, prove the full 1400-sample
continuation (15400 selected signals plus 17 MIDI records, overwritten 0), then
load those saved bytes in a child at sample 0 and compare a complete 2000-sample
fresh replay (22000 signals plus 25 MIDI records) with an independently
constructed original-fixture final-weight reference. This is configured
replay from the original seed, not an engine checkpoint. The easy-to-miss
failure mode is allowing a snapshot-derived expected Patch or an LFO-only
reference to bless a wrong route/configuration, or saving at sample zero and
calling it played continuation. No such substitution is used.

Only after this readback may the named source and D records be changed. Source
mathematics, RNG/phase, dependency, fixture, port and serialization behavior
remain fixed; E02/E03/E04/E06/E08 stay independent f96 claims subject to review's
change-applicability decision, and E01/E05/E07/E09/E10 remain open until CDC
reproduces the returned candidate.

Additional exact documentation readback before edits: root README lines120–182
for the verified `rack-live` command vocabulary, lines314–365 for the full
expander finite/live/save/fresh recipe; module README lines238–417 for validation,
mk2-v1 migration/weight-default compatibility, mk2-core invocation, public
parameter/output and hardware-to-MIDI tables. Its current prose already states
the unmeasured analog boundary; the missing E09 facts are the precise public
`and_*` field names and accurate rustdoc relationship text. Root's fixture-backed
1000-sample finite command remains in place and will be executed, preserving its
actual nonempty events.

## CC correction01 execution and proposed disposition — 2026-10-30

Correction01 source is `91844b3b478753bc42c4c7369e4b910b8d9de74b`; detailed
scoped commands, test populations, failed attempts, exact `/tmp` raw evidence
locations, and archive-recovery chronology are appended to
`artifacts/cc-initial-execution.md`. The four public Rust conjunction fields
now match the frozen `and_*` consumer while rack/CSV names remain `pulse_*`.
E05 and E07 now carry the actual facade failed-edit continuation and actual
played save at400/continuation1000/fresh-child2000 populations specified by
correction01. The live run, docs, format, feature/strict gates, compatibility
and same-host two-architecture evidence are recorded there with limits.

CC proposes E01, E05, E07, E09 and E10 for CDC's correction review. E02, E03,
E04, E06 and E08 retain their existing CDC f96 dispositions subject to CDC's
change-applicability decision. No row status is changed here: all ten remain
open pending independent review of the stable correction source. The correction
is1of5; all six Arc composition rows and later correction budget remain open.

Source commit: `91844b3b478753bc42c4c7369e4b910b8d9de74b`. The exact W execution-note commit is included in the handback receipt. The original protected audit remains unmodified.

## Current CDC close — 2026-10-30

All ten rows done under [review02](cdc-verification.md), accepted source
91844b3b478753bc42c4c7369e4b910b8d9de74b/CCplanning5212c29,1/5 corrections.
E02/E03/E04/E06/E08 retain f96 actual source/date with explicit unchanged-input
rationale, not rebadged proof. Current host1114/0/3, facade249/247, final lint and
all required gates pass after the preserved restrictedRT146/4/3 failure.
Complete failed-edit and played-save/child populations now meet E05/E07.
TM04/05 done;14of18 total, TM15–18/all6arc rows open. Separate retrospective
and closeout complete. Older CC prose saying all ten open is historical proposal
wording; the table/current independent verdict governs. Prepare only04 next.
