# CC initial implementation — Arc14/03 faithful expanders

Issued2026-10-30 by CDC `/root/cdc_slice02`.
Exact project-relative path:
`arc14-turing-machine-alignment/slice03-faithful-expanders/cc-prompt.md`.
Initial implementation,0/5 corrections. Immutable after dispatch. Framework3.0.1
Two-Contributor Autonomous/Expedited Mode, whole-Arc14 authoritye248ad5.
Requested OpenAI/Codex CC gpt-6-luna/high, CDC gpt-6.1-sol/high; no other model,
fallback or CRC. Backend identity beyond requested configuration is unknown.
Parent transports status only. Deliver a proposed candidate for independent CDC
review, not accepted/main-integrated/released work.

## Roots, protected state and serial ownership

R=/Users/oubiwann/lab/oxur/oxurack
S=R/.worktrees/codex-oxurack-module-behavior-installation
W=R/.worktrees/planning; P=W/project01-mvp
A=P/arc14-turing-machine-alignment; D=A/slice03-faithful-expanders
K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills

S clean0d5259e3e511bbeb6487044c373cd70e2a16a60c on
codex/oxurack-module-behavior-installation. W startsab2795d plus committed CDC03
packet. Protected main clean cd3119ca7ca3884d4a6705904cb1dc42f9d87bad.
Revalidate roots/HEAD/dirty/index and actual promptSHA before dependent edits.
Original P/artifacts/turing-machine-deep-dive-2026-10-28/ is untracked authorized
READ input: never edit/stage/delete originals. Protect/report unknown drift.

CDC transfers S/index and W only D/ledger.md execution notes, D/slice-plan.md
execution notes, D/closing-report.md and D/artifacts/cc-initial-execution.md if
needed for exact command/read records otherwise too large for existing records.
No simultaneous W writers; CDC pauses W/source inspection until explicit return.
Other plans/prompts/prior acceptances are immutable to CC. Commit exact actual
paths with git commit --only, separate S/W commits. Narrow index-write escalation
is authorized if sandbox denies index.lock; never remove locks. No main mutation,
merge/push/PR/deploy/notification/MIDI endpoint/other slice/Arc07/05. Native host
CoreMIDI initialization retry below is a local test, not endpoint operation.

## Required reading and execution preflight

Source aliases in the table: TM=S/crates/oxurack-mod-turingmachine,
facade=S/crates/oxurack, core=S/crates/oxurack-core,
MidiOut=S/crates/oxurack-mod-midiout. Bare examples/tests paths mean facade.

Read manifest before dependent work in contiguous bounded chunks; inspect every
result and recover every clip. Record actual file/section extents/pins/gaps,
source-cited readback and ownership in D/ledger.md before S edits. A hash, grep,
heading or another context's reading is not full-text intake. Normal compaction
is allowed; carry and recover exact state. No invented no-compaction constraint.
This finite implementation is not a new audit/investigation. Do not broad-read
unrelated files merely because they share an allowlist; follow complete called
sections/definitions. Readback must connect bit/clock/weight/musical validity,
saved compatibility, independent versus integration references, literal negative
controls and the complete gates to actual changes. Attestation is not acceptance.

| Input and pin | Required extent / purpose |
| --- | --- |
| W/AGENTS.md; this prompt; D/slice-plan.md; D/ledger.md | Required-full active authority, exact settled design, all10 rows |
| A/arc-plan.md; A/ledger.md; P/cdc-directive15.md | Required-full whole-arc authority, all18 findings/all6 criteria, downstream boundary |
| P/project-plan.md | Required-section Active execution authorization and Current direction through Working rules, including roadmap/controls; older history reference-only |
| A/slice02-faithful-core-readout/cdc-verification.md | Required-section current review04 in full including retained-revision table/limitations; old reviews reference-only |
| A/slice02-faithful-core-readout/slice-plan.md | Required-section resolved musical/public compatibility contract and frozen replay mapping in full; no new semantic reinterpretation |
| Original audit README,01-understanding-the-instrument.md,02-sources-and-software-comparison.md,04-alignment-recommendations.md | Required-full governing input, preserve originals |
| Original audit03-rust-audit.md | Required-section complete TM04/05/17/18, context summary and constraints; remaining IDs reference-only accepted boundaries |
| Original evidence/05-schematic-nets.txt | Required-section complete Pulses/Volts234–375 plus main backpack bit/clock mapping156–233; exact pinned XML decisive nets below |
| K/collaboration-framework/SKILL.md | Required-full installed3.0.1; follow canonical Autonomous/Two-Contributor sections in full |
| K/project-management/SKILL.md; guides/README.md then01-scales-of-work.md,02-canonical-planning-worktree.md,03-planning-top-down.md,04-closing-slices.md | Required-full applicable execution/layout/filename/return/bubble-up rules |
| K/work-verification/SKILL.md and all5 guides; K/testing/SKILL.md and guides/03-validation-gates.md | Required-full evidence, retention, real product tests and gates |
| K/engineering-methods/guides/07-implementation-prompt-authoring.md | Required-full execution/readback/return rules; consequential decisions are already settled |
| K/rust-guidelines/SKILL.md | Required-full entrypoint;03-error-handling EH01/03/04,05-type-design TD02/03/04/05/07,02-api-design API02/03/04,14-cli-tools/04-output-and-ux CLI27 complete named patterns/rationale |
| S crates/oxurack-mod-turingmachine/src/{lib,outputs,error}.rs; examples/mk2-core.rs; Cargo.toml | Required-full current public surface, typed errors, example arguments/output and pure features |
| TM src/engine.rs | Required-section complete production1–541, existing checked update/seed/raw high-low/reset/force/RNG tests and any helpers reused; other unrelated tests reference-only |
| TM src/rack.rs | Required-section complete production1–1689 and complete deep/output helper/schema/spawn/setter/phase/held-CV/atomicity tests affected by51ports/weights; find all count/name assertions and read their complete bodies/callees |
| TM src/quantizer.rs | Required-section production1–399, zero/range/rounding boundary tests; unrelated scale enumeration tests reference-only |
| TM src/replay_rng.rs,shift_register.rs | Required-section production and seed/recurrence/golden invariants; no implementation changes expected |
| TM README.md | Required-full current explanations/examples/features; update affected sections without erasing useful teaching/history |
| S crates/oxurack/tests/turing_machine.rs | Required-section complete Trace/OUTPUT_NAMES/expected_snapshot/configured_engine/delayed comparison definitions and every schema/count/configured snapshot assertion; complete actual public migration/atomicity/save/child test bodies reused |
| S crates/oxurack/tests/lifecycle.rs | Required-section actual shared rack/trace/read helpers; edited_live_snapshot_restart_matches_independent_expected_trace_and_scope and callees; corrected pause/reset/cleanup witnesses; reuse mechanics without weakening populations |
| S crates/oxurack/src/{persistence,queries,cables,lifecycle}.rs and lib.rs | Required-section complete called public parameter/snapshot/save/load/patch/unpatch/lifetime candidate paths and error/event boundaries; definitions before use, no production changes assigned |
| S crates/oxurack-core/src/rng.rs; module.rs | Required-section derive_seed/ModuleSpawnContext definitions and seed domain; unchanged source |
| S crates/oxurack-mod-clock/src/clock.rs; MidiOut src/lib.rs | Required-section actual clock next_sample/config and sink step/gate/note/valid/cleanup consumption definitions; unchanged policy |
| S examples/patches/turing-machine-{midi,lfo}.ron; tests/fixtures/turing-machine.ron | Required-full baselines, preserve original fixture bytes |
| S README.md | Required-section current TM/live/snapshot/save/version/replay/Scope commands and surrounding explanations; new usable expander section |
| Other affected source/test callers | Required-section complete exact affected name/count constructors/assertions discovered by rg, not arbitrary whole files; report a genuinely unlisted product path before edit |

Primary XML read-only roots: /tmp/oxurack-tm-hardware-20261028 atad812bba9c28e91fdcb269df54e30a257cfe9c7e;
/tmp/oxurack-tm-pulses-20261028 at1c127c88dcfc28beadcd21112bba602af2d16a8e
(Hardware/pulses_rev2.sch); /tmp/oxurack-tm-volts-20261028 at46d76d2fc71a03f4059c55491a8d4a7294ce1fee
(Hardware/Turing_mini_expander.sch). Query all participating BIT1/2/4/7,IC1.A/B/C/D
inputs/outputs,stage jacks; all5 GATE/VR/wiper/equal10k SUM paths. Record complete
selected net populations and pin identities; data queries supplement the complete
named prose. No unavailable analogue/Stellare/VCV claims.

## Applied engineering guidance

CDC applied the following actual loaded Rust patterns to this packet:

| Rule / strength | Concrete decision and proof |
| --- | --- |
| EH-01 MUST, EH-04 MUST | New invalid public weights return named typed errors; no user-input panic. Actual public bulk/index/facade failure witnesses in E03/E05. |
| EH-03 SHOULD, TD-02/03 SHOULD, TD-05 MUST | Private fixed weights plus shared whole-candidate validation keep construction valid. Contextual choice: fixed homogeneous array/indexed musical controls are appropriate here; no new public config abstraction. |
| TD-04 SHOULD, TD-07 SHOULD | Named passive PulsesOutputs distinguishes stage/conjunction meanings and is non_exhaustive for extension; private engine storage stays private. |
| API-02/03/04 | Preserve existing viable APIs and old outputs, exported new passive readout and documented checked setters; examples use the actual fallible boundary. |
| CLI-27 MUST | mk2-core stdout remains parseable CSV; invalid arguments diagnose on stderr/nonzero, and executable example checks actual argument effect. |
| Testing proportionate proof | Existing exhaustive recurrence/real integration remain; only missing expander truth, weight and routed literal witnesses are added. No generic verifier, unrelated test rewrite or final-only wiring. |

## Binding implementation recipe

The entire Resolved expander/public/saved contract in D/slice-plan.md is binding.
Concrete route against accepted source:

1. outputs.rs/lib.rs: add/export passive non_exhaustive PulsesOutputs and the three
   additive StepOutputs fields. Existing StepOutputs non_exhaustive/default stays.
   engine.rs: private default weights and typed fallible setters/getter, checked
   all-before-commit validation; read_outputs/outputs computes all new fields with
   zero draws. Default snapshot0/None/false; initial seeded raw exists but no note;
   reset preserves weights/config/RNG and clears raw/musical validity. Never alter
   step recurrence, two-draw schedule, original main/secondary quantizers/outputs.
   Shared crate-private weight validator with indexed typed error is appropriate.
2. rack.rs: extend Ports, static schema, spawn_ports, full initial/pending publish,
   ConfigCandidate defaults/from_state/decode/validate/apply, five setters/getters,
   parameter registry. Add all14 outputs and5 params together. Parameter error
   names actual volts_weight_N. Validate whole candidate before mutation; reuse
   checked engine setter only after validation. Preserve captured pending output
   when a command edits weights: old pending may publish once; next Consume
   captures changed readout, as existing parameter timing. No acknowledgement tick.
   Extend full output/deep-state helpers31→45, including actual configured weights.
3. Existing facade turing_machine integration observer/expected_snapshot helper
   must cover all45 outputs and update exact schema/parameter counts where affected.
   Keep these engine-versus-adapter checks as integration, not circuit proof.
   Add actual independent truth/literal tests and new consumer below, not a generic
   verifier. No behavior changes to core/facade/graph/sink production.
4. Add examples/patches/turing-machine-expanders.ron by copying existing LFO fixture.
   Retain master42/tm_main/mainPentatonic48..72/clock120ppqn4 width1/LFOq cable;
   normal write mode by default; five explicit weights[1,.5,.25,.75,0]. Route
   tm_main.pulse_2_4→midi_main.gate, volts_note→note, volts_note_valid→note_valid;
   retain step/velocity/velocity_valid/noise and actual clock/LFO wiring.
   Old MIDI/LFO/test fixture bytes remain unchanged. No catalog count change.
5. Add focused public facade tests/expanders.rs (existing actual helpers can be
   copied narrowly). Use public Oxurack load/start/parameter/patch/unpatch/snapshot/
   save/drain/Scope/lifecycle APIs; install existing Clock/LFO/TM/MidiOut types.
   Test actual edited weights/getters, rejected candidates, nonempty MIDI/raw Scope,
   independent original-Patch expected configuration, fresh subprocess, cleanup.
   No product test hook, unsafe patch surgery or Scope subset replacing affected
   target records. Existing full1000/2000 witnesses remain intact.
6. mk2-core: retain flags/columns, add --volts-weights W1,W2,W3,W4,W5 (exactly5
   finite0..1, defaultones, validate using checked API before data). Append columns
   pulse_stage_1..7,pulse_1_2,pulse_2_4,pulse_4_7,pulse_1_2_4_7,volts_bits,
   volts_note,volts_note_valid using actual snapshots. Std only, no newdependency.
   CLI27: CSV/data stdout, diagnostics stderr/nonzero; help correct and runnable.
7. TM README/lib/outputs and root README: accurate51ports/16params/5weights/clock
   truth/fullscale/optional software quantizer; correct old signal diagram's false
   adjacent-pairs/hardware attribution. Preserve unrelated examples/teaching and
   accepted migration/replay limits. Give typed RON, public API and actual offline
   finite/live/edit/save/fresh commands using new fixture. No blanket expander or
   analogue equivalence claim, no false enabled-serde claim repair here (04owner).
   Keep crate0.2.0/mk2-v1/lock unchanged; explain old missing defaults and old loader
   rejection of new unknown weight params at this first new persisted addition.

## Falsifiable witnesses, provenance and negatives

E01: publicly construct each0..255 low byte by16 ForceZero/One ticks, then compare
actual read_outputs(true/false) to independent bit0..6 and AND masks003,00a,048,04b.
High0001 has stage1 true though old six pairs allfalse; high000a has2&4true though
old pairs allfalse; low0003 all actualPulses false though oldpair1 true. Bit7-only
has no Pulses. All11 exact outputs, initial seed/reset/move/low/no-advance covered.

E02/E03: defaultones word0→0,1→0.2,31→1; oneweight[0,0,1,0,0] word4→0.2;
wrong active-weight renormalization gives1. Every single bit/weight and all-zero,
weights[1,.5,.25,.75,0] words15hex and0ahex→0.25. f32 bits0=00000000,
0.2=3e4ccccd,0.25=3e800000,1=3f800000. Initial/rawclocklow/reset and quantizer
changes must not alter raw/config/RNG. Chromatic36..84 converts .2→DAC51→46,
.25→64→48; zero givesSome36 afterstep, None afterreset. Zero-only note range
produces Some0 with true validgate. Bulk late invalidindex4 must leave earlier
weights intact. Single index5/usizeMAX rejects beforevalue; NaN/±Inf,−epsilon,
1+epsilon reject (no clamp), valid0/1 accepted. Compare full state plus continued
seeded outputs to untouched control, not just error.is_err().

E04/E05: actual schema/registry counts and every weight; spawn wrong types/range,
direct registered-setter NaN/±Inf and facade errors preserve deep engine/pending/
input/output state, entities, observations, Scope/time/MIDI and1000-sample nonempty
continuation. Public patch NaN may be rejected by generic core earlier; assert
actual named reachable route, not impossible TM-specific wrapper text. No deleting
or replacing prior boundary tests with weaker subset/vacuousall() assertions.

E06 literal independent fixture oracle: explicitly setForceOne BEFORE start for
this test, default fixture remainsNormal. Module seed42/tm_main is d297774fe583e193,
actual initialworda41c. At published samples1,126,251,376,501, words are4839,9073,
20e7,41cf,839f; velocities57,115,103,79,31. New2&4 pulse isfalse,false,false,true,
true. Mixedweights rawbits3eb33333,3e99999a,3eb33333,3f000000,3f000000;
Volts MIDI55,55,55,60,60. Before600 exact MIDI prefix is376 NoteOn60/79,
501 NoteOff60,501 NoteOn60/31 (channel0). This rejects wrong adjacentpairgate
(which emits at126), wrong original main/secondary note and wrong activesum
normalization (note72 instead60). Expected constants derive primary stage/weight
arithmetic + integer quantizer policy, not calls to production TuringMachine.

Separate positive edit/control: at400 set weight1=0 without advancing; next501
raw0.3/DAC77/note55, so Off60/On55/31. Untouched control staysOn60; register/main/
noise equal. Separate real cable rewire/control at200: replace true2&4 gate with
pulse_stage_7. At251 bit6 is true while2&4false; subject emits NoteOn55/103,
untouched original does not emit until376. Observe actual target gate, Volts and
MIDI, retaining all selected Scope records. Never test late ForceOne gates only
where both choices are already true. At600 stop and drain, then remove midi_main through the public lifecycle API;
removal must append active-note release plus CC123/CC120 on the original channel.
Plain stop itself preserves voice state; do not redefine that accepted policy.

E07: keep full nonempty1000 continued and2000 fresh-process MIDI+Scope comparisons
with an independently edited ORIGINAL Patch reference, plus untouched negative
control. Save after actual weight edit captures all5 configured values and mode;
save/get/watch/failed edits do not advance time/drain/reset. Fresh savedForceOne
with editedweights startsseeda41c and first NoteOn55/79at376, not continuation.
Verify fresh child actually loads saved bytes and complete target records. Test
older marked missingweights defaultones and roundtripall5; unsupportedmarker,
unknownparam and malformedweight reject, no silent old-sound promise. Preserve
all existing accepted cleanup/removal/rewiring/1000/2000 witnesses and original
source/date expectations. Actual original15row MIDI2000 SHAa92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe
and78row LFO10000 SHA0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8
must remain freshly reproduced unchanged because old outputs/fixtures did not change.

E08: extend actual production mk2-core traces/goldens to new fields. Execute both
native arm64 and Rosetta x86-64 binaries, not just cross-compile. Sameversion/seed/
finite ordered weights/controls/clock events and ascending binary32sum are promised;
measure defaultones,mixedquarters andoneweight under preserve/fair/invert/force
cases with clockhigh/low. Verify rawbits and all11Pulses by independent arithmetic,
not byteequality alone. No32bit/crossphysicalhost/fullLFO portability claim. Existing
RNG mapping/golden vectors and exhaustive recurrence/DAC tests remain unchanged.

## Gates after final source edit

From S, preserve argv/environment/exits/complete logs and actual anchored test
summary populations; timeout/zero selected/error is not pass. Mandatory:

- cargo test --locked -p oxurack-mod-turingmachine
- same with --features rack; --features midi-io; --features serde separately
- cargo test --locked -p oxurack-mod-turingmachine --all-features --all-targets
- cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi
- cargo run --locked -p oxurack-mod-turingmachine --example mk2-core -- --seed 42 --steps 16 --length 16 --inversion 0.5 --mode normal --volts-weights 1,0.5,0.25,0.75,0
- cargo test --locked -p oxurack-core --all-features; cargo test --locked -p oxurack-graph
- cargo test --locked -p oxurack --all-targets, again --no-default-features
- cargo build --locked -p oxurack --examples, again --no-default-features
- make lint; make test (restricted first; retain RT146/4CoreMIDIinitfail/3ignored if unchanged; identical already authorized host retry expected150/0/3, never hide failure)
- cargo clippy --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings
- RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps
- cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features (no rack/midir/serde in pure closure); git diff --check
- actual native/alternate architecture build+run with newfields; fresh finite15/78 baselines; newexpander finite trace and bounded no-endpoint rack-live edit/watch/save/fresh run, sent0 with real nonempty generated MIDI/raw Scope.

Existing block0.1.6/no-default unused_mut notices stay visible. Run one matrix
after last source edit; repair strict failures then re-run affected/full gates
as required. Record failed launch/clip/race/retry honestly. For live readiness,
read owner startup/status before play, bounded timeout, then actualsample>0,
nonempty target data and savedtypedvalues; wall delay alone is not readiness.
Do not open/list/connect/send to MIDI endpoints. CPU recording sender is not
Duncan's final corrected musical witness. Retained prior proof needs actual
source/date and unchanged code/input/dependency rationale, never rebadged current.

## Allowlist and exact return

S allowed paths: crates/oxurack-mod-turingmachine/src/{lib,outputs,error,engine,rack}.rs;
crates/oxurack-mod-turingmachine/examples/mk2-core.rs; its README.md; root README.md;
crates/oxurack/examples/patches/turing-machine-expanders.ron;
crates/oxurack/tests/{turing_machine,expanders}.rs. A small private expander helper
within that crate may be added if justified. No dependency/lock/core/facade/sink
production changes expected. If concrete other caller/count fails, report exact
path/reason before bounded extension; do not silently widen scope.

Return source diff summary and commit, separate planning commit, actual promptSHA,
all10 proposed row results linked to exact test/command/log, literal/negative
provenance, fresh15/78 hashes, gate counts/failures/retention and no-endpoint facts.
Compute64char hashes from actual bytes, count anchored test summaries rather than
inventing totals. No placeholder final commit receipt. Finish all commits before
explicit ownership return; then no further source/W edits. CDC independently
reviews stable candidate and issues bounded corrections if needed (max5); CC
cannot close rows or open04. Preserve original audit/history/accepted invariants.
