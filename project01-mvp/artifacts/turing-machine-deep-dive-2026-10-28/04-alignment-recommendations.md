# Bringing Oxurack into alignment with the Turing Machine

My recommendation is to correct the instrument model while preserving the useful standalone/rack separation and the adapter's proven integration properties. A larger rewrite of Oxurack is not justified. Calling the existing engine merely “inspired by” would make its description more accurate, but would leave the missing inverted-lock regime, incorrect rhythmic relationships, and misleading expander model unresolved.

This is a recommendation and implementation handoff, not a newly approved arc or an instruction to modify the running project. The existing source, historical analysis, issued prompts, and acceptance records remain unchanged. Findings are identified in [the audit](03-rust-audit.md); the [tutorial](01-understanding-the-instrument.md) defines the musical reasoning.

## The target instrument

The core should reproduce these relationships:

1. Sixteen stages always shift; a selected real hardware tap supplies feedback.
2. Normal input is feedback kept or inverted, with both deterministic endpoints available.
3. Force-zero and force-one override normal input as bits enter on clocks.
4. The main digital readout always uses the same first eight stages.
5. Raw gates expose those stages; pulses mask them with clock and provide the actual specified conjunctions.
6. The main pulse follows the newest stage, independent of the pitch DAC's high-bit threshold.
7. Volts supplies a distinct five-weight readout of the same state.
8. Range mapping, musical quantization, velocity, MIDI duration, repeatable seeds, reset, and extra utilities are explicit software policies around that core.

Hardware fidelity here means a Boolean/control-behaviour model, not electrical simulation. MIDI-only Oxurack does not need audio-rate noise, op-amp saturation, transistor modelling, or analogue glitch emulation to meet this target.

## Retain the engineering that is already doing useful work

Keep the pure standalone crate and optional rack dependencies. Keep validated adapter configuration, rejected-update atomicity, instance seeding, the five-phase integration, and the delayed step-publication convention unless a specific replacement is approved. Preserve the current integration tests as checks of those properties.

Within the same crate, separate the register/mutation/readout work from MIDI interpretation. A small internal core is sufficient; there is no need for a new workspace crate or a generalized hardware-emulation framework. Suggested conceptual boundaries are:

| Boundary | Responsibility | Relevant findings |
| --- | --- | --- |
| Register state | Sixteen-bit storage, shift, validated feedback tap | TM-02, TM-06, TM-14 |
| Incoming-bit policy | Keep/invert decision or explicit force-bit override | TM-01, TM-07, TM-13 |
| Raw readout | Fixed DAC byte, eight gates, five-weight sum | TM-02, TM-05 |
| Pulse rendering | Clock masking, seven panel pulses and four intersections | TM-03, TM-04 |
| MIDI rendering | Range, scale, root, velocity and duration policies | TM-08–TM-10 |
| Device wrapper | Note/channel lifetime and fallible cleanup | TM-11, TM-12 |
| Reproducibility | Defined RNG/sampling/algorithm version, saved configuration | TM-15, TM-16 |

Do not make the pure core depend on Bevy or device connections. Conversely, do not burden the entire rack with a new signal ontology solely to fix a bitmask or probability law.

## Define the control mathematically before naming it

Expose an unambiguous inversion probability `q` in the engine. A user-facing normalized main-knob position `u` may map to it through a documented software curve. For a simple linear first version, choose `q = 1 - u`: counterclockwise `u=0` is inverted locking, centre is fair inversion, clockwise `u=1` preserves feedback. This is an explicit software idealisation; a measured physical response curve could replace it only with evidence and versioning.

Use a named write override with normal, force-zero, and force-one states. Reserve “WRITE” for this intervention when explaining the original panel. A direct `set_flip_probability()` is clearer for programming than overloading “write probability” with several different meanings.

The old setting `p` can be mapped to `q = (1 - p)/2`, preserving its **one-step transition probabilities**. Under the linear knob convention, that corresponds to `u = (1 + p)/2`: the entire old range occupies only the centre-to-clockwise half of the faithful control. This conversion does not reproduce the old seeded performance exactly, because the old algorithm consumes random draws differently, and the DAC/pulse corrections also change rendering.

An old `set_write(p)` alias could retain its clearly documented legacy probability meaning temporarily while new code uses the explicit control. Whether to retain that alias is a compatibility decision; silently changing its meaning is not acceptable.

## Treat pulse timing as an observable contract

Fixing the bit index alone is insufficient. The adapter must also specify how outputs become low. The current rack publishes step snapshots and holds all fields except `step`; this is a coherent existing contract, but it cannot reproduce clock-width pulses.

A faithful sampled policy can retain one-sample latency: sample the clock and update state during Consume, then publish the resulting bit readout and the sampled clock mask during the following Produce. On a later falling clock level, publish the low pulse level even though no new register step occurs. Unmasked gates remain high if their stored bits remain one.

The expected observable pattern for consecutive one bits is:

```text
clock:       high low high low
stored bit:   1    1    1    1
gate:        high high high high
pulse:       high low high low
step event:   1    0    1    0   (at the specified publication delay)
```

Keep MIDI note duration separate. The present MIDI sink releases the previous note at the next authorized step; its behaviour does not automatically become a physical pulse-width envelope just because the scalar pulse is fixed. Decide whether to keep that step-length duration, follow falling gates, or expose duration explicitly. This choice should not be hidden inside a conformance fix.

Also decide reset publication deliberately. Current reset clears internal memory but leaves published state intact until a later step. A faithful raw readout might instead reflect cleared memory on the next publication sample. That would be an intentional change to a tested contract, not an accidental side effect.

## Repair sequence and validation

### First, fix independently established API bugs

Address TM-08–TM-14 in bounded changes. Validate note ranges and note values, support note number zero correctly, quantize within the valid range, reject non-finite probabilities, bound public feedback taps, track active MIDI channel with note, and preserve cleanup state after failure.

These repairs do not require choosing a VCV interpretation or a new main-knob curve. They do require attention to existing standalone API guarantees. Introduce checked APIs or explicitly approve signature changes; the audit does not waive the project's requirement to preserve existing public interfaces.

Required evidence includes out-of-scale range endpoints with a valid alternative, ranges with no scale member, reversed/out-of-MIDI bounds, zero-only range, NaN through every entry point, oversized taps, old-channel cleanup, and failed-send retry. The MIDI wrapper should accept a testable sender boundary or otherwise expose its message-generation logic so the production path remains testable without opening a device.

### Next, establish an independent behavioural reference

Before changing the hardware model, create a compact reference using register arithmetic and explicit flip decisions. Its expected values must come from the pinned schematic connections and mathematical recurrence, not calls back into the production engine. Store the bit-order convention beside its vectors.

Required checks:

- All 65,536 words against all eight selected feedback taps; shift both incoming bit values.
- A fixed `0xABCD` DAC value of `0xCD` at every real length, plus exhaustive comparison.
- Preserve feedback and always-invert endpoints for every legal length. Test return after `L` or `2L` while accounting for shorter fundamental periods and startup tails.
- A scripted sequence of inversion decisions with exact state and DAC outputs. This avoids making a statistical test the only correctness oracle.
- All 256 first-byte states under clock high and low for the panel pulse inventory, including the four-way conjunction.
- One-bit/one-weight Volts vectors and multiple active-weight sums, with exact normalization documented.
- Sequential zero/one overrides and their interaction with probability, rather than treating override as an instantaneous clear.
- Explicit negative controls implementing the old moving DAC, the old high-bit pulse, and keep-or-resample probability. The new checks must reject them.

The current audit's exhaustive probes already supply useful regression examples and clean controls, but do not replace the eventual maintained conformance suite.

### Then, implement the corrected musical core and readouts

Address TM-01–TM-07 under the chosen compatibility contract. Keep the verified shift operation and feedback selection; replace the incorrect mutation/readout logic. Add actual pulse combinations and Volts weights. Do not retain the label “hardware equivalent” for a secondary quantizer or ordinary clock dividers.

Expose raw source values as well as optional rendered notes so users can patch their own musical transformations. A normalized main readout or DAC byte and a separately normalized Volts sum would make the architecture honest and useful. Normalization for five weights must be fixed explicitly—for example, a fixed full-scale normalization rather than dividing by the currently active weight sum, which would change the musical effect of turning a knob.

Quantization and velocity may remain convenient façade features. A user's scale/key choice should not alter the underlying register or raw readouts. A constant velocity option is useful because deriving velocity from DAC low bits is a compositional choice, not part of the original circuit.

### Finally, update integration, documentation, and reproducibility claims

Preserve adapter state validation and lifecycle guarantees while extending its port/parameter inventory deliberately. Test through real core propagation, the public facade, saved configuration, fresh processes, and the actual MIDI sink. Update oracles whose expected rendering intentionally changes; keep separate records for prior seeded traces.

Resolve `serde` honestly (TM-15): either implement a defined configuration/readout surface, or remove the advertised capability. Exact mid-performance checkpointing remains a separate decision.

For TM-16, my recommendation is a named portable PRNG and an explicit algorithm version for musical replay, including the mapping from random integers to decisions. A lockfile alone cannot establish cross-architecture equality for SmallRng. If that work is deferred, narrow replay claims to the tested implementation/dependency/architecture boundary and keep it visible in the saved-patch compatibility contract.

Fix the current README and runnable examples (TM-18), linking to the preserved old analysis as historical provenance rather than silently editing it into a more accurate past. Add circuit-derived tests to the meaningful test gates (TM-17), not merely another reported coverage percentage.

## Compatibility recommendation

Because Oxurack is unreleased, prefer one clearly versioned correction to the canonical instrument rather than maintaining several permanent engines with slightly different alleged Mk2 meanings. Record old performances as traces plus their source revision and lockfile. Add an explicit migration/rejection path for old patch representations; do not let the same unversioned patch quietly acquire new sound.

Specific migration cases include:

- Old `write_probability` values versus new main-knob or inversion-probability values.
- Old length positions 7/8 selecting 12/16, versus physical positions 6/7; old position 6 selecting the non-hardware length 10.
- Existing pulse names whose meaning changes, and newly exposed conjunctions.
- Replacement or renaming of the alleged Volts/scale output.
- New RNG/version policy and changed random draw counts.
- Any deliberate new pulse-low or reset-publication behaviour.

This recommendation requires revisiting the binding promise to preserve standalone interfaces and any patch-format guarantees. If exact old playback or source compatibility is required, a temporary explicitly legacy module kind or adapter is a reasonable bridge. That is a concrete alternative to assess before implementation; it is not permission to silently break existing contracts.

## What can wait

Defer transistor-level simulation, an exact analogue knob curve without measurements, audio-rate noise, broader GUI work, reverse engineering Stellare, extra exotic lengths, shared scale-type consolidation, unrelated RT rewrites, and generalized plugin infrastructure. None is necessary to correct the established defects.

A later hardware or Stellare comparison should use fixed clock patterns, explicit control settings, and recorded raw outputs. It could settle exact clock/pulse timing and software MOVE/RESET behaviour. Until then, keep those distinctions visible rather than inventing details.

Completion should mean that the corrected core agrees with independently derived vectors, the rack preserves its selected integration contract, the MIDI wrapper cleans up correctly, and the documentation accurately separates hardware behaviour from software choices. A pleasant-sounding demo and green tests against the same production engine are valuable, but do not establish those conclusions by themselves.
