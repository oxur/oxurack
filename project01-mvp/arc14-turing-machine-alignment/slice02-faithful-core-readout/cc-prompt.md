# CC initial implementation — Arc14/02 faithful core and main readout

Issued2026-10-30 by CDC `/root/cdc_slice02`. Assignment:
`arc14-turing-machine-alignment/slice02-faithful-core-readout/cc-prompt.md`.
Initial pass,0/5 corrections; immutable after dispatch. Whole-Arc14 authorization
e248ad5, framework3.0.1 Two-Contributor Autonomous/Expedited Mode. CC requested
OpenAI/Codex gpt-6-luna/high; CDC gpt-6.1-sol/high. Unknown backend identity stays
unknown; no other model/fallback/CRC. Parent is dispatch/status transport only.

## Roots, authority and serial ownership

R=/Users/oubiwann/lab/oxur/oxurack
S=R/.worktrees/codex-oxurack-module-behavior-installation
W=R/.worktrees/planning; P=W/project01-mvp
A=P/arc14-turing-machine-alignment; D=A/slice02-faithful-core-readout
K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills
S clean1210b64870ff2b314fee7b41b8c41ede568d8804, same codex branch; main protected
clean cd3119ca7ca3884d4a6705904cb1dc42f9d87bad. Wc64788d plus the committed CDC02 packet.
Repin actual roots/HEADs/dirty/staged paths and prompt identity before edits. Original
P/artifacts/turing-machine-deep-dive-2026-10-28 is authorized READ input, untracked;
never edit/stage/delete its unknown-owner originals. Unknown drift protect/report.

CDC transfers S/index and only W D/ledger.md, slice-plan.md execution notes,
closing-report.md and specifically justified named D/artifacts. CDC does not edit
W or inspect changing S until explicit return. No simultaneous writers. Other
planning/prompts/accepted records immutable to CC. Separate exact actual-path
commits using git commit --only; no blanket add. Narrow Git index-write escalation
is authorized if sandbox index.lock denies ordinary write; never remove locks.
No merge/push/PR/deploy/notifications/endpoint, other slice or Arc07/05.

Deliver whole ten-row assigned scope: TM01/02/03/06/07 and affected16/17/18, standalone
AND rack controls/raws/persistence/examples now. Actual Pulses/Volts in03 and final
serde/replay/composition in04 remain their owners, not an excuse to defer02 wiring.
Accepted01 all nine V rows/TM08–14 remain invariants; preserve original source/date proof,
re-run affected behavior and explicitly version changed musical expectations.

## Required reading before dependent execution

Read each required-full file/section in contiguous bounded chunks; inspect every
response and recover any clip BEFORE dependent work. Record exact extents/pins/
gaps and source-cited contract readback in D/ledger.md before S edits. Crosscheck
every manifest row, including audit inputs; a later read is prospective recovery,
not historical compliance. If context cannot fit, report it; no skimming. No data
query is assigned. Local primary sources below are read-only. Never infer unheard
Stellare/analogue behavior or replace primary arithmetic with another VCV engine.

| Input | Required extent/purpose |
| --- | --- |
| W/AGENTS.md; this prompt; D/slice-plan.md; D/ledger.md | Full current authority, resolved contract,10 rows and readback; prompt plan both binding |
| A/arc-plan.md; A/ledger.md; P/cdc-directive15.md | All18 findings,6 composition rows and whole-arc boundary |
| P/project-plan.md | Active authorization/current direction through Working rules; older snapshots history |
| A/slice01-validated-midi-behaviour/cdc-verification.md | Current review02 in full, historical review01 reference-only; actual accepted1210b64 and retained382proof/process gaps |
| Audit README,01-understanding-the-instrument.md,02-sources-and-software-comparison.md,04-alignment-recommendations.md | Full governing input; do not mutate originals |
| Audit03-rust-audit.md | Complete TM01–07,16/17/18 and surrounding coherence; TM08–14 full as retained behavior constraints |
| Audit evidence/05-schematic-nets.txt | Complete main Front/Back sections1–233; extract is witness, corroborate decisive nets against pinned main XML as needed, no full hardware audit |
| K/collaboration-framework/SKILL.md | Full installed3.0.1; canonical engineering-methodology Autonomous/Two-Contributor sections in full before handoff |
| K/project-management/SKILL.md and guides/README.md,01-scales-of-work.md,02-canonical-planning-worktree.md,03-planning-top-down.md,04-closing-slices.md | Full applicable issuance/layout/filename/open/return/bubble-up contracts; no future slice authoring |
| K/work-verification/SKILL.md and all five guides; K/testing/SKILL.md and guides/03-validation-gates.md | Full evidence/retention/independence/gate rules |
| K/engineering-methods/guides/07-implementation-prompt-authoring.md | Full execution/readback/return rules; author decisions already resolved here |
| K/rust-guidelines/SKILL.md | Full current entrypoint |
| Rust guides03-error-handling EH01/03/04,05-type-design TD02/03/07,02-api-design API02/03/04,14-cli-tools/04-output-and-ux CLI27 | Complete named patterns/rationale; private validated state, typed recoverable errors, viable public API, data and diagnostics |
| S TM src/{lib,engine,shift_register,length,write_knob,outputs,error,clock,quantizer,midi_io}.rs and Cargo.toml/README.md/examples/validated-midi.rs | Full current production and all tests affected by changed semantics; quantizer/midi_io production+boundary/channel/retry tests required, unrelated scale enumeration reference-only |
| S TM src/rack.rs | Full production and all test helpers/phase/parameter/port/nonfinite/reset/seed/schema tests; read called definitions before reuse |
| Actual rand0.10.1 rngs/xoshiro256plusplus.rs and rngs/mod.rs at /Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand-0.10.1/src | Full named implementation and exports; use the existing dependency/no SmallRng portable claim |
| S core/src/rng.rs and module.rs ModuleSpawnContext; facade src/persistence.rs snapshot/load/save candidate paths, src/lib.rs install_type/build/load flow; MidiOut src/lib.rs read_midi_data/consume_midi_outputs | Full called definitions/phase/ownership/seed/snapshot constraints; no production edits to these contracts |
| S facade tests/turing_machine.rs,midi_output.rs,lfo.rs and examples/turing_machine_midi/oracle.rs | Full affected real integration/reference/actualMIDI/save/fresh process tests and independent expected-object provenance |
| S facade fixtures examples/patches/turing-machine-{midi,lfo}.ron and tests/fixtures/turing-machine.ron; README.md current runnable examples/live/save/replay sections | Full fixtures and complete relevant doc sections; canonical version/control/ports examples update together |
| Other allowlisted facade files below | Required-section complete actual TM config builders, schema/parameter/port/MIDI assertions, called helpers and musical continuation/fresh process tests. Discover references with rg; do not broad-read unrelated files or change unrelated behavior. Record exact extents individually. |

Readback must explain bit order/primary nets, separate memory/readout/clock/MIDI,
RNG draw version, old aliases/10/migration and saved configuration versus checkpoint, expected
provenance/negative controls, reset priority/low-only step=false, and complete gate
plan. Existing engine-versus-adapter oracle is integration, not independent truth.

## Binding design and source recipe

The entire Resolved musical/public compatibility contract and Frozen replay mapping
in D/slice-plan.md are binding. No consequential defaults left to implication.
Implement within current module architecture; ordinary private representation and
helper factoring is CC discretion. Specific route:

1. length.rs/lib.rs: add/export literal MK2_LENGTHS[8]. Preserve existing public
   LengthSelector/VALID_LENGTHS[9] as explicit legacy helper, correct false hardware
   docs. Engine uses only the physical table; exact checked length/position APIs
   reject with typed errors, old nearest/clamp methods follow contract. Add extensible typed errors
   without f32 fields (retain Eq) for invalid physical value/position and legacy
   modulation in the inverted regime. Do not change accepted tap validation.
2. shift_register.rs: additive fixed_dac_byte/main_pulse readers; old moving/MSB
   methods explicitly software legacy with unchanged bounds. engine.rs: canonical q/
   mode and fixed readouts. Keep viable methods, replace SmallRng with named fixed
   replay helper (new private replay_rng.rs allowed); no second legacy engine.
   Use frozen initialization/two draws/force order. Track last noise/dividers and musical validity
   for pure read_outputs. Keep chosen quantizer rounding/velocity unchanged; scale/
   root/range never changes register/raw/RNG. Reset nondrawing/stream-preserving,
   move does not advance counters. StepOutputs new raw/q fields are additive/non_exhaustive.
3. rack.rs: extend candidate/configured state/schema/registry and finite held CVs.
   Check required marker/ambiguity/full candidate before engine/entities/state, preserve
   joint quantizer validation. Setters validate whole candidate before mutation.
   Schema:11 canonical fields, old p alias outside it; configured q/mode getters do not report CV.
   Ports37 total: existing32 plus change_modulation/write_override inputs and3 raw/q outputs.
   Keep old auxiliary names honest. Change pending from Option<StepOutputs> to a
   private snapshot+event shape; Consume always queues current clock-masked readout,
   Produce sets step to explicit event (false on low/no edge). Reset queues valid
   clear/release snapshot/event rather than discarding pending. No new schedule,
   system order/sole-drain rewrite or command-ack tick.
4. First-change packaging: TM crate0.2.0; facade path dependency version0.2.0; Cargo.lock
   ONLY that package version edge changes, no dependency upgrades. Add exact marker
   to all shipped TM configs/builders; canonical fixtures use q (.75 old p→.125 q MIDI,
   .5 old p→.25 q LFO). Versioned spawn may accept old p alone as alias; never both.
   Convert LFO fixture cable to change_modulation Affine(factor:−.25,offset:0)
   (old write CV factor+.5), preserve intended one-step probability within that example's
   bounded range. Update affected cable/Scope expectations and save examples together.
   Do not silently change a raw old patch: missing marker rejects with a useful error.
5. Actual consumer updates: existing template/builder clones now use canonical q and
   marker; old command aliases can remain tested deliberately, but persisted checks
   expect q (old p.25→q.375), marker/mode and absence of p. Full original1000-sample continuation plus
   2000-sample fresh MIDI/Scope plus negative control in rack_live/control.rs stays complete; only
   versioned config/control/cable/readout assertions change. Existing fresh child,
   channel/retry/NaN/tap/note0 cases must remain meaningful; choose new literal
   versioned note fixtures from independent mapping, never delete failed old tests
   or pretend old seeds sound unchanged. No endpoint.
6. Runnable docs/examples: add pure std-only examples/mk2-core.rs with bounded usable
   args --seed u64 --steps positive --length physical --inversion finite --mode
   normal|force_zero|force_one, defaults42/16/16/.5/normal. Emit clear CSV high+low
   snapshots per step (integer bits/raw/note/velocity/noise/q+main_cv float bits as
   useful), help/diagnostics separate, no runtime/test hooks/dependencies. It is actual
   production standalone demonstration and cross-architecture consumer. Existing
   validated-midi example remains production wrapper/no endpoint, teach canonical q.
   Root/TM README+rack-live help/examples show q1 inversion, force write, raw Scope,
   pause/set/get/watch/save/fresh reload and clear legacy rejection/manual migration.
   Retain actual duration/seed/checkpoint limits and label old auxiliary outputs; actual
   Pulses/Volts still03. No speculative analogue/Stellare equivalence.

## Falsifiable proof recipes — all required

A. Independent primary Boolean oracle, not production helpers as expected values.
Construct actual ShiftRegister for every word0..65535 via existing16 clock calls.
For every literal eight physical length and incoming false/true compare actual feedback
and clock result to `(word>>(L−1))&1` and `((word<<1)|b)&ffff`, and actual fixed DAC
against literal word&255 for every length. Explicit ABCD→CD all eight. Expected table is
literal circuit-derived8 values, not production MK2_LENGTHS as its own oracle.
Actual engine uses same fixed path, shown by endpoint/scripted readouts below.

B. All eight lengths q0 preserve (after16 warmup output repeats afterL) and q1 invert
(after warmup window complements afterL and repeats after2L), allow shorter periods/
startup tails. Script q0/q1 decisions through public engine, independently iterate
full16-bit reference seeded word and compare raw/readouts/feedback/outputs each step.
Force0/1 with both q extremes, switching neutral and mode, prove clocked, not immediate.
Negative controls: old moving window differs for ABCD at12/16; old MSB pulse differs for word01/80;
old keep/resample cannot satisfy q1 deterministic inversion. Use explicit deterministic
script/reference/random words or literal old-law specimens, statistics supplemental.
No negative control that merely reuses production corrected function.

C. Actual canonical main high/low over all256 first bytes (construct register via
public force writes/clock or actual ShiftRegister readers plus actual engine cases for all256),
expected `(byte&1)!=0 && clock`. Read-only H/L snapshots must not draw or shift.
Representative real App/core/facade wide clock/consecutive ones proves low publication
with delayed phase and step=false, held stage gates unchanged. Reset next Produce
all raw zero/musical invalid/noise0/divfalse/step release; held reset/high clock, move/
clock priority, no extra edge/counter/RNG, stop/resume pending. Actual MIDI holds
on low only, releases/retriggers next authorized event and reset/unload. Do not replace
real phase/sink tests with pure arithmetic. Existing software divider flags held except
move=false/reset=clear per contract, not new physical hardware claims.

D. Public canonical q/mode/aliases/positions/version/finite CV boundaries and atomic
candidate rejection. NaN/±Inf every new checked/void entry and each held CV, finite
recovery while processing edges. q>.5 checked legacy modulation returns typed error,
leaves exact state; old p sequences still clamp/map. Actual facade version missing/
unknown/type, inconsistent length+position,10 and q+p rejection leave no orphans and
preserve active rack/sample/queued MIDI/Scope/metadata/snapshot/continuation. Save
configured base q/mode/version despite CV/override, never p alias. Explicit documented
old position7/8 conversions and both explicitly chosen old10 alternatives/rejection exercised, no
universal converter required. Re-read saved configuration and compare actual MIDI
against independent intended original Patch, not a saved file against itself.

E. Frozen RNG tests from independent primary arithmetic (not TuringMachine calls):
seed0 first9u64:
53175d61490b23df,61da6f3dc380d507,5c0fdf91ec9a7bfc,02eebf8c3bbe5e1a,7eca04ebaf4a5eea,0543c37757f08d9a,db7490c75ab5026e,d87343e6464bc959,4b7da0a02389f0ff.
seed42:
d0764d4f4476689f,519e4174576f3791,fbe07cfb0c24ed8c,b37d9f600cd835b8,cb231c3874846a73,968d9f004e50de7d,201718ff221a3556,9ae94e070ed8cb46,352cf3daf095ccc7.
seedMAX:
56ccf8ce948e27b2,e68588432e5a5b90,e3e9b5a48119ca8b,460f19495532ae73,a7d62040ea9263e1,66f1fb2ac9402c14,e243b47de8a73f68,7c93fdab4c7b3dff,a285b65e80080825.
Engine seed42/L16/q.5 init0x689f, next word/dac/newest/noise (word/dac/noise hexadecimal):
d13f/3f/1/7d,a27f/7f/1/65,44ff/ff/1/10,89fe/fe/0/1a.
q0: d13e/3e/0/7d,a27d/7d/1/65,44fb/fb/1/10,89f6/f6/0/1a.
Exactly two draws even for force/endpoints; reads/rejection/reset draw none; reset does not rewind the stream.
Build/run actual mk2-core on native arm64 and x86_64-apple-darwin under Rosetta (targets
installed, `arch -x86_64 /usr/bin/uname -m` actually ran). Compare full nonempty
versioned traces same args (include q0/.5/1, forced mode and length variation); retain target,
rustc/lock/OS/architecture and actual execution receipts. Native target is
aarch64-apple-darwin; alternate target is x86_64-apple-darwin. Build the pure
example with cargo build --locked --target TARGET -p oxurack-mod-turingmachine
--example mk2-core, then execute each target binary (use arch -x86_64 for x86). If alternate execution
fails report the exact blocker, do not silently call fixed-width/host-only proof cross-architecture.

F. Actual rack seed/config/public paths need independent expected raw/MIDI, not only
old integration oracle. FNV seed42/tm_main is0xd297774fe583e193 (independent FNV bytes),
new initial word0xa41c. q.125/L8/pentatonic root0/range48..72, first eight rows below (word is hexadecimal; dac/gate/noise/note/velocity are decimal):
4838,56,0,101,52,56;
9070,112,0,1,60,112;
20e0,224,0,117,69,96;
41c1,193,1,54,67,65;
8383,131,1,11,60,3;
0707,7,1,62,48,7;
0e0e,14,0,108,48,14;
1c1c,28,0,1,50,28.
These are after each clock high; low gate always false, same bits/noise. With fast Clock
rises samples0/2/... and delayed publication1/3/..., first On sample7[0x90,67,65],
then sample9 Off67/On60,11 Off60/On48,13 Off48/noOn (Off status0x80). Derive further rows from independent
fixed-word/RNG/nearest in-range arithmetic if needed; no new expected data from product.
Keep existing production-engine-vs-adapter oracle as labelled integration check,
update canonical parameters, never cite it as hardware proof. Scope/raws and real MIDI/
watch/edit/save/continue/fresh process/cleanup work default/no-graph. Keep old
nonempty1000/2000 comparisons and untouched negative control; changed seed bytes are
versioned fresh, historical verdicts untouched. Slice01 invariants remain supported within the new
semantics only after actual affected tests; no claim of old seed bytes.

## Exact source boundary

Allowed TM files: Cargo.toml, README.md, src/lib.rs,engine.rs,length.rs,
shift_register.rs,write_knob.rs,outputs.rs,error.rs,rack.rs, new src/replay_rng.rs,
examples/validated-midi.rs,new examples/mk2-core.rs. quantizer.rs/midi_io.rs tests
and directly affected rustdoc ONLY for new seed/control oracles, no quantizer/sender
production repair. Existing clock.rs must not change. No new dependency/feature/global RNG.

Allowed facade/integration paths (ONLY actual TM configuration/canonical version/control/
port/schema/changed musical assertion adaptation or specified real integration tests):
crates/oxurack/Cargo.toml;
crates/oxurack/examples/patches/turing-machine-midi.ron,
turing-machine-lfo.ron;
crates/oxurack/tests/fixtures/turing-machine.ron;
crates/oxurack/tests/{turing_machine,midi_output,lfo,cables,instance_commands,labels,
lifecycle,observations,persistence,scope}.rs;
crates/oxurack/examples/{rack-session,rack-live,turing-machine-midi,annotate-live-patch,
rewire-live-patch,save-live-patch}.rs;
crates/oxurack/examples/rack_live/control.rs;
crates/oxurack/examples/turing_machine_midi/{oracle,playback,workbench}.rs;
crates/oxurack/src/{lib,cables,commands,labels,lifecycle,persistence}.rs TESTS ONLY.
README.md current TM/use/version docs; Cargo.lock ONLY the TM package version.
No unrelated business logic/core/graph/LFO/Clock/MidiOut production change. Not all
allowlisted files must change. If an actual additional path or production contract repair
is needed, stop and give concrete evidence/recipe to CDC; do not quietly expand.

## Mandatory gates, history and exact return

Run these commands fresh from final stable S. No waiver or suppression:

```sh
cargo test --locked -p oxurack-mod-turingmachine
cargo test --locked -p oxurack-mod-turingmachine --features rack
cargo test --locked -p oxurack-mod-turingmachine --features midi-io
cargo test --locked -p oxurack-mod-turingmachine --features serde
cargo test --locked -p oxurack-mod-turingmachine --all-features --all-targets
cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi
cargo run --locked -p oxurack-mod-turingmachine --example mk2-core -- --seed 42 --steps 16 --length 16 --inversion 0.5 --mode normal
cargo test --locked -p oxurack-core --all-features
cargo test --locked -p oxurack-graph
cargo test --locked -p oxurack --all-targets
cargo test --locked -p oxurack --all-targets --no-default-features
cargo build --locked -p oxurack --examples
cargo build --locked -p oxurack --examples --no-default-features
make lint
cargo clippy --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps
make test
cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features
git diff --check
```

Preserve restricted make test's known RT146 pass/4 CoreMIDI initialization
failures/3 ignored and run the already authorized identical host-access make test
retry. No source/argument change or musical endpoint. Existing block0.1.6 and
no-default unused_mut notices remain visible. Explicitly select new exhaustive,
endpoint, pulse, reset, migration, RNG and integration tests and report actual
nonzero populations. The serde feature build here is not TM15 consumer acceptance;
the defined enabled consumer/configuration surface remains Slice04 work.

Actually build/run both architecture mk2-core consumers as above, not only cross-
compile. Run the existing finite runner with the updated versioned fixtures:

```sh
./target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-midi.ron --samples 2000
./target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-lfo.ron --samples 10000
```

Also run a scripted rack-live canonical q/mode/raw-inspection/save/fresh-load
sequence. Current music changes by the approved correction: preserve original
13/70-row hashes at1210b64 and earlier; record new nonempty finite populations,
hashes and version with independent circuit/raw/MIDI oracles. Do not require the
old sound or rewrite its old acceptance. All final checks follow the last edit;
record each failed, stalled, misnamed or retried command and repair.

Write D/closing-report.md with specified-versus-delivered scope, exact source and
paths, commands/populations/failures/retention/limits and proposed evidence for
all10 rows. Include an explicit supporting-artifact inventory (none if none;
canonical records are not artifacts) and named **Bubble-up to the arc** covering
usable capability/candidate/integration, unanticipated scope/sequence/dependencies
or none, and full scope accounting/remaining owners. Leave all10 criterion rows
open for CDC. Preserve all18 finding IDs/all6 arc criteria and ownership.
Commit S/W separately with exact actual named paths via git commit --only. Return
prompt SHA, source/planning commits, configured model/actual identity limits,
clean/unknown state, actual architecture evidence and explicit S/W mutation/index
ownership. Stop before03; CDC independently reviews. No self-acceptance or invented
Duncan musical witness.

## CDC readiness / primary references

Six checks are in D/slice-plan.md, actual pre-fix/source intake in D/ledger.md. Recipe/sketches
are uncompiled source-grounded instructions, not drop-in product patches. Existing
core/FNV/facade candidate/persistence/five-phase/sole-drain contracts are consumed,
not redesigned. Prompt size/context budget is recorded in the plan; report fit rather than skim.
Primary Mk2 Git ad812bba9c28e91fdcb269df54e30a257cfe9c7e and actual main nets above;
PRNG primary https://prng.di.unimi.it/xoshiro256plusplus.c and
https://prng.di.unimi.it/splitmix64.c; reproducibility guidance
https://rust-random.github.io/book/crate-reprod.html plus actual rand0.10.1 source.
No physical analogue,32-bit host or whole-workspace portability claim; no new investigation.
