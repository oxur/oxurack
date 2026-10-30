# Faithful core and main readout — acceptance ledger

Opened2026-10-30 before implementation. All10 C rows open,0/5 corrections.
Candidate input1210b64 accepted01, planningc64788d. CC proposes, CDC independently
accepts; no finding/arc composition done by opening this slice. All18IDs preserved.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C-01 | Canonical16-stage recurrence and fixed low-byte DAC at every physical length | all65536words×8taps×2incoming; fixedDAC everylength; actual engine/raw path; old moving negative | correctness-grade | TM01/02/17 | open | — | Current binding recipe cc-prompt.md; no prefilled result |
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
