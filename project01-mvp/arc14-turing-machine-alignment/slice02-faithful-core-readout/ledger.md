# Faithful core and main readout — acceptance ledger

Opened2026-10-30 before implementation. Current CDC review01:1done/9open;0/5 corrections executed, correction01 issued next. Original all-open opening is preserved by Git history.
Candidate input1210b64 accepted01, planningc64788d. CC proposes, CDC independently
accepts; no finding/arc composition done by opening this slice. All18IDs preserved.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C-01 | Canonical16-stage recurrence and fixed low-byte DAC at every physical length | all65536words×8taps×2incoming; fixedDAC everylength; actual engine/raw path; old moving negative | correctness-grade | TM01/02/17 | done | [CDC review01](cdc-verification.md),47b8f9c/2026-10-30 | Independently built actual public register via16clocks:1048576recurrences,65536×8DAC; retain only with unchanged inputs |
| C-02 | Preserve/invert law, fair centre and clocked force-write match exact chosen controls | all8endpoint lengths/startup; scriptedq0/1, fixedrng decisions, force interactions/oldresample negative | correctness-grade | TM01/07/17 | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-03 | Eight physical lengths and explicit legacy utility/public aliases are coherent | literal physicaltable/positions, exactreject10, nearest/clamp old methods, no silentoldposition reinterpretation | correctness-grade | TM06 | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-04 | Canonical/legacy controls and held CV are finite, atomic and save configured state | q0/.5/1, nonfinite allentrypoints, legacyq>.5reject,3heldCVchannels recovery, mode/override precedence | correctness-grade | TM07; preservedTM13 | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-05 | Main pulse/clocklow/reset/move publish through existing delayed phases with deliberate MIDI duration | 256bytes×H/L; consecutiveones; noextraRNG/shiftlow; reset/move/counters/priority/pending/heldclock; actualsinkrelease | correctness-grade | TM03/07 | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-06 | First semantic change has working version rejection/canonical save and explicit migration policy | missing/unknown/type marker noorphan/active rollback; schemaqonly; consistentlength/position; old7/8/10 explicitcases | correctness-grade | TM06/16/18 | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-07 | Named portable RNG/seed/decision mapping has versioned executable goldens | 0/42/MAXliteralvectors, fixed2draw/noise/reset/reject schedule; actualarm64+x86 nonempty identicaltraces; preciseenvelope | correctness-grade | TM16 affected | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-08 | Corrected core works through real facade/graph/live edits/observation/save/continuation/fresh MIDI | actualClock/TM/MIDI/Scope, independentcircuit/raw/MIDIreference, invalidedit atomicity, savedvsoriginalPatch, freshchild/cleanup/default+no-default | correctness-grade | TM17; Arc14integration | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-09 | Current usable examples/docs teach correct core and honest software extensions | runpuremk2-core+recordingsender+finiteMIDI/LFO+rack-live scriptedq/mode/raw/save; documentedlegacyrejection/migration; nofalseexpanderclaim | polish | TM18 affected | open | — | Current binding recipe cc-prompt.md; no prefilled result |
| C-10 | All assigned native gates, source boundaries, history and explicit closeout are complete | fullfeature/core/graph/facade/example/lint/strictdocs/workspace/host/tree/diff; preservedfailures; artifactinventory/bubbleup | serious | framework/arcquality | open | — | Current binding recipe cc-prompt.md; no prefilled result |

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
