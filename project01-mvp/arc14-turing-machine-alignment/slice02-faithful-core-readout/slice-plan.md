# Arc14 Slice02 — faithful core and main readout

Version1.4,2026-10-30. Status: independently accepted0d5259e,all10 C rows done;3/5 corrections executed.
Source input1210b64870ff2b314fee7b41b8c41ede568d8804 (accepted01), planningc64788d.
Whole-arc authoritye248ad5; framework3.0.1 Two-Contributor Autonomous/Expedited Mode.
CDC gpt-6.1-sol/high designs/reviews; CC gpt-6-luna/high implements; unknown actual
backend identities remain unknown. Accepted assignment cc-prompt-iteration03.md; initial cc-prompt.md immutable historical contract. No main merge,
push/PR/deploy/endpoint or Arc07/05. Main cd3119c clean/protected.

## Outcome and scope

Play one corrected16-stage loop with preserve/invert locks, physical lengths,
fixed DAC/raw normalization, independent clocked force-write and main pulse that
falls with clock. Standalone engine, actual ECS/facade/rack-live controls, current
fixtures/examples/save/version rejection and primary-derived tests ship together.
Primary TM01/02/03/06/07, affected16/17/18; TM04/05 and final15/16/17/18 stay03/04.
No second playback model, analogue simulation, VCV copying, async/global scheduler,
new signal ontology, broad audit, generic verifier or Arc13 checkpoints.

## Resolved musical/public compatibility contract

CDC decision2026-10-30 under e248ad5/approved arc-plan, not a new Operator answer.
One corrected engine, crate0.2.0, module marker `engine_version: String("mk2-v1")`.
General Patch.version remains1.0. Before any TM entity creation reject missing,
wrong-typed/unknown version. Live same marker is a no-op; another version rejects
atomically. Canonical getter/schema saves the marker. No legacy playback engine.
Retain old source/lock/trace at1210b64 and prior revisions, never promise its seed
produces the same performance under corrected semantics. A new version is necessary
for future semantic/RNG mapping changes. No global RNG policy or checkpoint work.

| Surface | Exact chosen contract |
| --- | --- |
| Register | bit0 newest; feedback bitL−1; next=((word<<1)|incoming)&0xffff; all16stages shift |
| Canonical CHANGE | `inversion_probability` q, finite/clamped0..1; q0 preserve/.5 fair/1 invert; software linear probability, not analogue panel calibration |
| Public methods | inversion_probability(), set_inversion_probability/try_set_inversion_probability, modulate_inversion_probability/try_modulate_inversion_probability; checked nonfinite rejects/no mutation, legacy void wrapper ignores invalid |
| WRITE | public extensible WriteMode Normal/ForceZero/ForceOne; set_write_mode()/write_mode(); configured String parameter `normal`/`force_zero`/`force_one`; override incoming bit on each clock/move, not immediate reset |
| Legacy probability | existing set_write/try_set_write map finite-clampedp→q=(1−p)/2. write_probability() is documented lossy max(0,1−2q). For q≤.5, modulate_write/try_modulate_write preserve legacy clamp(p+offset) then map. For q>.5, checked legacy modulation rejects with typed error/no mutation, void wrapper no-ops (nonfinite checked first). Old-API-only call sequences never enter that new regime. Use canonical modulation for invert operation. Standalone WriteKnob remains explicitly legacy keep/resample utility, not the corrected engine. |
| Physical lengths | public MK2_LENGTHS=[2,3,4,5,6,8,12,16], positions0..7, default16/position7. Canonical rack/checked exact setters reject10/invalid position. Existing standalone set_length snaps nearest physical value, lower tie10→8; set_length_position clamps7, checked counterparts reject. Public LengthSelector/VALID_LENGTHS[9] retain signatures/old values as labelled legacy software utility, never the canonical selector. |
| Main reads | additive ShiftRegister::fixed_dac_byte()=word&255 and main_pulse(clock_high)=bit0&&clock_high; canonical engine uses these at every length. Old length-argument DAC/MSB helpers retain bounds/behavior as explicit legacy software windows, no hardware claim. StepOutputs adds dac_byte:u8/main_cv:f32/inversion_probability:f32; main_cv=dac/255.0 normalized software scalar, no electrical volts claim. |
| Pure snapshot | TuringMachine::read_outputs(clock_high) nondrawing/nonadvancing; recompute fixed raw/quantized values from state. Hold last noise/divider flags. Musical note/velocity/secondary note None until first tick/move, including after reset; initial seeded raw register/DAC remains visible. gate always raw bit0&&clock. |
| Clock/MIDI | tick() represents ideal high clock; rack Consume computes pending readout/event, next Produce publishes it. Clock-low updates main pulse with step=false and no register/RNG advance. MIDI sink's existing step authorization holds note until next authorized step/move/reset, so low-only pulse does not shorten notes. Consecutive ones pulse again each high interval. No sink duration rewrite. |
| Reset/move | software reset clears register/counters/divider/noise/musical validity, preserves config and current RNG position, draws none; queues cleared snapshot plus step=true/release event for next Produce. Held reset does not repeat; reset>move>clock priority, prior edge flags updated so held clock does not retrigger. move clocks register/two draws but not counters/dividers, reports divfalse as before; rack pulse masks actual clock level. Stopped rack freezes pending state as existing lifecycle. |

Rack inputs keep clock/reset/move and legacy `write_modulation` (Bipolar/Sum), add
`change_modulation` (Bipolar/Sum) and `write_override` (Bipolar/Reject). Hold the
last finite sample for each CV independently; finite samples clamp−1..1. Effective
q=clamp(configuredq+changeCV−0.5*legacyWriteCV,0,1). The old port is a documented
versioned proportional alias, not a promise to emulate all old saturating patches.
Override≤−.5 forces0;≥.5 forces1; neutral uses configured mode; held nonfinite does
not erase prior override. CV/override never overwrite configured save/getter values.
Add dac_byte Raw, main_cv Float and inversion_probability Float outputs; keep
write_probability Float as the lossy legacy view. Existing gate_1..8 held stages,
pulse_1..6 unclocked adjacent pairs, div2/div4 and scale_note remain explicitly
software auxiliaries in02. Actual03 outputs use additive `pulse_stage_1..7`,
`pulse_1_2`, `pulse_2_4`, `pulse_4_7`, `pulse_1_2_4_7`, never repurpose old names.
Volts names/weights finalize before03; no expander implementation in02.

Canonical parameter schema is11entries: inversion_probability,write_mode,
engine_version,length,length_position,scale,root,note_min,note_max,
scale_output_scale,scale_output_root. Optional old write_probability getter/setter
alias registers outside schema and is accepted at versioned spawn only withoutq;
bothq+p reject ambiguity. Thus canonical save includes q/version/mode, no p alias.
Canonical length+position supplied together must both be legal and agree; otherwise
reject before state/entities. Root/scale/range joint validation from01 remains.

Migration is explicit tested documentation plus clear rejection, not a universal
converter. For oldunversioned p mapq=(1−p)/2 and remove p; add marker/mode, retain
seed/name/other metadata. Translate old position7(length12)→6,8(length16)→7;
oldposition6/length10 requires an explicit per-patch8(new5) or12(new6) choice, or
reject. If old length and position coexist, interpret old position as the old
engine did; then write consistent canonical values. No guessed default for10.
Even successful config conversion does not preserve corrected DAC/pulse/seed sound.

## Frozen replay mapping at first semantic change

Use existing rand0.10.1 named `Xoshiro256PlusPlus`, not architecture-selected
SmallRng, and no new dependency. Freeze SplitMix64 seed expansion: start seedu64,
repeat4times wrapping add9e3779b97f4a7c15; z=(z^(z>>30))*bf58476d1ce4e5b9;
z=(z^(z>>27))*94d049bb133111eb; word=z^(z>>31), allu64 wrapping; write eachword
little-endian into32-byte from_seed state. Private replay_rng helper is appropriate.
Named Xoshiro uses fixed u64 rotate/xor/wrapping arithmetic from actual pinned rand
and primary reference. Init consumes one next_u64, lower16bits become register.
Every tick/move consumes exactly2 next_u64, including q endpoints and forced modes:
flip=(draw1>>40)<floor(q*2^24); noise_cc=draw2>>57. Apply Force after decision.
Snapshot/getter/save/rejection/reset consumes none; reset preserves stream position.
new() obtains one nondeterministic u64 then uses this same engine construction.
Freeze marker/RNG algorithm description in public constants/docs. Core FNV seed
derivation bytes/name/LE policy remain unchanged, no unrelated module RNG rewrite.

Promise portable TM raw/quantized/rhythm decisions for identical versioned config,
instance seed and ordered finite controls/clock events. Rack/LFO fresh replay also
requires its measured build/dependency/platform envelope; no claim for unrelated
modules/transcendentals or exact checkpoints. Actually execute pure production
consumer on arm64 and x86_64-apple-darwin/Rosetta and compare full nonempty traces;
this measures two instruction architectures on one host, not32bit/physicalhost proof.

## Verification and ownership

Ten rows in ledger.md begin open; cc-prompt.md supplies concrete source/oracles/
gates. Original audit is read-only input, not automatically accepted evidence.
Actual pre-fix replay and primary mapping are recorded in ledger; all6 arc rows
and11 remaining findings stay present. Preserve01's accepted claims at their
actual revisions; musical/version/RNG expectations change explicitly here and
must be fresh. Old13/70/hash traces remain1210b64 historical, never silently edit
past verdicts. Child acceptance is not arc composition or Duncan musical witness.

CDC owns W/index. At dispatch transfer CC S/index plus only D ledger/slice-plan
execution notes/closing-report and justified named artifacts; no concurrent W
writer. Return explicit source/planning commits/ownership before CDC reviews.
No CDC source repair. Scoped exact actual paths/git commit --only, no blanket add.
New prompt immutable; five-correction budget starts0/5. No02acceptance prefilled.

## CDC author readiness —2026-10-30

1. Source-grounded: current1210b64 runtime is unchanged from complete01 inspection;
   rechecked engine/register/selector/rack consumption/publication, snapshot schema,
   core FNV derivation, actual quantizer rounding/velocity and existing runner oracle.
   Read pinned main primary XML/nets and audit706lines; full main net receipt1–233
   reread. Actual baseline probes reproduce each assigned behavior, not a new audit.
2. Design-complete: all controls/aliases, eight positions/old10, phase/event/MIDI/
   reset/move policy, raw normalization, first-change marker/rejection/migration and
   RNG seed/draw mapping resolved above. No consequential choice delegated by silence.
3. Guideline-applied: EH01/03/04 and TD02/03/07 typed reject-before-mutation/private
   state; API02/03/04 stable viable signatures/borrowed ownership; CLI27 real data/
   diagnostics; existing phase/sole-drain/persistence contracts. Read authoring07/
   template and relevant full patterns, PM/open/close, verification/testing guidance.
4. Executable: existing rand named RNG/no newdep, adapter candidate validator and
   pending snapshot supply local route. Current APIs can build all register words
   via16clocks, no test-only public hook. Installedarm64/x86 targets and actual
   Rosetta execution established; prototype code is source-derived, not drop-in.
5. Falsifiable: exhaustive65536×8×2, fixedABCD→CD, q endpoint/scripts/force negatives,
  256×clock table, exact published reset/release and seed42goldens, missing marker/
   ambiguousold10 rejection, actual nonempty rack/MIDI/save/fresh replay reject
   old moving/highbit/keep-resample behavior. Integration oracle remains distinct.
6. Coherent/portable: one usable core increment, not a reference-only slice. Fresh
   manifest estimated100–140k tokens plus implementation/recovery headroom (rough, not measured;
   actual context capacity is not exposed); record
   exact extents/gaps before edits and recover clips. Named files/local choices,
   complete scope, gates/return and endpoints agree. Report actual fit problems,
   never skim/drop a required row. No split currently justified by source sizing.

## Assignment history

| Date | Assignment | Input/reason | Status |
| --- | --- | --- | --- |
|2026-10-30|cc-prompt.md|accepted01 1210b64; faithful core/version/RNG|Issued initial;0/5 corrections|

## Correction01 author readiness —2026-10-30

Source47b8f9c39-file delta and called paths inspected; independent full native/
architecture/public exhaustive/live checks retained in cdc-verification.md.
Public runtime passed the supplemental probe; needed repairs are missing retained
regressions, extensibility/docs and two weakened assertions/one deleted cleanup
presence, plus unsupported execution prose. Exact recipe/oracles/ownership are
in correction01; no unresolved public policy or investigation. Recovered full
authoring07/template and TD07/CLI27 before writing. EH/validated-state/phase
contracts remain initial design. Actual private facade App permits test-only
input writes after removing clock cable; core zero-contribution inputs sample-
and-hold, avoiding a new generic driver/verifier. Required existing1000/2000
witnesses retain their full nonempty MIDI/Scope/originalPatch/negative controls.
Manifest bounds affected source sections and unchanged shared-plan authority;
estimated required recovery70–110k tokens plus test implementation/recovery
headroom, not measured capacity. Complete intake/readback precedes edits; normal
compaction recovery allowed, no skimming. C-01 retention requires unchanged
engine/register/length inputs; source production changes limited WriteMode
non_exhaustive and docs, CSV adds observable gate. No widening native gates or
weakening acceptance. CDC source ownership is read-only during serial CC repair.

| Date | Assignment | Input/reason | Status |
| --- | --- | --- | --- |
|2026-10-30|cc-prompt-iteration01.md|47b8f9c review01; narrow API/docs/proof/records|Issued; first correction execution pending|

## Correction02 author readiness —2026-10-30

Actual1f5aae1 full delta, unchanged production comparison and all current native/
architecture gates inspected. Narrow unresolved tests/docs/records are exactly
listed in review02 and correction02. Discriminating heldoverridecf04/cf05, exact
cleanup600Off60 and actual6case public candidate rejection/1000samplecontrol
recipe were independently executed; scriptnegative word0/2 derives directly from
public clock construction and recurrence. EH/typed private state remains unchanged;
verificationguide/authoring07/template already read and applied to recurring-defect
repair with concrete contrasting specimens, not another broad instruction. No new
production behavior or consequential decision. Reuse the existing explicitly
spawned Luna/high/forknone CC context (configuration unchanged) with new immutable
prompt, full currentcontract reload and honest reading recovery; this preserves
serial ownership and avoids treating retained reliable guide reads as unread.
Required context reload estimated20–40k tokens plus narrow tests/recovery, unknown
actual contextcapacity; reload anything no longer reliably available. No skimming.
Local test factoring allowed; public semantics/matrix/word/event oracles binding.
Retain C01old/C05C07current only with actual unchanged inputs; all final native
gates remain. Parent read-only; CDC owns W until explicit repair dispatch.

| Date | Assignment | Input/reason | Status |
| --- | --- | --- | --- |
|2026-10-30|cc-prompt-iteration02.md|1f5aae1 review02; discriminating heldCV/publicboundary/exactNoteOff/docs/receipt fixes|Issued;2nd correction execution pending|

## Correction03 author readiness —2026-10-30

Full sixpath04995bf diff/current closeout/validation append/intake inspected; fresh
full native/host1104/0/3 and actualmixedarchitecture/1536row independentoracle/live
proof support8rows at their originalpins. C04 invalidchange prior0 fails to
distinguish clearing heldstate; C10 repeated63charSHA/612summary claims contradicted
by actualshasum/36anchoredsummaries. Fullguide07(1–524)/template(1–209), PMwayfinder/
closingslices, verification05 assignedreview/retention and stewardship loaded
bounded; prior Rust finite/private validatedstate applies, no new API/behavior.
Concrete existingApp/helpers/nonzero+.5/+.5/+.75/twoedge cf05/9e0b plus direct
q/mode fields distinguish clearing each heldinput. Negativecf04/9e08 and all prior
finite/recovery/public/load/lifecycle witnesses remain. New receipt method computes
from bytes/logs and checks actual emittedcurrentrecord, not another typedhash.
No new investigation/architecture/authority choice. Reuse existing selected
Luna/high/forknonecontext; sourceonly rack.rs tests/helpers, threeWrecords serial.
Estimated currentreload25–45ktokens plus narrowedit/gates/recovery (not measured
capacity); recover any clipped/unreliable requiredinputs, no skimming. Eightrow
retention requires actualunchanged code/inputs; nativegates alwaysfreshafterlastedit.
CDC ownsW/read-onlyS until explicitdispatch, then neither parentnorCDC mutatesW
or inspects changingS until completefinalreturn. No03delivery before02acceptance.

| Date | Assignment | Input/reason | Status |
| --- | --- | --- | --- |
|2026-10-30|cc-prompt-iteration03.md|04995bf review03; nonzero heldtuple and computed receipt repairs only|Issued;3rd correction execution pending|

## Independent closure and next boundary —2026-10-30

CDC review04 accepts 0d5259e3e511bbeb6487044c373cd70e2a16a60c after complete CC return678bb7c32708cfe8fd79f41d5e0335a87ab49e12.
All10 C rows done,3/5 corrections; retained8rows preserve exactoldsource/date and
unchanged-input rationale. Fresh fullnative and identicalhostretry1105/0/3, known
restrictedRT146/4/3 retained; actual6architecture/1536roworacle and finite/live/save/
fresh software recipes pass. See canonicalverification for commands, limitations
and historical intake/capture/receipt errata; cdc-retrospective.md records lessons.
Originalprompts immutable; auditunchanged. Arc14 gains TM01/02/03/06/07done (12/18);
03/04/full6rowcomposition/freshreview/Duncanmusicalwitness remain. No structural
scope/sequence change required. Nextprepareonly03exactexpander public/saved forms
and usableintegration recipe, notArc07/05. Maincd3119c remainsprotected/unmerged.
