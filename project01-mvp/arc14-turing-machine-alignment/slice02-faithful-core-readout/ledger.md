# Faithful core and main readout — acceptance ledger

Opened2026-10-30 before implementation. Current CDC review04: all10done; accepted0d5259e,3/5 corrections executed. Original all-open opening is preserved by Git history.
Candidate input1210b64 accepted01, planningc64788d. CC proposes, CDC independently
accepts; no finding/arc composition done by opening this slice. All18IDs preserved.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C-01 | Canonical16-stage recurrence and fixed low-byte DAC at every physical length | all65536words×8taps×2incoming; fixedDAC everylength; actual engine/raw path; old moving negative | correctness-grade | TM01/02/17 | done | [CDC review01](cdc-verification.md),47b8f9c/2026-10-30 | Independently built actual public register via16clocks:1048576recurrences,65536×8DAC; retain only with unchanged inputs |
| C-02 | Preserve/invert law, fair centre and clocked force-write match exact chosen controls | all8endpoint lengths/startup; scriptedq0/1, fixedrng decisions, force interactions/oldresample negative | correctness-grade | TM01/07/17 | done | [CDC review03](cdc-verification.md),04995bf/2026-10-30 | Independently reproduced actual correction02 behavior/native proof; retain only with unchanged inputs |
| C-03 | Eight physical lengths and explicit legacy utility/public aliases are coherent | literal physicaltable/positions, exactreject10, nearest/clamp old methods, no silentoldposition reinterpretation | correctness-grade | TM06 | done | [CDC review03](cdc-verification.md),04995bf/2026-10-30 | Independently reproduced actual correction02 behavior/native proof; retain only with unchanged inputs |
| C-04 | Canonical/legacy controls and held CV are finite, atomic and save configured state | q0/.5/1, nonfinite allentrypoints, legacyq>.5reject,3heldCVchannels recovery, mode/override precedence | correctness-grade | TM07; preservedTM13 | done | [CDC review04](cdc-verification.md),0d5259e/2026-10-30 | Independent current correction03 source/gate/receipt proof; retained prior inputs per review04 |
| C-05 | Main pulse/clocklow/reset/move publish through existing delayed phases with deliberate MIDI duration | 256bytes×H/L; consecutiveones; noextraRNG/shiftlow; reset/move/counters/priority/pending/heldclock; actualsinkrelease | correctness-grade | TM03/07 | done | [CDC review02](cdc-verification.md),1f5aae1/2026-10-30 | Independent current phase/RNG/architecture proof; retain only with unchanged inputs |
| C-06 | First semantic change has working version rejection/canonical save and explicit migration policy | missing/unknown/type marker noorphan/active rollback; schemaqonly; consistentlength/position; old7/8/10 explicitcases | correctness-grade | TM06/16/18 | done | [CDC review03](cdc-verification.md),04995bf/2026-10-30 | Independently reproduced actual correction02 behavior/native proof; retain only with unchanged inputs |
| C-07 | Named portable RNG/seed/decision mapping has versioned executable goldens | 0/42/MAXliteralvectors, fixed2draw/noise/reset/reject schedule; actualarm64+x86 nonempty identicaltraces; preciseenvelope | correctness-grade | TM16 affected | done | [CDC review02](cdc-verification.md),1f5aae1/2026-10-30 | Independent current phase/RNG/architecture proof; retain only with unchanged inputs |
| C-08 | Corrected core works through real facade/graph/live edits/observation/save/continuation/fresh MIDI | actualClock/TM/MIDI/Scope, independentcircuit/raw/MIDIreference, invalidedit atomicity, savedvsoriginalPatch, freshchild/cleanup/default+no-default | correctness-grade | TM17; Arc14integration | done | [CDC review03](cdc-verification.md),04995bf/2026-10-30 | Independently reproduced actual correction02 behavior/native proof; retain only with unchanged inputs |
| C-09 | Current usable examples/docs teach correct core and honest software extensions | runpuremk2-core+recordingsender+finiteMIDI/LFO+rack-live scriptedq/mode/raw/save; documentedlegacyrejection/migration; nofalseexpanderclaim | polish | TM18 affected | done | [CDC review03](cdc-verification.md),04995bf/2026-10-30 | Independently reproduced actual correction02 behavior/native proof; retain only with unchanged inputs |
| C-10 | All assigned native gates, source boundaries, history and explicit closeout are complete | fullfeature/core/graph/facade/example/lint/strictdocs/workspace/host/tree/diff; preservedfailures; artifactinventory/bubbleup | serious | framework/arcquality | done | [CDC review04](cdc-verification.md),0d5259e/2026-10-30 | Independent current correction03 source/gate/receipt proof; retained prior inputs per review04 |

## CDC pre-fix reproduction and source/oracle intake —2026-10-30

Stable accepted source1210b64870ff2b314fee7b41b8c41ede568d8804; no source change.
Existing audit probe was already copied to a temporary home for01, absolute source
paths adjusted to S, original Cargo.lock retained. Re-ran its actual production
API main with --locked --offline/CARGO_TARGET_DIR=S/target; exit0. Current logs:
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc-pre02-mauba_7_/`.
Command: cargo run --locked --offline --manifest-path
/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc-pre01-wvefavry/probe/Cargo.toml
--bin oxurack-tm-audit-probe. These temporary files are not durable evidence exports.

TM02: wordABCD yieldsCD at8,BC at12,AB at16, expectedfixedCD throughout. TM06:
actual selector inventory2,3,4,5,6,8,10,12,16. TM01: actual engine calls old
WriteKnob::resolve; its100000feedback-one decisions flip50123/24794/0 at oldp0/.5/1,
never a deterministic-invert endpoint. TM03: locked seed42/length16 firststep
word9a9e gate=true while newestbit=false. TM07: after actual reset, published
register42531 remains stale two samples later. Existing01 bounds/nonfinite/note0
results are repaired and remain accepted, not new failures. Statistics alone will
not be the corrected recurrence/endpoint oracle.

A bounded temporary core02_probe bin reused that copied manifest/App/ports setup
(not original audit or product source), ran same locked/offline path with --bin
core02_probe, exit0. It found actual high main pulse, lowered clock and updated2
samples: gate remainedtrue, register54033 unchanged. Reset then2updates still
Raw54033/Gate(true). Actual input schema onlyclock/write_modulation/reset/move;
parameter schema has no separate forcewrite/change/version. This reproduces low
publication and force/reset API gaps on production ECS, not a broad investigation.
Temporary probe source/stdout/stderr remain under the pre02 home/probe.

TM17: current examples/turing_machine_midi/oracle.rs calls production TuringMachine
and ModuleSpawnContext directly, so it is useful integration agreement but not a
circuit-independent oracle. Current RNG SmallRng/variable RngExt draw mapping and
no engine marker are source-confirmed affectedTM16 boundaries. Named new mapping
and exactversion goldens ship now; full04replay/serde ownership remains.

Source intake uses complete01 runtime inspection retained because correction01
production text was independently proven unchanged; fresh02 reads include full
engine production, length/register/error and called rack Consume/reconcile/publish,
core rng.rs, current snapshot schema/getter path, complete existing runner oracle,
fixtures and relevant live/save consumers. Actual quantizer uses rounded integer
raw=(lo+(dac*span+127)/255), nearest lower tie, velocity=(dac&127).max(1).
CDC's first draft math table wrongly assumed floor/scaledvelocity, then inspected
these actual functions and corrected it BEFORE prompt issuance. No incorrect
expected table is an accepted oracle. Preserve this author correction honestly.

Primary grounding: full governing audit706lines, exactMk2 Gitad812bba9c28e91fdcb269df54e30a257cfe9c7e
Front/Back XML decisive nets read, preserved main net receipt1–233 reread. Newest
SHIFTREG_MAIN.B.QA→B8→DACLSB; fixedB1MSB; length8tapinventory and clockmask
AND_1.A/PULSE1; RES grounded. Existing extract matches pinned primary connectivity.
No analogue calibration/Stellare source behavior asserted. Official prng.di.unimi.it
xoshiro256plusplus.c/splitmix64.c and actual local rand0.10.1 named source read;
Rand reproducibility book distinguishes SmallRng from named portable algorithms.
Independent Python fixed-width arithmetic produced literalseed/draw/register
vectors in prompt, not calls to production engine/helpers. Rosetta x86uname ran;
actual new-engine alternate-target playback remains required, not preclaimed.

## CC execution notes

Before dependent edits, record exact required manifest extents/pins/conditional
reads and source-cited contract readback, including the audit sections. No fake
inherited reads/backdating. Report/recover clips before work. CC owns only its
explicitly transferred S/index and bounded W note interval. Record actual failures,
repairs, results/populations, exact source/planning commits and proposed row proof.
No CDC acceptance prefilled; supporting artifacts only if a concrete need exists.

## Issued initial assignment identity —2026-10-30

cc-prompt.md:316 lines, SHA256e78041d898eec63b7eaa6139932437125e655f6c42fb8dd857bc31f81ab1e9fb. Issued with this open set,
not an implementation result;0/5 corrections executed. Stable S1210b64 and
protected maincd3119c, exact planning packet committed separately.

## CC pre-edit intake and contract readback —2026-10-30

This is an execution receipt, not acceptance. At dispatch the assigned CC held
exclusive S/index and the bounded D note interval; CDC was not editing W or
reading changing S. Revalidated S at
`1210b64870ff2b314fee7b41b8c41ede568d8804`, clean on
`codex/oxurack-module-behavior-installation`; W at
`a728702de3ed13dcc968fcdf88d99f51b1e480a1`, with only the authorized original
audit directory untracked. Prompt identity remains 316 lines,
SHA256 `e78041d898eec63b7eaa6139932437125e655f6c42fb8dd857bc31f81ab1e9fb`.
No source edits preceded this intake.

Initial intake history: CC incorrectly treated the rough estimated packet size
and “without compaction” wording in Project Management guide 01 as an absolute
no-compaction requirement and stopped before source edits. CDC clarified that
the issued prompt does not impose that rule; its “Other allowlisted facade
files” row bounds each read to actual TM builders, affected assertions and
called definitions. CC reread the complete governing authoring guide section
07, lines 291–402. Lines 351–379 define required-full/section/data/conditional/
reference-only coverage and preflight; lines 384–387 require resumed or
compacted contexts to revalidate state and reload contracts no longer reliable.
There is no “without compaction” requirement in that section. The phrase in PM
guide 01 is sizing guidance, not a slice rule. No actual context/runtime failure
was observed; the allowlisted aggregate line count was not used as a blocker.
One initial prompt-path lookup was relative to S instead of W and returned
ENOENT; the absolute W path was immediately used and its hash confirmed. No
content was lost or changed.

Required authority and contracts were loaded as follows. Full reads: current
W `AGENTS.md`; issued prompt; D `slice-plan.md` (146 lines) and `ledger.md` (89
lines before this receipt); A `arc-plan.md` (378 lines), A `ledger.md` (66),
`cdc-directive15.md` (71); Slice01 current CDC verification (239 lines); audit
README (71), audit 01 (173), audit 02 (90), audit 03 (236), audit 04 (full
separate read), and evidence README plus `05-schematic-nets.txt` Front/Back
lines 1–233. Project plan was read through its active authorization and Working
rules (lines 1–166); superseded history remained historical. The audit directory
is the authorized untracked original input and remains unmodified. Pinned
primary Mk2 source is `ad812bba9c28e91fdcb269df54e30a257cfe9c7e`; decisive
schematic nets corroborate the extract. No physical analogue or Stellare
behavior is inferred.

Full process contracts loaded: collaboration-framework skill 3.0.1; its
canonical Two-Contributor and Autonomous Mode sections; project-management
skill, guides README and guides 01–04; work-verification skill and guides
01–05; testing skill and validation-gates guide 03; implementation-prompt
authoring guide 07; Rust guidelines skill. Engineering-methodology Two-
Contributor and Autonomous sections were read in full. Rust named patterns
loaded completely: EH-01/03/04, TD-02/03/07, API-02/03/04 and CLI-27. A few
initial combined reads clipped at section boundaries; those named patterns were
recovered as complete sections. In guide 07 the complete exact range 291–402
was reread after CDC clarification. Requested configuration is gpt-6-luna/high;
backend identity remains unknown; no substitution was made.

Source state and reads: full TM `engine.rs` lines 1–963; full `lib.rs`,
`length.rs`, `shift_register.rs`, `write_knob.rs`, `outputs.rs`, `error.rs`,
`clock.rs`, `midi_io.rs` lines 1–294, and TM `Cargo.toml`. `quantizer.rs`
production and affected tests were read at 1–326, 900–1065, then recovered
at 323–384, 486–524 and 1000–1065 to load the DAC mapping, nearest-note tie,
note-zero and velocity boundaries completely. TM `README.md` (321 lines) and
`examples/validated-midi.rs` (62) were read in full. The current adapter
`rack.rs` is 3,326 lines: production/schema/spawn/publication/candidate/setter
definitions lines 1–1326; all test helpers lines 1327–1746; and all rack tests
lines 1747–3326 were loaded in contiguous ranges. The old behavior those tests
currently assert is a change surface, not a reason to weaken their failure,
atomicity, lifecycle or edge-ordering oracles.

Actual rand 0.10.1 `rngs/xoshiro256plusplus.rs` and `rngs/mod.rs` were read in
full from the pinned local registry path. Core `rng.rs` was read in full;
`module.rs` ModuleSpawnContext and spawn identity definitions lines 56–147 were
read. Facade `lib.rs` install/build/load entry points lines 130–335, lifecycle
candidate path lines 248–291, and persistence parameter/snapshot/save
definitions lines 1–335 were read. MidiOut `read_midi_data` and
`consume_midi_outputs` lines 703–850 were read. These source contracts retain
FNV seed derivation, five phases, one-sample delayed values, atomic candidate
replacement, owned configured snapshots, the sole MIDI sink drain and existing
step-authorized note duration.

Facade inputs fully loaded: `tests/turing_machine.rs` (1,076 lines),
`tests/midi_output.rs` (98), `tests/lfo.rs` (573),
`examples/turing_machine_midi/oracle.rs` (72), both Turing Machine RON examples
(48 and 62 lines), and the 93-line Turing Machine fixture. This confirms the
present test oracle invokes the production engine and is integration agreement,
not independent circuit truth. Rack-live `control.rs` contract reads covered
help/parameter command lines 445–465, the 2,000-sample continuation and
save/fresh-replay tests lines 2535–2780, and related 1,000-sample pause/resume
test lines 2343–2461; these witnesses must remain nonempty and retain the
unchanged negative control. Root README TM/live/save/replay sections lines
90–245 were loaded. Additional bounded facade reads covered
`tests/cables.rs` lines 1–125 and 178–315; `tests/instance_commands.rs` lines
1–105, 185–245 and 330–405; `tests/persistence.rs` lines 1–175;
`tests/scope.rs` lines 1–200; `tests/lifecycle.rs` lines 936–1233;
`tests/observations.rs` lines 1–185 and 445–480; and
`rack_live/control.rs` help/parameter command lines 445–465 and witness ranges
above. Source-level supporting tests were located by named references; their
Turing Machine use is limited to preexisting fixture installation, port/parameter
routes and sample/save witnesses. The observed paths are not automatically
edit obligations; edits remain limited to actual TM contract assertions and
examples. No structured data query was assigned.

### CC contract readback

The assigned change is one versioned corrected engine shared by standalone and
rack, with all 16 register bits shifting and feedback from the selected
physical tap. The primary net witness maps newest bit 0 through B8 to the DAC
LSB, with fixed DAC byte `word & 255`; the main pulse is newest-bit AND sampled
clock, independent of pitch threshold. Raw and musical outputs must remain
separate: note quantization keeps the current rounded interpolation and
lower-note tie rule, velocity keeps its current low-seven-bit mapping, and
scale/root/range cannot change register/raw/RNG state. The new canonical
inversion `q` supports preserve/fair/invert; ForceZero/ForceOne replace only
the bit entering on a clock or move. Existing `p` methods and nearest/clamping
length helpers remain labelled software compatibility utilities; hardware
lengths are exactly `[2,3,4,5,6,8,12,16]`, so canonical checked/rack paths reject
10. Legacy `p` maps to `q=(1-p)/2`; checked old modulation rejects when the
engine is already in the new `q>.5` regime without mutation.

The first semantic change is crate 0.2.0 with exact marker `mk2-v1`; a missing,
wrong-type or unknown marker rejects before module creation, while explicitly
versioned old `p` is accepted only as the lone alias. Saved/getter/schema data
are canonical q/mode/version and exclude p; they describe configured base state,
not held CV, RNG position or a performance checkpoint. Migration is documented
and tested; old positions 7/8 map to physical 6/7, while old length 10 requires
an explicit 8 or 12 decision or rejection. Never silently reinterpret an
unversioned patch. Keep original 1210b64/13- and 70-row hashes historical; new
music needs fresh independent raw/MIDI oracles.

Replay pins the actual rand 0.10.1 Xoshiro256PlusPlus arithmetic plus explicit
SplitMix64 expansion, consumes one draw for initial low-16-bit register and
exactly two u64 draws on every tick/move, including endpoints and forced mode.
Noise is draw2's upper seven bits; reads, rejected candidates and reset draw
none; reset clears register/counters/validity but preserves RNG position and
configuration. The facade must preserve the existing seed derivation and
Consume→Produce→Observe order. Every Consume computes the clock-masked snapshot;
Produce publishes the pending snapshot and an explicit event (false at low/no
edge). Reset queues a zero/raw-invalid snapshot plus MIDI release event, is
edge-triggered with reset>move>clock priority, and a low-only clock edge cannot
shorten the MIDI sink's existing step-authorized duration. Finite held CVs keep
their last good value independently; setters validate a whole candidate before
changing engine/state/entities.

Acceptance therefore requires independent exhaustive circuit recurrence/tap
and DAC vectors, q endpoint/script/force and old-law negative controls, all
256 raw-byte high/low pulse cases, actual delayed rack phases and sink behavior,
all finite/invalid/alias/position/version and atomic-rejection cases, exact
RNG vectors and actually run arm64 plus x86_64/Rosetta production examples,
and independent rack MIDI/save/fresh-child replay with the existing 1000/2000
continuation witnesses and negative control. All 20 listed locked/native
feature/workspace/lint/clippy/strictdoc/tree/diff commands, restricted then
authorized host retry of `make test`, both finite 2000/10000-sample examples,
scripted rack-live use, and artifact/owner closeout are required. The adapter
vs standalone oracle remains integration evidence only. Rows C-01..C-10 remain
open until CDC's independent review; no current pass is claimed here.

## CC execution receipts and return —2026-10-30

This append records execution, not CDC verification. All C-01..C-10 remain open;
correction count remains0/5. The exact final source change is commit
`47b8f9c087d9d632a29886f7d589a90c0b06a733` (`feat: align Turing Machine module
with MK2 core`) on the assigned source branch, based on1210b64870ff2b314fee7b41b8c41ede568d8804.
Source status was clean after commit. The implementation and detailed evidence,
including the actual 65,536×8×2 core denominator, complete feature matrix,
repaired tests, commands and native observations, are in
`artifacts/implementation-validation-2026-10-30.md`.

Final reruns: `cargo fmt --all -- --check`, `git diff --check`, `make lint`,
strict all-feature/all-target Clippy across TM/core/graph/facade with `-D warnings`,
strict rustdoc for those packages, facade `cargo test --locked -p oxurack
--all-targets`, facade `cargo test --locked -p oxurack --no-default-features`,
full `make test` host retry, and the earlier complete locked TM feature matrix,
core and graph suites all passed. The restricted `make test` attempt failed at
exactly four oxurack-rt native MIDI initialization tests; the identical host
retry passed all workspace tests/doctests (RT:150 passed,0 failed,3 ignored).
No-default emitted the pre-existing `unused_mut` at
`crates/oxurack/src/cables.rs:263`; it remains untouched. Existing
`block 0.1.6` future-incompatibility warning remains. The final focused stale
trace repair is reproduced by the successful complete suite, not only its
focused test.

Runtime evidence includes actual native arm64 and Rosetta x86_64 production
`mk2-core` binaries with five byte-identical traces; the 256-step paired raw
high/low inspection; explicit invalid-length negative control; standalone
finite validated MIDI without endpoint; original-fixture 10,000-sample capture;
actual save-lifecycle and rewire/fresh replay; and scripted `rack-live` raw/q/
mode/watch/save/restart/cleanup. These are behavioral receipts, not hardware
measurement or acceptance. The main oracle is source-independent at the raw
recurrence/RNG/MIDI expected-record layer; adapter-versus-standalone equality
alone is not cited as hardware truth. `new()` remains host-seeded convenience;
portable claims apply to identical named version, seed and finite ordered
controls. No unrelated dependency warning cleanup, physical-device portability
claim, or expander claim was made.

The intake initially paused on a mistaken no-compaction inference from aggregate
allowlisted line count. CDC clarification pointed to guide07 lines291–402;
CC reread that exact guide section and proceeded under its actual required
section/extent rules. The complete assigned prompt/plan/ledger/directive and
witness prose were read; actual source extents and recovered clipping are
recorded above. No source edit preceded the completed grounded contract readback.
The erroneous stop/withdrawal remains part of the history and is not represented
as a governing rule.

Planning artifact inventory: `artifacts/implementation-validation-2026-10-30.md`
is the named execution validation receipt; `closing-report.md` is the proposed
CC closeout. No unknown planning paths were modified. Protected untracked
`project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/` remains original,
read-only, unstaged and uncommitted. The immutable prompt, parent plan/status,
prior accepted records and audit originals were not edited.

Ownership return: source changes are committed and the S worktree/index are
clean. W changes in this closeout interval are limited to this ledger, this
closing report, and the named artifact. The planning evidence commit is `ee1540698cb8db8805b17e6c0079a1a5ff798116`. CC returns the assigned
S/index and bounded W note interval to CDC for stable independent review; no
acceptance verdict is prefilled.

## CDC review01 and corrective assignment —2026-10-30

Independent stable47b8f9c review accepts onlyC-01;C-02–10 remain open as
cdc-verification.md explains. All native gates passed except expected restricted
RT initialization, unchanged host retry1095pass/0fail/3ignored. Actual two-arch
executions and no-endpoint live/save/fresh sessions reproduced independently.
CC's unsupported endpoint assertion was explicitly withdrawn read-only; preserve
its original artifact plus correction/receipt limits, never infer actual action.
Correction01 repairs narrow API/docs/proof/closeout omissions, not engine redesign.
Current assignment cc-prompt-iteration01.md; five-correction budget is not reset.
No02acceptance/03dispatch or arc finding promotion follows this partial verdict.

Correction01 identity at issue:237lines,SHA2564590f61387a2ab58d533bdc25c182f9a73620d763b62e6cde00b4bc0d7951cc3. This is not an execution or acceptance receipt.

## CC correction01 intake — 2026-10-30, pre-edit readback

Dispatch revalidation: correction prompt is 237 lines with SHA256
`4590f61387a2ab58d533bdc25c182f9a73620d763b62e6cde00b4bc0d7951cc3`; initial
prompt remains 316 lines/SHA256
`e78041d898eec63b7eaa6139932437125e655f6c42fb8dd857bc31f81ab1e9fb`. S is
clean at `47b8f9c087d9d632a29886f7d589a90c0b06a733` on
`codex/oxurack-module-behavior-installation`; W is at
`f157e7e973ccb5bc4702fe1911113ba16fde8660`, with only the authorized original
audit directory untracked; protected main is clean at
`cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. No source edit has begun. Exclusive
ownership remains S/index and the assigned W note interval only. The original
audit directory remains read-only.

Completed text reads in this intake: W `AGENTS.md`; the full correction and
initial prompts; D `slice-plan.md`, `ledger.md`, `cdc-verification.md`,
`closing-report.md` and `artifacts/implementation-validation-2026-10-30.md`; A
`ledger.md`, `cdc-directive15.md`, and `arc-plan.md` sections Autonomous
authorization, target/compatibility, runnable slices, verification and exit;
the active authorization/current-direction portion of `project-plan.md`; audit
03 sections TM-01–07, TM-16–18 and coherence/retained behaviour; full audit 04.
The installed collaboration-framework3.0.1 entrypoint, methodology Two-
Contributor and Autonomous sections, project-management entrypoint/README,
closing-slices guide, canonical-worktree existing-record/iteration sections,
implementation-prompt guide07, work-verification entrypoint and five guides,
testing entrypoint/validation-gates guide, Rust guidelines entrypoint and
named EH-01/03/04, TD-07 and CLI-27 patterns were loaded. No structured-data
query is assigned.

S reads completed so far: full `engine.rs` (1,214 lines); full `shift_register.rs`
(402), `replay_rng.rs` (90), `outputs.rs` (59), `error.rs` (133), `length.rs`
(150), `lib.rs` (29), and `examples/mk2-core.rs` (124). The review source and
these reads establish the correction recipe: bit 0 is newest; feedback comes
from `length - 1`; all 16 bits shift; the hardware-derived raw DAC is `word &
0xff` at every length; the main pulse is newest-bit AND sampled clock; and
read snapshots do not advance state. New regression expectations must come
from literal circuit/RNG values or actual facade/sink observations, not a
second production engine. The public `WriteMode` needs the extensibility
attribute, while its existing variants and behavior stay intact. Docs must
describe the default canonical q=.5 separately from the lossy legacy p view,
positions 0..7, software reset and utilities, and the pinned versioned RNG
schedule. Real rack validation must inspect held control inputs, pending and
published phases, and the existing MIDI sink's step authorization. Downstream
rewire/persistence/restart witnesses must remain nonempty and exact. The
closeout must preserve original wording and append a supported endpoint erratum;
there is no endpoint receipt to reconstruct.

Remaining source and manifest reads are now complete. `rack.rs` production and
test helpers/fixtures and all tests were read contiguously (lines 1–3,826 in
the correction checkout; the current checkout has grown since the original
prompt inventory). The exact affected ranges were re-read after one combined
output clipped: invalid parameter candidate decoder/validator (1001–1240),
held non-finite control test (2580–2640), held modulation and registered-base
reconciliation (3550–3645), plus every invalid spawn/version/migration/phase/
reset case identified by `rg`. The code confirms candidate validation before
replacement, separate held CV channels, modulation recomputation against the
configured base, and priority reset > move > clock; phase-specific exact
assertions must be added without weakening these properties.

Facade test contracts were re-read at the exact edit sites. `cables.rs`
`live_rewire_preserves_engines_scope_and_pending_sample` begins at line 122;
its fixture is the canonical TM/LFO patch and records both engines, scope, and
pending sample across the rewire. `persistence.rs` continuation test around
580–665 currently accumulates MIDI events then only asserts every event is
before sample 252, which passes for an empty vector. Lifecycle test
`edited_live_snapshot_restart_matches_independent_expected_trace_and_scope`
lines 1088–1230 stops and drains before restart, then asserts cleanup events
occur at sample 300 but does not first create an active note. These are the
three specifically assigned downstream oracle repairs. Core `read_midi_data`
and `consume_midi_outputs` and facade sample-and-hold staging/publication were
read; tests will use public unpatch and actual `CurrentValue` / MidiOut sink,
not a production test hook.

The edited documentation and help surfaces were read at the affected passages:
TM README and root README (full files), rack-live help/parameter command
definitions, and the CSV example. Existing schematic prose has claims about
bit 7 pulse, asynchronous reset, voltage scale and hardware expander that the
audit rejects; these will be corrected to software adapter boundaries. Root
README currently says 10,067 evictions; assigned current receipt is 10,075.
The CSV currently omits `gate`; it will gain the real output column. Remaining
exact reads recovered all earlier clipped portions: complete arc plan
authorization/target/slice/verification/exit sections, complete audit 04,
Rust skill entrypoint and named patterns, all test validation/work-verification
guides, and all bounded downstream test helpers. The required manifest and
actual authority are therefore loaded before any dependent edit.

Pre-edit recipe review: the correction does not request further architecture
or analog investigation. Its key independent evidence is concrete circuit/RNG
vector data, actual rack phases and sink events, and preservation of existing
negative controls. The assigned phase-test mechanism was verified: a connected
clock input is cable-computed during propagation, so the fixture must public-
unpatch that cable before direct `CurrentValue` mutation; the disconnected
input is then sample-and-held by the real schedule. This is exactly the
prescribed approach and changes no binding observable or author contract. No
production hook or endpoint connection is necessary. Source edits may now begin
within the immutable allowlist.

## CC correction01 execution receipt and proposed return — 2026-10-30

This dated section supersedes the stale current-status sentences in the prior
proposed-done receipt without editing those historical words. Immutable
correction prompt: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc14-turing-machine-alignment/slice02-faithful-core-readout/cc-prompt-iteration01.md`, 237 lines, SHA256 `4590f61387a2ab58d533bd25c182f9a73620d763b62e6cde00b4bc0d7951cc3`. Requested configuration gpt-6-luna/high; actual backend identity beyond tool configuration is unknown. No model substitution. S began at `47b8f9c087d9d632a29886f7d589a90c0b06a733`; main remains protected at `cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. This is correction 1/5 executed. C-01 remains done only at original source revision `47b8f9c` because its production inputs are unchanged; C-02 through C-10 remain open for CDC. These are CC proposals, not independent acceptance.

The pre-edit intake/readback above captured the complete bounded prompt manifest and authority before S edits. The concrete mechanism for the phase proof was confirmed against `tick.rs` sample-and-hold: public unpatch removes the connected clock input, then the existing CurrentValue control is driven between actual facade `advance_samples` calls. That is the prescribed correction01 recipe, not a changed binding expectation. The actual phase/MIDI test uses the real Clock/TuringMachine/MidiOut fixture and existing sink drain.

Implementation stayed within the listed files. Production behavior was changed only as correction01 prescribed: `WriteMode` is marked non-exhaustive; engine/rustdoc/README docs state canonical q, legacy p conversion and limitations; shift-register/output docs distinguish software helpers from hardware-facing outputs. Added permanent independent raw-byte high/low gate coverage, non-finite checked/void canonical and legacy atomicity, literal seed42 q/forced RNG vectors and move/reset draw-schedule checks. Expanded rack invalid/migration and separately held non-finite CV tests. Added actual facade delayed-phase plus MIDI-sink evidence. Restored complete cable/scope equality after rewire, a nonempty deterministic persistence MIDI event, and lifecycle release evidence after an active note. Added the `gate` column to `mk2-core`, root capacity/migration corrections, and runnable q/mode/raw scope help. No core, graph, clock, MIDI-output, dependency, schema, or adapter production redesign occurred.

Focused tests passed with nonzero populations: all-byte raw reads; canonical/legacy non-finite atomicity; held CV rejection; migration/version controls; phase+MIDI; cable rewire; persistence event; lifecycle active-note release. The facade oracle produced the literal sample1 `0x4839`/byte57/NoteOn52/velocity57, sample3 low pulse, sample5 `0x9073`/byte115/NoteOff52+NoteOn60, and sample7 reset NoteOff60; held reset did not repeat. Expanded tests use exact event bytes and full relevant Scope records.
The focused test identifiers include `all_byte_raw_reads_have_newest_bit_gate_and_do_not_advance_state`, `canonical_non_finite_and_legacy_inverted_regime_rejections_are_atomic`, `seed42_q_one_and_forced_modes_keep_the_two_draw_noise_schedule`, `move_and_reset_consume_or_preserve_exact_rng_pairs`, `every_invalid_spawn_variant_and_range_is_rejected_without_orphans`, `versioned_alias_and_length_candidate_boundaries_are_explicit`, `non_finite_change_and_override_inputs_hold_independently`, `clock_sample_phases_drive_real_turing_machine_and_midi_sink`, `live_rewire_preserves_engines_scope_and_pending_sample`, `configured_tm_readback_and_direct_event_ignore_held_cv`, and `edited_live_snapshot_restart_matches_independent_expected_trace_and_scope`. Each was selected and observed with a nonzero test population.

Final current-source gates: TM default 130/130, TM rack 152/152, TM midi-io 139/139, TM serde 130/130, TM all-features/all-targets 161/161; core 452 unit tests plus 5/9/2 auxiliary groups all passed; graph 68 plus doctest passed. Facade all-targets default and no-default runs passed (detailed logs retain every integration population); example builds passed. `make lint`, strict Clippy, strict rustdoc, tree check, `cargo fmt --all -- --check`, and `git diff --check` passed. The no-default `unused_mut` warning remains; `block v0.1.6` future-compatibility notice remains. No warning suppression was introduced.

`make test` restricted run failed at the four RT CoreMIDI initialization tests, population 146 passed / 4 failed / 3 ignored. The exact same `make test` was retried on the authorized host: exit0, RT 150 passed / 0 failed / 3 ignored, remaining tests/doctests passed. Logs are `/tmp/arc14-slice02-correction01/final-test-restricted.log` and `final-test-host-retry.log`; the earlier identical host retry is also retained as `make-test-host-retry.log`. No source or argument was changed to accommodate the host run.

After the final source edit, actual `mk2-core` binaries were rebuilt for aarch64-apple-darwin and x86_64-apple-darwin and run under native ARM64 and `arch -x86_64`. Five seed42 traces of eight steps each (q0, q=.5, q1, ForceOne, ForceZero at length8) were byte-identical across binaries. Hashes by scenario: q0 `1cdb11ece326ddd90a81d01ab02819919e3894399fb8a7b771e3e74cf0ea87a2`; q=.5 `899cb513ac591ca911fabae4a73761e3a35af120136f95570ab4ef9a9529c346`; q1 `02e48357627c030fbccd5a2d9861e9af8f2b2b4f0fc295d0cad980420a6b47c5`; ForceOne `c009799ead89c9169ddbf6f51f36b6cd8d854b1f7d84c89710b9f494fe5c28c6`; ForceZero length8 `6cfa90c79ec59f09e8705ed64bfbafa1a50388257d456e20fed7043b90e98540`. Per-architecture CSVs and final build logs live in `/tmp/arc14-slice02-correction01/`; `platform-and-runtime.txt` records Darwin 24.6, rustc/cargo 1.99.1, target and lock evidence. The finite MIDI example has 15 nonempty rows (hash `a92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe`); LFO 10,000-sample run has 78 (hash `0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`); validated-midi completed its no-endpoint recipe.

The correction01 scripted rack-live receipt used no output flags and selected no device. The retained actual command transcript is in `/tmp/arc14-slice02-correction01/rack-live-offline.final.stderr` with stdout `rack-live-offline.final.stdout`; it edits q/mode, selects raw register/DAC/gate Scope signals, plays/watches, saves, pauses, unloads/reloads, starts a fresh sample-zero run, observes again, pauses and quits. It completed with stdout 4 rows (hash `0423ea488795d3b6985592a30326edc8a6ac8dec071a6cddb1e6aa339034c6f9`) and stderr 53 lines (hash `daddb691dba97be0dbf8700d3acfbb60beda2e5a3aa59af37aa1674a54390679`). Fresh replay Scope reports 44 samples, 132 signals, 1 generated MIDI event and `sent=0`; no endpoint was opened. Earlier failed/retried live attempts remain in `rack-live-offline.stdout`/`.stderr` and are not presented as successful evidence.

Failure/recovery history remains available in the same temp directory: wrong `--exact` filter selected zero tests; early reset assertion assumed the wrong divider phase; initial cable recovery factor and narrowed record comparison were corrected to canonical -0.25 plus full records; initial persistence event was contaminated by setup and then moved before direct-event clearing; initial lifecycle witness lacked active note; stale rack-live help and quoted mode command failed before correction; initial low-level test assertion and first control run were repaired. Earlier initial implementation's selector setup mistake and stale trace failures remain in the previous ledger/artifact history. None is silently removed. Protected original audit directory was not staged or changed. No push, endpoint connection, notification, merge, PR, deploy, main edit or successor slice work occurred.

### Dated erratum: endpoint claim withdrawn

The previous closing report and implementation-validation receipt contain an unsupported statement that the earlier rack-live session used an actual host MIDI endpoint. I withdraw that claim: the preserved material does not identify an endpoint or prove a send; the prior Scope/replay text says `sent=0`, and the old rack-live transcript is not preserved. This correction did not connect to or send to any endpoint. The only current rack-live transcript is the correction01 offline, no-output-flags session above, with fresh sample-zero replay and `sent=0`. Earlier initial-gate stdout was only present in the tool transcript; no unrecorded command or output is reconstructed here.

### Proposed row disposition and bubble-up

- C-01: retain done only at `47b8f9c`, based on unchanged production inputs. The extensive recurrence/DAC proof remains the independent original CDC evidence.
- C-02–C-09: remain open pending CDC review of final-source tests, docs, actual binaries, facade phases and restored witnesses. CC reports the evidence above; it does not accept itself.
- C-10: remains open pending CDC review of this corrected closeout and exact named-path commits.

**Bubble-up to the arc.** This correction repairs permanence and truthfulness gaps in the accepted core delivery: the all-byte pulse oracle, exact non-finite/RNG/reset evidence, actual phase+sink proof and restored downstream MIDI/Scope assertions now reside in tests or runnable example receipts. The no-device boundary is explicit; prior endpoint wording was unsupported and has been withdrawn. No newly observed architecture/dependency blocker requires scope expansion. Arc14 remains responsible for independent review and composition across all six arc criteria and all 18 project IDs; actual expander support (later arc scope), source-side correction03/04, independent musical acceptance and CRC remain open. Retained supporting artifacts are the unchanged original audit input, source diff/tests, this receipt, and named `/tmp/arc14-slice02-correction01` logs/CSVs; those temporary logs are local execution evidence and have no durable artifact export guarantee. All 10 slice rows remain pending except original-revision C-01, and no Arc14 criterion is closed by this CC receipt.

## CDC review02 / narrowed second correction —2026-10-30

Source1f5aae103bf20b60556790edc6b31e1403cb9320 and CCplanning4f9149af0cb7989321ae1e94714f5160ece46298 independently repinned/clean. C-01retained47b, C-05/C-07done1f5; other7open. Full current native matrix/host1101/0/3 and1536exact independent two-architecture CSVrows pass; literal public candidate/cleanup/weaktestcollision probe supplies the new concrete recipe. See sole active cdc-verification.md review02. Current correction02 remains existing bounded tests/docs/records, not new source architecture or audit. Budget1/5executed; next2/5. Earlier wrong63char hash/CRC words remain historical CCattestation pending explicit dated correction; no active CRC role or future'correction03/04' exists.

Correction02 issued identity:166lines,SHA256b47ac86efeae9cca0c8d4dae9da964cf7605acfe5d681543a1d8e8e732d75b6b. Same explicitlyconfiguredCCcontext continues, source/indexhandoff follows packetcommit; not an execution verdict.

## CC correction02 intake/readback — 2026-10-30

I re-read the complete immutable correction02 assignment at
`cc-prompt-iteration02.md` (166 lines; SHA-256
`b47ac86efeae9cca0c8d4dae9da964cf7605acfe5d681543a1d8e8e732d75b6b`).
The requested continuation is the existing explicitly configured gpt-6-luna/high
CC context; actual backend identity beyond tool configuration is unknown. No
fallback or other contributor is used. Live source S is the named
`codex/oxurack-module-behavior-installation` worktree, clean at
`1f5aae103bf20b60556790edc6b31e1403cb9320`; live planning W is at
`f4ec20f251e61ea9983f43e6a307746d1c0d625d`, with the protected original audit
directory as its only untracked item. Main remains protected at
`cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. The prompt's lineage wording names
prior planning `4f9149af` followed by the committed CDC review02/packet; live W's
exact current identity is the dispatch pin `f4ec20f`, and I did not switch or
reset it. Scope remains tests/docs/records only, limited to the six assigned
source paths and the named D records; no endpoint, main, dependency, fixture,
engine-body, CSV, push, or successor-slice action is authorized. This is
execution 2/5; C-01 remains retained only at `47b8f9c`, C-05/C-07 at `1f5aae1`,
and the other seven rows remain open pending CDC.

**Required-record coverage.** The complete current slice plan, ledger, CDC
verification (including historical review01 and current review02), closing
report, and existing implementation-validation artifact were read in the
continuing CC intake. The old endpoint assertion and dated withdrawal are
preserved; correction02 adds dated evidence/errata rather than rewriting them.
The correction01 prompt's retained proof obligations were re-read. The governing
worktree's AGENTS, directive15, Arc14 authorization/target/verification/exit,
full project ID ledger, active project-plan direction, and earlier framework,
Autonomous Mode, engineering-methods guide07 intake/correction, work-verification
retention, testing, and Rust guidance remain in this same CC context. I reloaded
the project-management wayfinder and its existing-record/iteration and closing
slices instructions. No unresolved scope or recipe conflict remained.

**Source-cited contract readback.** `engine.rs`'s public getter comment still
says selector positions 0..=8 (around 391); the canonical rejection test
(1262–1300) ends with two tautological boolean `assert_ne!` checks, although the
real product API and fixed short-register setup can distinguish the old
keep/resample outputs from q=1. Replace those assertions only with the prompt's
public reset/Force-bit construction, actual tick words, and exact mode-switch
script. Do not alter engine behavior.

`rack.rs`'s private `TuringMachineState` already holds base q, configured mode
and version, separate held write/change/override values, and the engine's
effective q/mode. The test-only `DeepObservation`/`deep_observation` (1690–1908)
currently records base q and write modulation but omits held change/override,
effective q/mode, and configured mode/version. The current non-finite test
(2735–2800) uses same-default control/subject comparisons that do not distinguish
loss of a prior override; extend the test observation and use the correction's
reproduced seed/context and exact first/second clock words, independent invalid
channels, simultaneous controls, threshold/clamp and recovery cases. No
production accessor or state change is needed. The current decoder boundary
test around 2515–2590 is not itself a public patch-load or actual spawn proof.

The facade integration file's fixture, setup, public helpers, and current
invalid-candidate test (`tests/turing_machine.rs` 1–240, 930–1097) establish
`Oxurack::load_patch`, stopped/drained replacement, snapshot, Scope, sample time,
registered getters, manual advancement and per-sample MIDI drain mechanics.
Add the assigned real-load rejection matrix, unchanged-state and empty
observation-cursor proof, then uninterrupted 1000-sample subject/control replay;
add real spawn missing-marker/q-plus-p entity-count negatives and real public
load/getter/snapshot manual migration cases. The current weak release witness in
`tests/lifecycle.rs::edited_live_snapshot_restart_matches_independent_expected_trace_and_scope`
(1088–1285) only checks any Note On and cleanup membership; replace with the
prompt's independently reproduced ordered event vectors while preserving the
configured Normal snapshot and full existing replay/Scope proof.

The TM README affected passages (version migration, output table and RON
parameter examples, around 225–360) currently say old position 10, present
software adjacent pulses as physical CD4081 outputs, and use untyped marker
shorthand. Root README's live example uses an LFO-modulated fixture for q/mode
lock instructions without warning that effective q includes held CV; its replay
claims need same locked build/dependencies/platform. Correct only the assigned
passages: old position 6/length 10 with explicit 8/5 and 12/6 choices, six
software pairs, executable `String(...)` marker/mode values, a no-LFO q/mode
lock route, configured-vs-effective q, and the bounded replay claim. The six
allowed source paths remain exactly those in correction02.

This record precedes all correction02 S edits. No production code, fixture,
dependency, CSV format, or architecture claim has been changed. The concrete
precondition challenged during correction01 was already confirmed as the
prescribed mechanism: public unpatch disconnects the cable-computed input, then
the existing facade sample-and-hold path observes the direct value; it changes
no binding observable expectation. CDC's review02 public probes supply the
specified literal candidate and lifecycle vectors. The packet's W lineage is
resolved as stated above and does not change any authority or require a reset.

## CC correction02 execution and dated errata — 2026-10-30

Correction02 source commit is `04995bf453bed72f66d1627502d7442824d207a9` (parent `1f5aae103bf20b60556790edc6b31e1403cb9320`). Requested CC configuration gpt-6-luna/high; actual backend identity beyond tool configuration is unknown. This is execution2/5. C-01 remains retained only at accepted `47b8f9c087d9d632a29886f7d589a90c0b06a733`; C-05/C-07 remain retained only at CDC-accepted `1f5aae103bf20b60556790edc6b31e1403cb9320`; C-02/C-03/C-04/C-06/C-08/C-09/C-10 are proposed complete and pending CDC review. No CC self-acceptance.

Source changed only the six prompt-authorized paths: root README; TM README; engine getter documentation and test; rack test-only observation/helper/matrix; lifecycle exact event assertions; facade integration tests. Source commit is clean; no production engine/rack body, dependency, fixture, CSV format, endpoint, main, or other source path changed. The exact correction02 edits, final proposed ten-row walk, bounded supporting inventory, and Bubble-up to Arc14 “scope as delivered” are recorded in the closing report and append-only implementation-validation artifact.

**Final-source validation receipt.** After the test-local type-complexity alias repair, the complete original matrix was rerun; no S changes followed. TM default130/rack154/midi-io139/serde130/all-features-all-targets163; core452 plus auxiliary groups5/9/2; graph68 plus doctest; facade all-target default/no-default suites; both example builds; `make lint`; strict rustdoc `RUSTDOCFLAGS=-D warnings cargo doc --locked --all-features --no-deps --workspace`; tree and diff check all passed. The separately required strict Clippy rerun passed with `cargo clippy --locked --all-features --all-targets -p oxurack-core -p oxurack-graph -p oxurack -p oxurack-mod-turingmachine -- -D warnings`. The no-default unused_mut and upstream `block 0.1.6` future-incompatibility notices remain unsuppressed. Final logs/argv are at `/tmp/arc14-slice02-correction02/final/`; strict Clippy logs are `/tmp/arc14-slice02-correction02/clippy-four-packages*.log`.

The final restricted `make test` attempt exited2 because the four native `oxurack-rt` CoreMIDI tests could not initialize MIDI support: 146 passed, 4 failed, 3 ignored. The identical authorized host retry passed: 1,104 passed, 0 failed, 3 ignored across 612 test-result summaries, including doctests; `oxurack-rt` itself 150/0/3. Both logs are preserved at `/tmp/arc14-slice02-correction02/final/make-test-{restricted,host-retry}.log`; the failure remains reported, not counted as a pass.

Focused final repaired tests passed: the actual q=1 old-law/script proof; non-finite held controls; finite clamp/threshold and override precedence; public spawn negative admission; public facade invalid-load/migration; and exact lifecycle pre-restart/cleanup vectors. Finite examples passed: validated-midi 32 stdout lines, hash `fda7773bb6b5c2f4c8cf6c25847999209ba225942aabdca503c71442763ebc1e`; 2,000-sample Turing MIDI 15 CSV lines, hash `a92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe`; LFO 10,000 samples 78 lines, hash `0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`. Actual no-output-flags `rack-live` opened no endpoint, performed set/Scope/play/watch/save/pause/unwatch/unload/load/Scope/play/fresh replay/pause/quit, and reports fresh sample zero, 399 signal records, 3 generated MIDI events, `sent=0`; stdout20 lines/hash `69d4ff7a2ea04eb45692fef74abce1a7186cf8f21c2a571f27e104666864292c`, stderr76 lines/hash `38540ae2656d413afdc92fd4b609281fb5305c1b7e1213556ab2ccdca281a60a`.

Fresh ARM64 and x86_64/Rosetta `mk2-core` binaries yielded five byte-identical 64-step traces at length8 only: q0 `727d54c890afeb36e2c5470cb3423d6e9feb2a5bbedeabec1209c1426dd271b2`; q.5 `5029d0e8994c44f20f3c89681263befa2b71b9a8975087e9c8d6d31a638ef007`; q1 `7398dd40dbae91572efcc9463ff41232d8963eb4de64c991dc6a903d1e002731`; ForceOne `ed76d78bfee7e7f15f1715305f2dd5c668589349b6e24909fcd1aa379623c536`; ForceZero `ed77dc8b67a8a26fa30c840e28069279a035e51e93cbd6d0631998e08b413e9e`. This is not all lengths. Both architecture output sets, builds, and other receipts remain in `/tmp/arc14-slice02-correction02/`, without durable export guarantee.

Failed/retried work is retained: earlier `--exact`/root-directory invocation selected zero tests and was corrected; rack finite baseline and invalid-NaN observation comparison assertions were repaired; facade test import/partial move was repaired; strict Clippy first found test `type_complexity`, repaired via local alias and rerun; restricted CoreMIDI test failure and identical host retry both retained. No failed attempt is silently counted green.

### Dated correction01 identity and role erratum

The immutable correction01 prompt is 237 lines, SHA-256 `4590f61387a2ab58d533bd25c182f9a73620d763b62e6cde00b4bc0d7951cc3` (64 characters). A prior final correction01 receipt/closeout accidentally omitted one `c` after `533bd`, transcribing 63 characters; the issued prompt and pre-edit intake had the correct identity. This correction preserves that historical transcription and does not rewrite the issued prompt. Earlier closeout wording that suggested an active CRC role or future “correction03/04” is withdrawn as unauthorized. The existing Arc14 plan names future **delivery slices03/04**; there is no active CRC role. Fresh independent composition remains CDC's responsibility under the approved model, and Duncan's musical witness remains pending. No witness or acceptance is claimed. Existing dated endpoint withdrawal remains in force; correction02 also had no endpoint action.

**Bubble-up to Arc14 — scope as delivered.** Correction02 makes the identified evidence/docs gaps durable for C-02/C-03/C-04/C-06/C-08/C-09/C-10 without changing architecture or expanding scope. C-01/C-05/C-07 stay attributed only to their cited accepted revisions. CDC review and composition across all six Arc14 criteria and all 18 project IDs remain required; no Arc14 criterion closes by this CC proposal. Actual expander support remains later delivery scope; future delivery slices03/04 and fresh independent composition stay within the current Arc14 plan, with Duncan's musical witness pending. Supporting artifact inventory is exact in the closing report and appended artifact. No endpoint connection, notification, push, PR, merge, deployment, main edit, successor work or protected-audit mutation occurred.

## CDC independent review03 / correction03 issuance —2026-10-30

Source04995bf/planning13505ae explicitly returned before stable review. Eight rows
nowdone: C01at47b, C05/C07at1f5, C02/C03/C06/C08/C09at04995bf, originaldates retained.
C04/C10 remainopen for nonzero simultaneous held3CV invalids and computed SHA/summary
receipts; see sole current CDC review03 and immutable cc-prompt-iteration03.md.
Fresh fullnative1104/0/3host after restrictedRT146/4/3, actual6casearchitecture/1536row
primaryoracle, finite15/78 and readiness-synchronized offline live/fresh passed.
Raced firstlive sample0/emptyMIDI assertion failure retained, not countedgreen.
Correction02 executed2/5; next3/5. No runtime/newscope/Operator blocker. Parentreadonly.
No childclosure/03delivery or arc finding/composition acceptance inferred.

## CC correction03 pre-edit intake and source-cited readback — 2026-10-30

This pre-edit receipt is for the immutable correction03 packet at
`cc-prompt-iteration03.md`: 134 lines, SHA-256
`dddb49cf2fead3b2acf8a5a158fbc0480ffe0408825166fcfbf826e56010caf8` (computed
from file bytes). The same explicitly configured gpt-6-luna/high CC context
continues; actual backend identity beyond requested configuration is unknown.
Live S is `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-oxurack-module-behavior-installation`,
clean on `codex/oxurack-module-behavior-installation` at
`04995bf453bed72f66d1627502d7442824d207a9`. Live W is
`/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning`, branch `planning`, exact
HEAD `704c65d79bd0bac2a394105c00201c7d72b982f5`; tracked/index clean, with only
the authorized original audit directory untracked. Protected main remains
`cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. The received packet names prior
`13505ae` plus the committed review03/current packet; live W's exact dispatch
pin is `704c65d`, so no switch/reset is needed. Ownership is exclusively S/index
and only this D ledger's execution notes, current closeout and append-only
existing validation artifact. No source edit preceded this intake. The original
audit remains read-only, unstaged and uncommitted.

**Complete required record reads.** Read all 134 lines of correction03 at its
immutable path and verified byte SHA above. Read the complete D `slice-plan.md`
(220 lines), `ledger.md` through its correction02 ending (575 lines before this
append), `cdc-verification.md` (329 lines, current review03 plus historical
review02/review01), `closing-report.md` (48 lines), and existing
`artifacts/implementation-validation-2026-10-30.md` (77 lines). Read correction02
in full (166 lines), including its retained held-CV item2, historical evidence/
receipt item5 and final gate/return section. Review03 is the current independent
verdict: C-01 retained at `47b8f9c`, C-05/C-07 retained at `1f5aae1`; C-02/C-03/
C-06/C-08/C-09 accepted at `04995bf`; only C-04/C-10 remain open. This assignment
is execution3/5, solely the two specified repairs; no new runtime architecture,
production change, new role or acceptance reduction.

Read the active W `AGENTS.md` override and exact current project-plan sections
(authorization, current v3.58 direction/roadmap/working rules), the full directive15,
and Arc14 plan's Autonomous authorization, entry/sequencing, compatibility,
runnable-slice, verification and exit sections plus the full six-criterion/18-ID
arc ledger. Historical Three-Contributor/CRC text in older plan sections is
superseded by the current Autonomous/Two-Contributor authorization and correction03;
there is no CRC role. The arc plan keeps the endpoint at Arc14, requires future
delivery slices03/04 only after their existing conditions, independent CDC
composition, and Duncan's musical witness. Prior same-context full collaboration,
project-management, work-verification, testing, Rust, guide07 and template reads
remain available; the correction03 readiness/reload notes specifically retain
complete guide07/template and verification retention. No required read was replaced
by a summary. Current W ownership transfer is serial; CDC/parent will not mutate W
or inspect mutable S until final return.

**Source extents and grounded behavior.** In `crates/oxurack-mod-turingmachine/src/rack.rs`, read the complete held-input consumer/reconciler and called path (lines 727–795): each legacy-write/change/override CurrentValue is sampled; finite inputs clamp independently to [-1,1], non-finite values reuse that channel's prior held state; all three held fields update before `reconcile_controls`; effective q is `clamp(base + change - 0.5*legacy_write,0,1)` and override thresholds choose ForceZero/ForceOne or configured mode. Read the complete `DeepObservation`, `app_with_tm`, `set_input`, `module_input`, port enumeration, and `deep_observation` helpers (1690–1920). The helper directly sets only an existing `CurrentValue`; observations expose legacy/change/override held values, effective q/mode, configured q/mode/version, register/steps, pending publication, all input values and output ports. This allows a test-only control comparison with no production hook.

Read both non-finite held-CV tests contiguously (2648–2941), the finite clamp/threshold/configured getter test and following recovery/parameter assertions (2942–3085), and the separate held-modulation/reconcile-registered-base test (3934–4005). The present negative `non_finite_change_and_override_inputs_hold_independently` starts the change channel at `0.0`; its finite `(+.5,+.5,+.75)` tuple is installed only after the invalid input has been replaced, so clearing held change to zero remains indistinguishable. The same test's override `-.75` case must remain: actual words `0xcf04 → 0x9e08` distinguish lost override. Other existing finite clamp, exact ±.5 precedence, configured getter/schema, recovery, legacy-control and non-finite tests remain untouched.

Correction03 therefore adds only one focused rack test with fresh subject/control `App::new`/CorePlugin/TuringMachineModule instances per each channel × NaN/+Inf/-Inf. Set and consume the full nonzero tuple legacy-write +.5/change +.5/override +.75 while clock-low; assert initial `0xe782`, held tuple and effective q=.5/ForceOne against configured q=.25/Normal/version `mk2-v1`. Make only the selected subject raw input invalid while control retains its finite value; clock high/update, low/update, high/update with invalid still present. The expected actual words are `0xcf05`, then `0x9e0b`; step counts are one then two. At both edges assert the exact held tuple, effective q/mode and configured q/mode/version. Observe/verify the selected invalid raw value with `is_nan`/bits for NaN, then normalize only that raw field in the test observation before comparing complete subject/control state. Do not normalize held values or effective/configured state. These direct assertions reject clearing legacy-write (q=.75), clearing change (q=0) and clearing override (Normal) even if a register bit coincides. No binding expectation changes; this closes the exact held-state matrix item left open by review03.

**Computed-receipt readback before edits.** The correction01 prompt SHA was derived from `hashlib.sha256(Path(...).read_bytes()).hexdigest()`: `4590f61387a2ab58d533bd25c182f9a73620d763b62e6cde00b4bc0d7951cc3`, length64. A programmatic scan of the actual correction02 current closeout and artifact found their quoted correction01 value has length63 and differs from the computed digest by a missing `c` after `533bd`; the ledger has both the correct older identity and malformed correction02 transcription. Correction02's erratum repeated the same missing character while claiming its correction fixed it. Preserve all prior text; correction03 will append a dated explicit repeated-erratum and dynamically insert the computed digest, then assert that the emitted current correction03 receipt value exactly equals the digest and has length64 before return.

The complete prior correction02 host-retry log `/tmp/arc14-slice02-correction02/final/make-test-host-retry.log` was reparsed using anchored `^test result:` lines with every summary, including zero-population doctest summaries. Actual result is 36 summaries, 1,104 passed, 0 failed, 3 ignored—not 612 summaries. Its restricted companion has 26 summary lines and RT 146/4/3; the identical authorized host retry's RT population is 150/0/3. These calculations came from the complete retained log, not the copied closeout prose. For correction03, derive and assert the new current final host counts from its own complete retained log after all source changes; do not assume the previous totals. Both old failure and retry remain historical evidence.

Source mutation is limited to tests/helpers in `rack.rs`. Preserve the useful cf04/9e08 negative test and every prior finite/recovery/getter/precedence witness. The final native matrix and all assigned finite example, readiness-synchronized no-endpoint live/save/fresh, and mixed-length six-case architecture runs must be fresh after the last rack.rs edit. Preserve any raced zero-sample live attempt as failure; never count it green. All closeout amendments precede final named-path S and W commits/ownership return.


## CC correction03 execution and computed-receipt errata — 2026-10-30

Correction03 used the existing requested CC configuration gpt-6-luna/high; actual backend identity beyond tool configuration is unknown. No model substitution occurred. Immutable assignment: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning/project01-mvp/arc14-turing-machine-alignment/slice02-faithful-core-readout/cc-prompt-iteration03.md`; 134 lines, SHA-256 `dddb49cf2fead3b2acf8a5a158fbc0480ffe0408825166fcfbf826e56010caf8` (computed from bytes). Source candidate is `0d5259e3e511bbeb6487044c373cd70e2a16a60c` on `codex/oxurack-module-behavior-installation`, parent `04995bf453bed72f66d1627502d7442824d207a9`; only `crates/oxurack-mod-turingmachine/src/rack.rs` changed, with one permanent test/helper addition. This is execution3/5. Current review03 retains accepted C-01 at `47b8f9c087d9d632a29886f7d589a90c0b06a733`, C-05/C-07 at `1f5aae103bf20b60556790edc6b31e1403cb9320`, and C-02/C-03/C-06/C-08/C-09 at `04995bf453bed72f66d1627502d7442824d207a9`. Only C-04 and C-10 are newly proposed complete; CDC review remains pending. No self-acceptance.

**C-04 permanent regression.** Added `non_finite_simultaneous_nonzero_cv_tuple_holds_each_channel` to `rack.rs`. For each of legacy-write, change and override, the test holds the actual simultaneous nonzero tuple `+.5/+.5/+.75` while independently substituting NaN, +infinity and -infinity into only the selected channel. It compares each subject with a finite-control App, checks the invalid raw input (including NaN bits), exact initial `0xe782`, both high-edge words `0xcf05` and `0x9e0b`, step counts, the complete held tuple, effective q=.5/ForceOne, configured q=.25/Normal and engine version. Only the selected raw invalid observation is normalized before full subject/control observation equality. Thus clearing legacy-write would expose q=.75, clearing change q=0, and clearing override Normal; all three regressions are discriminating. The existing ForceZero `0xcf04 → 0x9e08` negative and prior tests remain unchanged. No binding observable expectation changed.

Focused command `cargo test --locked -p oxurack-mod-turingmachine --features rack non_finite_simultaneous_nonzero_cv_tuple_holds_each_channel -- --nocapture` passed 1 test (154 filtered). The complete post-final-source matrix was rerun after the source edit; every recorded status was exit0: `cargo fmt --all -- --check`; TM default 130, rack 155, midi-io 139, serde 130, all-features/all-targets 164; core all-features 468 total across four summaries; graph all-features 69 across three summaries; facade default 243 and no-default 241 across 21 summaries each; both facade example builds; `make lint`; strict four-package all-feature/all-target Clippy (`cargo clippy --locked --all-features --all-targets -p oxurack-core -p oxurack-graph -p oxurack -p oxurack-mod-turingmachine -- -D warnings`); warning-denying workspace docs (`env RUSTDOCFLAGS=-D warnings cargo doc --locked --all-features --no-deps --workspace`); tree status and `git diff --check`. Logs and exact argv/status are in `/tmp/arc14-slice02-correction03/final/`. The no-default `unused_mut` and upstream `block 0.1.6` future-incompatibility notices remain unsuppressed.

The restricted `make test` run failed only the four RT native CoreMIDI initialization tests (`test_list_input_ports`, `test_list_output_ports`, `test_open_input_nonexistent_returns_error`, `test_open_nonexistent_port_returns_error`): whole-workspace 26 anchored summaries totaled 1,092 passed/4 failed/3 ignored; RT was 146/4/3. The identical authorized host retry passed: 36 anchored `^test result:` summaries, including zero-population doctest lines, totaled 1,105 passed/0 failed/3 ignored; RT was 150/0/3 and the log ended “All tests passed.” Both complete logs and argv remain at `/tmp/arc14-slice02-correction03/final/make-test-{restricted,host-retry}.log`; neither source nor arguments were changed to accommodate the host run.

Fresh finite examples all exited0: `cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi` emitted 32 stdout lines, SHA-256 `fda7773bb6b5c2f4c8cf6c25847999209ba225942aabdca503c71442763ebc1e`; `./target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-midi.ron --samples 2000` emitted 15 CSV lines, SHA-256 `a92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe`; the same executable with `turing-machine-lfo.ron --samples 10000` emitted 78 lines, SHA-256 `0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`. Captured argv, output, stderr and status are under `/tmp/arc14-slice02-correction03/examples/`.

Both production `mk2-core` target builds passed for `aarch64-apple-darwin` and `x86_64-apple-darwin`. Six fresh 64-step cases (`q0/L2`, `q0/L16`, `q.5/L8`, `q1/L12`, `ForceZero/L8`, `ForceOne/L16`) each emitted 129 CSV lines and matched byte-for-byte under native ARM64 and `arch -x86_64`. Pair SHA-256: q0/L2 `e7ad92d48453e4fed29e46a837d2c661d703f9aca47a7060c4c2318776fd2443`, q0/L16 `7b5b70966d1eede37d87542718f54c6d96e030fd3ea1d6ca50ec8a1001951cb8`, q.5/L8 `5029d0e8994c44f20f3c89681263befa2b71b9a8975087e9c8d6d31a638ef007`, q1/L12 `fa041b485ef60432ac782df4d27da18b4f2bff3926a036cd063a5b6a258f520e`, ForceZero/L8 `ed77dc8b67a8a26fa30c840e28069279a035e51e93cbd6d0631998e08b413e9e`, ForceOne/L16 `ed76d78bfee7e7f15f1715305f2dd5c668589349b6e24909fcd1aa379623c536`. Per-target commands, CSVs, stderr, build logs and comparisons are in `/tmp/arc14-slice02-correction03/architecture/`. This is six mixed-length pairs on one physical host using two instruction architectures, not a broader hardware matrix.

The fresh no-output-flags, no-endpoint `rack-live` capture used `turing-machine-lfo.ron`, six explicit Scope selectors and capacity 20,000. The driver waited for the initial paused banner, completed configuration/readback, then a full `status` response as the owner-readiness barrier before each `play`; first/fresh windows were 1.0/0.8 seconds. It saved, unloaded, reloaded and verified sample-zero state with q=1/ForceOne/mk2-v1 before fresh replay. First run observed 525 samples, 3,150 signal records, 12 generated MIDI events and `sent=0`; fresh replay observed 419 samples, 2,514 signal records, 10 generated events and `sent=0`. Both had nonempty raw Scope. Captures: `/tmp/arc14-slice02-correction03/live/live.argv`, `live.stdin.json`, `live.stdout` (22 lines, 282 bytes, SHA-256 `29b99420b0369faf36fc4377cc8a46fabdf85fcf5b128274e9c7a5014fdb1d54`), `live.stderr` (191 lines, 15,843 bytes, SHA-256 `ec47da3e784b069903c072b3503dd74972bee41671e312343585548eaccdfcf8`), and `live-saved.ron`. These are temporary receipts with no durable export guarantee; no endpoint flag or action occurred.

**Retained failed attempts and execution friction.** The first correction03 no-endpoint capture waited 20 seconds for `Scope workbench` on stdout, while rack-live writes that report to stderr; it timed out after 489 samples and was not credited. The tool transcript retained the captured tails; `/tmp/arc14-slice02-correction03/live/attempt01-driver-failure.md` records the limitation, and the complete stream capture was unavailable because this driver version did not checkpoint on exception. A narrowly scoped `pgrep` and default `ps` process check were denied; an authorized read-only `ps` check for this exact rack-live executable returned no matching process before retry. The corrected driver captures both streams and gates on the actual completed status response; its run passed. A subsequent temporary script-generation attempt failed with `ValueError: substring not found` before launching a process and was replaced with a fresh failure-safe driver. Initial non-escalated exact-path source commit was denied creating the shared-worktree index lock; the explicitly authorized `git commit --only crates/oxurack-mod-turingmachine/src/rack.rs ...` retry succeeded as `0d5259e3e511bbeb6487044c373cd70e2a16a60c`. No unrelated process was modified. All failures remain separate from green receipts.

### Dated computed-receipt erratum (correction03)

The immutable correction01 prompt's byte-derived SHA-256 is `4590f61387a2ab58d533bdc25c182f9a73620d763b62e6cde00b4bc0d7951cc3` (64 characters). Correction02's erratum claimed a correction but repeated the same missing `c` after `533bd` in its current closeout and appended artifact; those earlier malformed values are retained as historical record. Correction02's host-retry log actually had 36 anchored result summaries and 1,104/0/3, not 612 summaries. This current correction03 host log was independently counted as 36 summaries and 1,105/0/3; the current source/assignment identities here are derived and checked from their bytes/commit rather than copied prose. The prior records and immutable prompt are not rewritten.

**Bubble-up to Arc14 — scope as delivered.** This narrowly closes the remaining CC proposals C-04 and C-10 for independent CDC review; it changes no engine behavior or architecture, dependencies, fixtures, CSV format, endpoints or Arc14 scope. No new runtime blocker was found. CDC still owns fresh independent review and composition across all six Arc14 criteria and all 18 project IDs. Actual expander support remains later delivery scope. The plan's future **delivery slices03/04**, fresh independent composition and Duncan's musical witness remain pending; no CRC role is active and no musical acceptance is claimed. No slice closure, Arc14 criterion closure or 03 delivery is inferred.

## CDC final independent acceptance / bubble-up —2026-10-30

Accept all10 C rows at source0d5259e3e511bbeb6487044c373cd70e2a16a60c, CC planning678bb7c32708cfe8fd79f41d5e0335a87ab49e12,
3/5corrections. Review04 records exact retained8rowpins/date/body rationale and fresh
full native/host36summaries1105/0/3 after restrictedRT146/4/3, actualsixarchitecture/
1536independentrows, finite15/78 and offline live/save/fresh proof. Historical receipt/
endpoint/capture/read-clipping limits retained, not backdated. Supporting artifact
exactly existing implementation-validation file; separateCDCretrospective complete.
Slice delivers assigned faithfulcore/main/MIDI/versioncontrols; TM01/02/03/06/07
bubbleupdone, total12findingdone/6open. All6arccomposition rows stayopen. No structural
arc amendment needed; nextonly03actualexpanders, exactcontracts beforeprompt. No
mainintegration/endpoint/Arc07/05 or musicalwitness inferred. CDC owns W/source stable.
