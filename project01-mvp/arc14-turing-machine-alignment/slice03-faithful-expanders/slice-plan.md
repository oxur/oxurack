# Arc14 / Slice03 — faithful Pulses and Volts

Version 1.2 — 2026-10-30. Status: CDC review02 accepts all ten rows at91844b3;
closed,1/5 corrections executed. CDC owns design and independent review;
historical CC proposals/review01 remain preserved below.
Whole-arc Two-Contributor authorization e248ad5 and [arc plan](../arc-plan.md)
remain binding. Source input 0d5259e3e511bbeb6487044c373cd70e2a16a60c; prior Slice02
acceptance/retrospective in planning ab2795d3a9b639ace0fac22b2c4ef83148636118.

## Runnable outcome and boundaries

A musician can inspect, cable, edit, save and replay seven true Pulses stages,
four specified conjunctions and a five-weight raw Volts signal in the existing
Clock/LFO/TM/MIDI rack. Optional Volts-to-note conversion is an explicit software
policy. Resolve TM-04/05 and contribute to TM-17/18 without changing accepted core,
main quantization, RNG, old auxiliary outputs, lifecycle or five-phase timing.
No new module/scheduler/ontology/device operation, checkpoint or general verifier.
Only this detailed slice is opened; Slice04 remains the next arc-level scope.

## Resolved expander/public/saved contract

These are CDC engineering decisions under e248ad5/arc-plan, not new Operator
answers. No still-binding public promise requires a legacy bridge or new approval.

- Add exported passive `#[non_exhaustive] PulsesOutputs` with public
  `stages: [bool; 7]`, `and_1_2`, `and_2_4`, `and_4_7`, `and_1_2_4_7`.
  Derive Debug/Clone/Copy/Default/PartialEq/Eq. Add
  `StepOutputs.pulses_mk2: PulsesOutputs`, `volts: f32`, `volts_note: Option<u8>`.
  Stage1 is newest register bit0; stage7 is bit6. Each stage and conjunction is
  masked by sampled clock, including initial/read/reset/low observations. Reading
  does not advance register/RNG. Bit7 is not one of the seven Pulses outputs.
- Preserve old `pulses[6]` and `pulse_1..6` as the unclocked adjacent-pair software
  auxiliaries. Preserve existing held `gates[8]`, dividers and secondary quantizer.
- Store five private weights, initially `[1.0; 5]`. New public methods only:
  `volts_weights() -> [f32; 5]`,
  `try_set_volts_weights([f32; 5]) -> Result<(), ValidationError>`,
  `try_set_volts_weight(usize, f32) -> Result<(), ValidationError>`.
  Do not add silent void setters for this new API. Strict finite inclusive 0..1,
  no clamp; index0..4, checked before value. Bulk validates all in ascending order
  before mutation. Add matchable index-only variants `InvalidVoltsWeightIndex`,
  `NonFiniteVoltsWeight`, `VoltsWeightOutOfRange`, each `{ index: usize }`;
  preserve ValidationError Eq. Private validated fixed array plus shared private
  validation is sufficient here; no public generic configuration platform.
- Raw `volts` sums active bit0..4 weights in ascending stage order using f32
  addition and divides by fixed `5.0`. It never divides by active weight/count,
  never depends on clock/scale/root/range, and never draws RNG. Bits5..15 do not
  contribute. Finite weights bound raw0..1. This models the equal-resistor
  summing relationships; it claims no measured pot law, calibration, saturation
  or electrical voltage. Reset preserves configured weights and clears raw to0.
- `volts_note` uses the main quantizer on `(volts * 255.0).round() as u8`.
  It is None until the same first tick/move musical validity as `note`, and None
  after reset. Some(0) is valid. Held raw Volts remains visible before validity
  and at clock low. This convenience is downstream software, not hardware Volts.
  Weight edits cannot change the original main note/DAC/register/noise/RNG.
- Add rack Gate outputs `pulse_stage_1`..`pulse_stage_7`, `pulse_1_2`,
  `pulse_2_4`, `pulse_4_7`, `pulse_1_2_4_7`; Float `volts`; Raw `volts_note`;
  Gate `volts_note_valid`. Total51 ports =6 inputs/45 outputs. Keep delayed
  publication: Consume captures current readout; next Produce publishes all45.
- Add canonical Float parameters `volts_weight_1`..`volts_weight_5`, default1,
  strict finite0..1, corresponding to bits0..4. No weight CV. Sixteen canonical
  parameters,17 getter/setter entries including old p alias. Full candidates
  validate before entity/state mutation; actual direct registered setters and
  facade failures preserve pending outputs, controls, time, MIDI and Scope.
- Save all five configured weights via getters. Existing marked mk2-v1 patches
  omitting weights default to1; round trip emits them. New weighted files are
  rejected by the older02 loader as unknown parameters. Existing meaning is
  unchanged: retain crate0.2.0, marker mk2-v1, same portable RNG mapping. Document
  the additive expander revision and old-consumer boundary; no silent repurposing.

## Primary source and pre-fix evidence

Original audit directory is authorized read-only and remains untracked. Pinned
Pulses XML 1c127c88dcfc28beadcd21112bba602af2d16a8e has BIT1/2 into IC1.C,
2/4 into A,4/7 into D, and C/D into B (four-way). Seven inputs are already
clock-masked backpack pulses. Pinned Volts XML
46d76d2fc71a03f4059c55491a8d4a7294ce1fee has GATE1..5 to VR6..2, grounded
ends and wipers through equal10k paths into SUM; two inverting stages. Main
backpack ad812bba9c28e91fdcb269df54e30a257cfe9c7e identifies newest QA/bit0.
The audit evidence/05-schematic-nets.txt Pulses/Volts sections234–375 were re-read
and decisive XML nets queried before issuance. No new hardware audit is assigned.

CDC reproduced assigned TM04/05 on an immutable archive of accepted0d5259e:
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc-pre03-2tysb3m4/`.
Actual public force clocks construct word0001 (old six pairs allfalse, stage1
should be true),0003 at clocklow (old pair1 true, actual pulses should be false),
000a (old pairs allfalse, actual2&4 true),0015 (secondary note40→39 under scale/
root edit while DAC21 unchanged; no five-weight raw output). Locked offline run0.
Earlier same probe47b8f9c retains its original source/date; first unsupported
TarFile.filter failure was corrected by checked extraction, never hidden.

CDC independently verified module seed42/tm_main =d297774fe583e193; actual accepted
engine initial a41c and ForceOne words/velocity match the literal recipe in prompt.
Prospective new output arithmetic is independently computed, not preclaimed as
implemented. Source/quantizer intake and clipped broad-read recovery are explicit
in prompt readiness; no claim of flawless historical intake.

## Evidence and execution

[Ledger](ledger.md) is the ten-row open set; [immutable CC prompt](cc-prompt.md)
contains exact source recipe, falsifiable witnesses, reading manifest and gates.
CC owns source/index and only this slice's execution notes/closing report during
its serial handoff. CDC owns independent `cdc-verification.md` after stable return,
then row disposition/close/bubble-up and separate retrospective. No self-acceptance.
Native default/rack/MIDI/serde/allfeatures, core/graph/facade both modes, examples,
make lint/test, strict Clippy/docs and diff gates are fresh after last source edit.
Restricted CoreMIDI failures and identical authorized host retry remain separate.
Actual two-instruction-architecture output measurement on this one host is bounded
proof, not 32-bit/cross-host/full-LFO portability. No MIDI endpoint action.

## Author readiness before issue

CDC checked actual production engine/readout, quantizer arithmetic, complete rack
candidate/spawn/publication/setter/getter definitions and facade complete-output
helpers; actual example/fixture/seed/clock contracts; primary nets and current
native gate commands. Consequential policy, exact external path and independent
positive/negative oracles are resolved. Existing integration reference is retained
as integration; pure truth tables and literal new route distinguish wrong models.
No unowned source repair or new investigation is needed. A roughly ten-row local
addition fits the existing architecture; ordinary helper factoring is CC's choice.
Estimated required intake is tens of thousands of tokens, mostly established
skill/source sections; exact available context capacity is not reported. CC reads
declared required sections in bounded groups, records extents and carries compact
state across normal compaction with headroom before edits. No skimming or invented
full-file extent replaces required sections; report actual sizing conflict. No invented no-compaction constraint.


CDC intake limit: a broad quantizer cat and broad cross-file symbol searches
clipped during03 preparation. The omitted quantizer430–850 and851–1065 and
engine713–812/lifecycle symbol extents were recovered before issue; no product
mutation occurred. This repeats the bounded-read difficulty recorded in02; hashes/receipts
are not substituted for comprehension. Later recovery is not backdated flawless
intake. The first engine-path lookup used a nonexistent shorthand directory;
rg located the actual crate before source reads, with no source mutation.

## Version history

- v1.0 —2026-10-30: issue next runnable expander slice after all10C acceptance.
  All ten rows open,0/5 corrections; no finding/arc closure inferred.


## CC execution receipt (2026-10-30)

CC completed the bounded implementation against source commit
`f96c7855b92def9b105007e86ca5c8539cf7a193`. Ten rows are proposed-done only;
all remain open pending independent CDC reproduction and disposition. The exact
feature, aggregate, restricted/host `make test`, strict lint/docs, architecture,
compatibility, live/save/fresh, failed/retried command and chronology receipts
are in `artifacts/cc-initial-execution.md`. The source tree was clean after the
exact-path commit. W-only execution records are committed separately; original
protected audit remains untouched. CC returns ownership to CDC after that
planning commit and performs no later source or planning writes.

## CDC review01 / correction01 — 2026-10-30

[Independent review](cdc-verification.md) accepts E02/E03/E04/E06/E08 at f96c785;
E01/E05/E07/E09/E10 open. Actual pure/native/host37summaries1113/0/3 and4608-row
primary arithmetic proof pass, old15/78 hashes remain. Current make lint fails
final lifecycle formatting, and frozen external and_* consumer fails4E0609.
New saved test lacks required played-save1000 continuation/2000 fresh proof;
failed-edit-only facade preservation and affected docs/retained log inventory need
bounded repair. [Correction01](cc-prompt-iteration01.md) preserves all supported
proof and exact contracts, no new runtime design/scope. Version1.1 records actual
review/assignment, not CC self-acceptance or Arc14 closure. Subsequent CC execution
notes must preserve original claim/failure chronology and actual source dates.

## Correction01 execution note — 2026-10-30

Correction01 repaired the exact public `and_*` conjunction API, preserved the
rack/CSV `pulse_*` schema, restored actual public failed-edit-only facade
continuation evidence and actual played-save/1000 continuation/2000 fresh-child
replay with the independent original-LFO Patch and three rewires, corrected the
affected docs, and completed the final formatting/lint gates. Source commit:
`91844b3b478753bc42c4c7369e4b910b8d9de74b`. Exact populations, gate outcomes,
retained restricted/host retry evidence and raw `/tmp` paths are in the appended
correction01 execution receipt. CC proposes the five previously open criteria
for independent review; accepted f96 evidence remains as recorded pending CDC's
applicability decision. No ledger row is self-accepted and all six Arc rows stay
open. This is correction01 of five and does not open Slice04.

## CDC close / bubble-up — 2026-10-30

All10 E rows accepted91844b3b478753bc42c4c7369e4b910b8d9de74b; CC execution
planning5212c29. [Review02](cdc-verification.md) independently reproduces full
current gates, fixed external API, complete failed-edit/live-save/fresh proofs,
4608 primary architecture rows and finite/live evidence. Five review01 rows retain
f96 source/date with exact unchanged arithmetic/input/dependency/phase rationale.
Current host1114/0/3 after restrictedRT146/4/3; facade249/247; lint/strictdocs pass.
Historical stale counts/pin and absent/truncated logs are explicitly qualified,
not rewritten. [Separate retrospective](cdc-retrospective.md) covers both CDC/CC
mistakes, useful proof and follow-through. TM04/05 done;14of18 done, remaining
TM15–18/all6arc rows open. Next prepare only04 under whole-arc authoritye248ad5.
Stop at Arc14; no Arc07/05, main integration, release, push or endpoint action.
Version1.2 records actual closure without changing original criteria/history.
