# Oxurack Turing Machine Rust audit

The current implementation is a usable, reproducible shift-register MIDI instrument, but it is not a faithful behavioural implementation of the Music Thing Modular Turing Machine Mk2. Its dominant defects originate in an inaccurate hardware model and were preserved by later adapter work and tests. The rack adapter has substantial, useful validation and lifecycle coverage; that evidence remains valid for its implemented contract. This review also found independent quantizer and standalone MIDI lifecycle bugs. Current architecture context was available; no missing-architecture finding is needed.

**Baseline:** source `cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`, planning baseline `6f6af1f` before these new artifacts, reviewed 2026-10-28. A comparison with the active `codex/oxurack-module-behavior-installation` branch showed no differences in the Turing Machine crate or `crates/oxurack/tests/turing_machine.rs`. Findings below therefore apply to those files on both inspected branches. The audit does not accept, reject, or rewrite prior project ledger rows.

**Disposition:** 18 findings: **8 High, 9 Medium, 1 Low, 0 Blocker**. High findings affect realistic musical behaviour, valid configuration, or note cleanup. No memory-unsafety or security blocker was established. Severity describes the consequence, while each finding separately states whether the issue is hardware conformance, an existing API bug, an omitted capability, or an unsupported claim.

## Audit map and boundaries

All eleven Rust source files in `crates/oxurack-mod-turingmachine/src/` were read, including their inline tests: `clock.rs`, `engine.rs`, `error.rs`, `length.rs`, `lib.rs`, `midi_io.rs`, `outputs.rs`, `quantizer.rs`, `rack.rs`, `shift_register.rs`, and `write_knob.rs`. The crate manifest and README, complete 641-line rack integration test, its fixture, the original design document, and current root README were inspected. These source/test files total 6,400 lines at the baseline.

Integration boundary inspection covered core seed derivation and sample scheduling, the production MIDI-out sink's consumption path, the Turing MIDI example's oracle, and representative patch wiring. It did not constitute a full audit of the unrelated RT, graph, Scope, live CLI, or MIDI-out crates. The independent VCV C++ implementation is comparison evidence in [the source review](02-sources-and-software-comparison.md), not an audited first-party language surface.

The Turing crate's default build contains the pure engine. `rack` adds core/Bevy integration; `midi-io` adds the older direct `midir` wrapper. `serde` is advertised separately. Tests reside mainly beside implementation; umbrella integration tests exercise the public rack. Generated `target/`, dependencies, temporary external checkouts, and unrelated worktrees are excluded from first-party audit scope.

Scale coverage:

- **Function/expression:** feedback arithmetic, mutation probability, bit readout, quantization bounds, fallible sends, and input validation.
- **File/module:** every Turing module and inline test set.
- **Logical unit:** register → mutation → readout → MIDI mapping, plus adapter publication and input handling.
- **Crate/target:** exports, feature boundaries, standalone versus rack API differences, and optional I/O.
- **Executable:** example oracle and patch/MIDI boundary inspection; no live endpoint or complete CLI audit.
- **Whole Turing subsystem:** hardware claims, public behaviour, original design, implementation, and test-oracle agreement.
- **Workspace integration:** seed derivation, five-phase schedule, typed ports, saved configuration, and MIDI sink consumption. Other workspace subsystems remain outside this audit.

The findings use the Rust anti-pattern guidance, especially validated invariants, recoverable errors, deliberate resource ownership, and behaviour-focused testing. This is a complete file review of the named subsystem and a deep behavioural audit, not a claim to have audited every Rust style chapter or every workspace crate.

## Hardware conformance findings

### TM-01 — High — The probability control cannot express inverted locking

**Location:** `crates/oxurack-mod-turingmachine/src/write_knob.rs:38`; `src/engine.rs:125`. **Scale:** logical unit. **Kind:** conformance defect.

The implementation keeps feedback with probability `p`, otherwise draws a fair replacement bit. Its actual inversion probability is `(1 - p) / 2`. It can cover only zero through one-half; the original control covers keep through always-invert, with randomness between them. At `p = 0.5`, only a quarter of bits change on average, so even the centre's behaviour is wrong relative to the physical control.

The retained 100,000-decision probe changed 50,123 bits at zero, 24,794 at one-half, and zero at one. These observations match the derived probabilities; they are not hardware calibration measurements.

**Fix:** represent the normal decision as feedback XOR a Bernoulli inversion decision. Expose the control's orientation and software probability curve explicitly, with exact endpoint tests for both feedback values. Treat a change to `set_write()` semantics as a behaviour change requiring a patch/API migration decision, rather than silently assigning a different meaning to existing values.

### TM-02 — High — DAC readout moves with loop length

**Location:** `src/shift_register.rs:61`; `src/engine.rs:244`. **Scale:** logical unit. **Kind:** conformance defect.

The DAC uses `bits >> length.saturating_sub(8)`. The schematic fixes the DAC to the first eight stages; length changes only feedback. For register `0xABCD`, hardware-derived readout is `0xCD` at every length, while the current code returns `0xBC` at 12 and `0xAB` at 16.

An exhaustive check of all 65,536 states found **65,280 mismatches at length 12** and **65,280 at length 16**. Lengths at or below eight pass this readout comparison. In a settled, fully locked loop, the wrong tap can amount to a phase shift of the same cyclic contour. It is not necessarily a wholly different set of pitches. During mutation, length changes, and relationships with other bit outputs, that phase displacement is materially wrong.

**Fix:** make the raw eight-bit readout independent of length. Keep the correct selected feedback tap and full sixteen-stage shift. Preserve legacy rendering only through an explicit compatibility policy if required.

### TM-03 — High — Main pulse selects the wrong bit and has no clock-low phase

**Location:** `src/shift_register.rs:68`; `src/engine.rs:269`; `src/rack.rs:604`. **Scale:** logical unit and rack boundary. **Kind:** conformance defect.

The engine derives `gate` from the most significant bit of the selected DAC byte. The hardware's main pulse is the **newest stage AND clock-high**. Exhaustively, the chosen bit disagrees with the hardware bit in 32,768 of 65,536 states at each of the eight real lengths. The seed-42 probe's first locked step has register `0x9A9E`: current gate true, newest bit false.

This also creates a systematic pitch/rhythm bias: with ordinary monotone DAC-to-note mapping, the current gate permits only the upper half of the DAC range to sound. The physical pulse follows the DAC's least-significant stage, which does not impose that upper-half restriction.

The step-only engine does not model falling clock edges, and the rack holds the published gate between steps. A step authorization flag can be a legitimate MIDI-domain policy, but it cannot also be described as an exact hardware pulse waveform.

**Fix:** derive step eligibility from the newest bit. Specify separately whether rack outputs are clock-width pulses, fixed-duration triggers, or held gate states, and implement the corresponding low transition. Test consecutive ones and wide clocks so retriggering is explicit.

### TM-04 — High — The Pulses expander model is a different circuit

**Location:** `src/engine.rs:255`; `src/outputs.rs:22`; `src/rack.rs:37`; crate `README.md:295`. **Scale:** logical unit and public port inventory. **Kind:** conformance defect.

Six adjacent-bit conjunctions are implemented as the alleged expander. The main backpack actually makes eight single-bit clock-masked pulses; the Pulses panel exposes seven of them and four conjunctions: 1&2, 2&4, 4&7, and 1&2&4&7. Current `pulse_1`, for example, means bit zero AND bit one, while physical pulse 1 is the first single stage masked by clock.

`div2` and `div4` are valid software divider utilities, but the source review found no corresponding sockets on the inspected Stellare panel. They do not replace the missing 2&4, 4&7, or four-way rhythm outputs.

**Fix:** publish the actual named single stages and specified conjunctions with an explicit pulse timing policy. Rename or separately retain adjacent-bit pairs and regular dividers as extensions. Test truth tables for all 256 eight-bit states under both clock levels, including all-zero/all-one states and short-loop correlations.

### TM-05 — Medium — A second scale quantizer does not implement Volts

**Location:** `src/engine.rs:270`; `src/engine.rs:34`; crate `README.md:294`. **Scale:** logical unit. **Kind:** missing modeled capability and incorrect attribution.

Both note outputs read the same DAC byte through different musical quantizers. Volts instead weights five individual gate stages and sums them. Those operations can produce fundamentally different contours, even before any pitch quantization. The software's secondary quantizer is useful, but the hardware equivalence asserted for it is false. The hardware SCALE knob is an attenuator, not a scale-note output.

**Fix:** retain secondary quantization under an honest software name if desired; model Volts as five controllable weights over the actual stages, followed by an explicitly chosen MIDI conversion. Preserve a raw numeric readout so quantization remains separable from the source process. Implementing Volts is feature work; changing its advertised equivalence is a documentation correction.

### TM-06 — Medium — Length inventory and positions do not match the Mk2

**Location:** `src/length.rs:13`; `src/rack.rs:22`; `src/rack.rs:968`. **Scale:** module and persistence boundary. **Kind:** conformance defect or unlabelled extension.

The code uses nine lengths, adding 10 between 8 and 12. The real switch connections provide eight values: 2, 3, 4, 5, 6, 8, 12, 16. Consequently, positions for 12 and 16 are displaced, and code/documentation inaccurately identify nine physical selections.

**Fix:** use the physical table in a faithful mode. Preserve length 10 only as an explicitly named software extension if wanted. Define how saved `length_position` values migrate, particularly because both `length` and `length_position` are serialized and the latter currently wins when both are present.

### TM-07 — Medium — CHANGE, forced WRITE, and reset are conflated

**Location:** `src/write_knob.rs:3`; `src/engine.rs:107`; crate `README.md:292`. **Scale:** public API. **Kind:** incorrect attribution and missing control.

The large probability control is described as WRITE, but the physical WRITE control is a separate zero/one override. No force-zero/force-one input mode exists. Conversely, `reset()` clears the whole register and is attributed to a hardware reset jack absent from the Mk2 schematic; its reset pins are tied to ground.

**Fix:** distinguish probability/change, clocked force-bit overrides, and software clear/reset. Add overrides before claiming control completeness. Preserve `move_step()` as a documented software operation unless actual Stellare behaviour is independently established; do not infer that one forward probabilistic step reproduces its bidirectional MOVE controls.

## Existing API and lifecycle bugs

### TM-08 — High — Range clamping reintroduces pitches outside the selected scale

**Location:** `src/quantizer.rs:264`. **Scale:** function and all engine note outputs. **Kind:** reproducible API bug.

The code quantizes first, then clamps to the configured range. If the nearest scale tone lies outside the range, clamping can produce a boundary note that is not in the scale. C major with range 61–64 and DAC zero returns 61, although valid in-range D at 62 exists. This is reachable through accepted rack parameters as well as standalone APIs.

**Fix:** choose the nearest pitch from the intersection of the MIDI range, configured note range, and selected pitch classes. Define and validate the no-candidate case. Add tests at out-of-scale lower and upper bounds; the existing C-to-C range tests mask this defect.

### TM-09 — High — Standalone note configuration can panic or produce invalid MIDI data

**Location:** `src/quantizer.rs:226`; `src/quantizer.rs:255`; `src/quantizer.rs:67`. **Scale:** public API and direct MIDI boundary. **Kind:** reproducible API bug.

`set_range()` accepts reversed and out-of-MIDI-range `u8` bounds. A reversed 72–60 range panics in `clamp()`. A 200–255 range returns note 200 because the later range clamp undoes the earlier MIDI clamp. Separately, public `Scale::quantize(255, 0)` with chromatic scale returns 255 despite promising a MIDI-range result. The direct MIDI wrapper can therefore receive a note value whose high bit is set. Rack parameter decoding prevents the reversed and >127 ranges, so that protection must not be falsely attributed to the standalone library.

**Fix:** validate ranges at their public boundary and share that validation with the adapter. Use a bounded note representation or explicit checked conversions. Validate or normalize the public raw-note input as a documented policy; do not rely on `u8` to mean seven-bit MIDI data. Preserve rejected-update atomicity.

### TM-10 — Medium — Excluding MIDI note zero violates accepted range contracts

**Location:** `src/quantizer.rs:267`; `src/rack.rs:1021`; original design document lines 718–719. **Scale:** API and rack configuration. **Kind:** policy defect inherited from the design.

The final `.max(1)` treats note number zero as if it were note-off. MIDI note number zero is valid; note number and velocity are separate fields. A legal range 0–0 is accepted by the adapter but the engine produces 1, outside that range. Clamping a scale's zero result to one can also produce an out-of-scale pitch.

**Fix:** allow note zero while requiring nonzero Note On velocity. If a product policy intentionally excludes zero, reject incompatible ranges explicitly and describe the restriction accurately. The recommended policy is to support the full MIDI note-number range.

### TM-11 — High — Changing the standalone MIDI channel can strand a note

**Location:** `src/midi_io.rs:136`; `src/midi_io.rs:88`. **Scale:** wrapper lifecycle. **Kind:** reproduced runtime bug.

The wrapper tracks only the last note number. `set_channel()` changes the channel used for its eventual Note Off. A note started on channel zero is then released on channel one, leaving the original note sounding.

A recording sender compiled against the unchanged production wrapper observed `[0x90, 65, 26]` followed by `[0x81, 65, 0]`. This is exact production control-flow reproduction with a test sender, not an actual MIDI-device test.

**Fix:** retain the original channel with every active note, or perform a fallible old-channel release before changing channel. Test channel changes followed by tick, explicit cleanup, and send failure. This finding concerns `MidiTuringMachine`, not a demonstrated defect in the separate rack MIDI sink.

### TM-12 — High — Failed standalone cleanup destroys retry state

**Location:** `src/midi_io.rs:129`. **Scale:** wrapper lifecycle. **Kind:** reproduced runtime bug.

`all_notes_off()` takes the active note out of state before attempting the fallible send. On failure, a retry has no note to release. The production-source harness started a note, injected one cleanup failure, restored the sender, and retried: its message record still contained only the initial Note On.

**Fix:** clear tracking only after successful Note Off, keeping both channel and note. Expose any terminal cleanup policy explicitly. Test failure followed by retry through the same path. Avoid a broad rewrite of the rack sink on the strength of this direct-wrapper defect alone.

### TM-13 — Medium — Standalone probability state accepts NaN

**Location:** `src/write_knob.rs:19`; `src/write_knob.rs:25`; `src/write_knob.rs:31`. **Scale:** public API. **Kind:** reproduced invariant violation.

Floating-point `clamp()` does not replace a NaN receiver with a finite number. `set_write(NaN)` leaves NaN state and emits it in `StepOutputs`. The resolver's comparison is then false rather than representing a defined probability. The adapter rejects NaN parameter values, but standalone APIs remain exposed.

**Fix:** make the finite-value policy explicit at construction, setting, and modulation. Prefer rejection with unchanged previous state, or document a deliberate finite fallback. Test every public path, including NaN offsets and non-finite values, without assuming rack validation covers the engine.

### TM-14 — Medium — NonZero length does not enforce the register's upper bound

**Location:** `src/shift_register.rs:44`; `src/shift_register.rs:61`. **Scale:** public helper API. **Kind:** reproduced bounds defect.

`NonZeroUsize` excludes zero but admits 17 and arbitrarily larger values. The debug probes panic for feedback length 17 and DAC length 24 because the resulting shifts exceed the word width. Normal engine lengths are bounded, so this is a standalone helper issue, not a demonstrated failure of ordinary engine ticks.

**Fix:** use a validated tap/length type bounded by the physical register size, or return a checked error. Removing length from fixed DAC readout also removes that particular invalid-shift surface. Add explicit upper-bound tests.

## Feature and evidence findings

### TM-15 — Medium — The advertised serde feature supplies no serialization

**Location:** crate `Cargo.toml:21`; `src/lib.rs:1`; crate `README.md:305`. **Scale:** crate feature and consumer API. **Kind:** reproduced missing advertised capability.

Enabling `serde` adds the dependency but no public Turing types implement its traits. A consumer asserting Serialize and Deserialize for `Scale` and `StepOutputs` fails with four E0277 errors while the feature is enabled. The normal all-features suite passes because it never requires those traits.

**Fix:** define the intended serialized surface and implement/test it, or remove the feature and claim. Do not equate serializable configuration with an engine checkpoint: register, RNG position, pending outputs, and clock state are separate requirements.

### TM-16 — Medium — A seed does not establish portable replay

**Location:** `src/engine.rs:55`; `src/engine.rs:81`; original design document lines 709–711; `crates/oxurack-core/src/rng.rs:37`. **Scale:** subsystem and workspace reproducibility contract. **Kind:** unsupported portability claim.

The original analysis requires bit-identical output across platforms and then mandates SmallRng. Rand explicitly documents SmallRng as non-portable; its algorithm can change between versions and differs between 32-bit and 64-bit targets. Existing same-build and fresh-process checks demonstrate repeatability on this host, not a portable musical file format. Core's version-bound wording is narrower and should inform the final contract.

**Fix:** either specify the supported build/architecture compatibility boundary, or adopt a named portable generator plus fixed integer sampling/seed encoding and versioned golden vectors. Any switch changes historical seeded performances and must be versioned. Checkpoints, if later added, must identify the algorithm/state format too. No cross-architecture runtime experiment was performed in this audit; the limitation follows from the exact dependency's published contract.

### TM-17 — Medium — Strong integration tests share an unverified musical oracle

**Location:** `src/shift_register.rs:165`; `src/engine.rs:409`; `src/rack.rs:1440`; `crates/oxurack/tests/turing_machine.rs:310`; example `turing_machine_midi/oracle.rs:5`. **Scale:** subsystem test architecture. **Kind:** evidence gap with demonstrated escapes.

The standalone engine is the expected-value generator for many adapter and MIDI comparisons. That proves transport, scheduling, publication, persistence, and wrapper agreement, but cannot detect a wrong musical engine. Several unit tests explicitly require the false hardware model: upper-byte DAC at length sixteen and adjacent-bit conjunctions. The random test only proves that not every note is identical; it does not establish the claimed probability law or independent output values.

**Fix:** retain these integration tests and relabel their purpose. Add a separate circuit-derived reference model, controlled inversion decisions, fixed state vectors, and independent output truth tables. Include deliberate wrong-tap/wrong-bit/wrong-probability negative controls. Rewrite tests that currently enshrine disproved hardware claims. More copies of the production engine are not additional musical evidence.

### TM-18 — Low — Pedagogical details and the direct MIDI example overstate what they demonstrate

**Location:** crate `README.md:50`; `README.md:207`; `src/shift_register.rs:15`; `src/outputs.rs:13`. **Scale:** documentation. **Kind:** factual and usability defects.

The documentation counts four CD4015 ICs where the schematic has two dual packages, presents hardware component identifications as exact without consistently matching the schematic, and gives a direct MIDI example whose wrapper construction and tick/send calls are commented out. A user can open a MIDI connection and wait through its loop without sending notes. `StepOutputs` also describes silent-step absence although the engine supplies note and velocity on every step and reports gate separately.

**Fix:** repair the current README after the behavioural contract is selected, keep historical analysis immutable, and compile/run a real direct-wrapper example with a recording sender. Explain continuous values versus note authorization. Verify exact component labels against the pinned schematic, or omit unnecessary part-number detail.

## Coherence and intentionally retained behaviour

The hardware model, MIDI rendering, and expansion features currently live inside one engine without a clearly stated boundary. That makes software additions look like circuit emulation. TM-01–TM-07 describe the concrete consequences; the remedy is semantic separation rather than a blanket rewrite.

Two separately represented scale concepts—core's parameter Scale and the engine's private-invariant Scale—require conversion in `rack.rs:744–769` and `rack.rs:1228`. The adapter currently validates the former before constructing the latter. That boundary works for the examined paths. Consolidating it could help maintenance, but would risk entangling the standalone crate with Bevy/core; no urgent replacement is justified by this audit.

The following are **existing explicit policies**, not newly discovered violations of their approved contracts:

- Publication follows Consume by one sample; only `step` is cleared on idle samples. Other outputs are last-step snapshots. The probe confirms `div2` remains high on the next idle sample. It is a held divider indication, not a one-sample event.
- Reset clears engine memory and counters but preserves published port snapshots until another step; the probe still reads the previous nonzero `register_bits` after reset. This can surprise a user, but the existing tests explicitly require it. A change needs a new output/reset contract.
- Reset takes priority over MOVE, which takes priority over CLOCK, and losing simultaneous edges are consumed. The implementation and tests agree.
- `move_step()` advances the current probabilistic engine while leaving counters unchanged. It is internally consistent; equivalence to Stellare's MOVE operation remains unverified.
- Saving a rack preserves configuration and seed, not the running Turing state. The current root README states this accurately. Lack of checkpointing is not recast here as a newly broken existing promise.
- The same RNG stream serves register decisions and sampled noise. Changing draw count or sampling policy can change future patterns. This is a compatibility consideration, not evidence of biased randomness or a present concurrency bug.

These policies matter when specifying a faithful replacement. They should not be changed incidentally while fixing an unrelated defect.

## Checks that came back clean

1. Exhaustive left-shift/incoming-bit comparison: **0 failures in 131,072 state/bit cases**.
2. Selected feedback tap comparison across all 65,536 states and all eight real lengths: **0 failures in 524,288 cases**.
3. No `unsafe` code, raw-pointer manipulation, manual Send/Sync implementations, or synchronization primitives were found in the Turing crate.
4. The pure step path performs no device I/O, sleeps, filesystem access, or per-step Vec/String construction. Device sending is confined to the optional wrapper.
5. Default feature boundaries preserve standalone operation; core/Bevy dependencies remain optional through `rack`.
6. Adapter spawn validates before creating entities. Invalid parameter tests cover wrong variants, malformed scales, finite probability bounds, ranges, and no orphan entities.
7. Adapter failed setters preserve state and seeded continuation; configured WRITE base and held modulation are separated and covered by existing tests.
8. Existing rack tests cover wide-clock non-retriggering, delayed publication, simultaneous-edge priority, pause/resume, fresh-process replay, changed seed/name controls, and unrelated-instance isolation.
9. MIDI send errors in the direct wrapper propagate through `Result` and retain their source. TM-12 concerns lost retry state, not swallowed errors.
10. Fixed nonzero divider constructors and invariant-based port lookups are not treated as caller-controlled panics merely because they use unwrap/expect. The caller-reachable defects are separately identified in TM-09 and TM-14.

## Verification and limits

| Check | Result | Receipt |
| --- | --- | --- |
| Standalone `cargo test --locked --offline -p oxurack-mod-turingmachine` | 112 passed, 0 failed, 0 ignored | [Log](evidence/01-default-tests.log) |
| Crate tests with all features | 134 passed, 0 failed, 0 ignored | [Log](evidence/02-all-feature-tests.log) |
| Public rack Turing integration tests | 5 passed, including fresh subprocesses | [Log](evidence/04-rack-integration.log) |
| All-feature/all-target Turing Clippy with `-D warnings` | Exit 0 | [Log](evidence/07-clippy.log) |
| Public API and rack probes | Reproduced values, panics, held snapshots, accepted zero-only range | [Log](evidence/03b-behaviour-probe.log) |
| Exhaustive register comparisons | Expected mismatches and clean controls asserted | [Log](evidence/08-exhaustive-register.log) |
| Unchanged direct MIDI wrapper with recording/failing sender | Both lifecycle defects reproduced | [Log](evidence/06-midi-wrapper-probe.log) |
| Enabled-serde consumer trait check | Expected exit 101; four missing-trait errors | [Log](evidence/09-serde-contract-negative.log) |

Clippy/Cargo also report a future-compatibility notice for dependency `block 0.1.6`; it did not fail these commands. An initial temporary probe resolution failed because a fresh offline solve rejected yanked `spin 0.10.0`; replay using the repository's existing lockfile succeeded. The failed receipt is retained. No production tests were modified, and probes live in separate audit artifacts.

This review did not measure actual hardware, run a VCV binary, perform a fresh whole-workspace test/coverage/soak campaign, or claim independent-contributor acceptance of proposed fixes. The complete evidence inventory and replay instructions are in [evidence/README.md](evidence/README.md). Recommendations appear in [the alignment proposal](04-alignment-recommendations.md).
