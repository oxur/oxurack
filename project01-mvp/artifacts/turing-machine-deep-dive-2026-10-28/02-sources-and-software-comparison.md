# Turing Machine source review and software comparison

Reviewed 2026-10-28. The hardware schematics establish the reference behaviour. Software implementations provide comparisons and useful design alternatives; they do not override the hardware evidence.

## Sources and exact revisions

| Source | Revision or locator | What it supports |
| --- | --- | --- |
| Tom Whitwell, Mk2 main module | [`ad812bba9c28e91fdcb269df54e30a257cfe9c7e`](https://github.com/TomWhitwell/TuringMachine/tree/ad812bba9c28e91fdcb269df54e30a257cfe9c7e) | Front/back Eagle schematics, matching PDF, feedback and DAC topology, controls, expansion connectors |
| Tom Whitwell, Pulses | [`1c127c88dcfc28beadcd21112bba602af2d16a8e`](https://github.com/TomWhitwell/Turing-Pulse-Expander/tree/1c127c88dcfc28beadcd21112bba602af2d16a8e) | Seven individual pulses and four AND combinations |
| Tom Whitwell, Volts | [`46d76d2fc71a03f4059c55491a8d4a7294ce1fee`](https://github.com/TomWhitwell/Volts/tree/46d76d2fc71a03f4059c55491a8d4a7294ce1fee) | Five variable gate weights and summing/output circuitry |
| Designer's current main-module page | [Turing Machine](https://www.musicthing.co.uk/Turing-Machine/) | Performance interpretation, both locked extremes, designer's musical intent |
| Original 2012 documentation | [TuringRev1Docs.pdf, pp. 1–3](https://www.musicthing.co.uk/collateral/TuringRev1Docs.pdf) | Explicit explanation of feedback inversion and noise-controlled switching; historical Mk1 context |
| Designer's expander descriptions | [Pulses](https://www.musicthing.co.uk/Turing-Pulse-Expander/), [Volts](https://www.musicthing.co.uk/Turing-Volts-Expander/) | Intended musical uses and output inventories |
| Stellare public repository | [`2bdfa2a736306dd7a6722c3b1565704a8027427d`](https://github.com/stellare-modular/vcv-rack/tree/2bdfa2a736306dd7a6722c3b1565704a8027427d) | README and panel image; inspected all 15 commits for implementation source |
| Stellare VCV listing | [Library entry](https://library.vcvrack.com/StellareModular/TuringMachine) | Distribution listing and freeware designation |
| Infinite-Noise VCV implementation | [`44859c803389b01eabf5d01e3bf2f47e12ff88e0`](https://github.com/pellelil/InfNoiseRack/tree/44859c803389b01eabf5d01e3bf2f47e12ff88e0) | Executable C++ design and manual for an independent software interpretation |
| Rand's exact dependency documentation | [SmallRng 0.10.1](https://docs.rs/rand/0.10.1/rand/rngs/struct.SmallRng.html) | Non-portability of the current RNG abstraction |
| MIDI Association | [MIDI 1.0 message summary](https://midi.org/summary-of-midi-1-0-messages) | Seven-bit note-number field, distinct from velocity and channel |

The original local analysis is preserved at `project01-mvp/arc06-module-catalog/slice01-turing-machine/artifacts/0001-turing-machine-to-midi-module-design-doc.md`, version 1.0, marked Final. It is an object of this review, not authority for hardware claims.

## How the schematic was checked

I rendered and visually inspected the two Mk2 sheets, the Pulses sheet, and the Volts output sheet. I also parsed the Eagle XML into part and net inventories. [Extracted connections](evidence/05-schematic-nets.txt) preserve the latter evidence. This avoids inferring connectivity merely from a nearby symbol or a plausible-looking panel label.

The decisive connections are:

1. `SHIFTREG_MAIN.B.QA` is `B8_BACK`, the first stored stage. Through the front connector, `B8_FRONT` reaches the DAC's `B8-LSB`. Successive stages reach successively larger DAC weights, ending at `B1-MSB`. The DAC connections remain fixed when length changes.
2. The LENGTH switch selects `B7`, `B6`, `B5`, `B4`, `B3`, `B1`, `STEP_12`, or `STEP_16` as the return connection. Those correspond to 2, 3, 4, 5, 6, 8, 12, and 16 stages. There is no 10-stage connection.
3. The four named shift-register sections belong to **two dual four-bit CD4015 packages**. They are not four separate sixteen-pin ICs. All sections receive the clock.
4. `AND_1.A` receives `B8_BACK` and buffered clock. Its output `PULSE1` drives `BUFFER2.F`, which feeds main `PULSE_OUT_BACK`. Other backpack AND gates combine one bit with clock, not adjacent data bits with one another.
5. Pulses' `IC1.C`, `.A`, and `.D` combine pulse pairs 1/2, 2/4, and 4/7. `.B` combines the 1/2 and 4/7 results, producing the four-way intersection.
6. Volts connects GATE1–GATE5 to five potentiometers and sums the wipers. It does not contain a scale/key quantizer.
7. All CD4015 reset inputs are on `GND_BACK`. A software clear operation is therefore not an emulation of a Mk2 front-panel reset input.

The schematic supports a Boolean behavioural model with ideal edge timing. This review did not perform SPICE simulation or measure a physical unit. Comparator probability calibration, exact full-scale voltages, analogue settling/glitches, and electrical loading remain outside the demonstrated claims.

The Mk1 explanation is valuable because it explicitly describes keep/invert feedback. Its old length switch, electrical details, and voltage prose are not silently carried into the Mk2 model. For example, its text calls the all-ones byte 256; the actual eight-bit integer maximum is 255. Primary documentation can contain mistakes too.

## Stellare: panel evidence, source unavailable in the inspected repository

My initial chat described the Stellare link as source code. That was premature. The retrieved repository has a README and images. Its public Git history contains no C++ implementation files. The VCV listing calls the plugin freeware and does not supply a source-code link. I cannot make claims about its internal algorithm from this material.

The [panel image at the inspected commit](https://github.com/stellare-modular/vcv-rack/blob/2bdfa2a736306dd7a6722c3b1565704a8027427d/doc/turingmachine.png) is nevertheless informative. It shows:

- Individual outputs 1–7 and combinations 1+2, 2+4, 4+7, and the combined 1+2/4+7 label.
- A separate 0/1 WRITE control, left/right MOVE controls, MOVE and RESET inputs, a SCALE control, CLOCK and CV inputs, NOISE output, and two main output sockets.
- Five right-side controls associated visually with the additional voltage output.

The alleged half- and quarter-speed clock outputs in the local design are not present in this image. In particular, 4+7 is a conjunction of stages, not a fraction. The image also does not show SCALE as a separate pitch-quantizer output jack. The underlying hardware SCALE control is an output attenuator.

The panel establishes the presence of controls; it does **not** establish how MOVE handles direction, whether it changes probability decisions, how RESET restores state, the probability curve, or software pulse widths. Oxurack's `move_step()` cannot be declared Stellare-compatible merely because both use the word MOVE.

I did not run the Stellare binary, reverse engineer it, contact its authors, or infer unavailable implementation details. A source release or a controlled black-box session could extend this comparison later.

## Infinite-Noise: an inspectable independent implementation

The [VCV entry](https://library.vcvrack.com/InfiniteNoise/TuringMachine) links to published source. I read its 794-line `src/TuringMachine.cpp` and corresponding `doc/TuringMachine.md` at the pinned revision. This is a source inspection, not a build or live Rack acceptance test; its base-class processing and full plugin were not independently audited.

| Behaviour | Original Mk2 | Infinite-Noise implementation | Current Oxurack |
| --- | --- | --- | --- |
| Memory and shift | All 16 stages shift | 32-bit word; active segment rotates right | All 16 stages shift left |
| Length | Eight selected feedback taps | Integer 3–32 | Nine choices including added 10 |
| Mutation | Keep or invert selected feedback | Rotation and mutation are separate actions; default affected bit is bit zero | Keep feedback or substitute a fair random bit |
| Inverted locked regime | Opposite extreme of main knob | With default clock/rotation coupling, change probability 100% and bit probability centred, mutates bit zero on every clock | Not expressible by existing WRITE setting |
| Primary value | Fixed first eight stages, binary weighted | Low eight bits of active rotated segment | Window moves when length exceeds eight |
| Short-loop output | Real stages outside feedback loop fill over clocks | Repeats active bits immediately to construct eight-bit output | Real 16-bit shift chain, but hardware claims use wrong length list |
| Further value output | Volts: five adjustable stage weights | Fixed/equal-weight population count over eight bits | A second quantization of the same DAC byte |
| Rhythmic outputs | Clock-masked stages and specified intersections | Eight stages, eight pair intersections; selectable held gates or rising-edge triggers | Eight held gates and six adjacent-bit intersections |
| Quantization | External pitch-processing choice | Optional software output quantization | Built into both note outputs |
| Reset and memory persistence | No front reset jack or digital patch recall | Reset modes; serializes the register in patch JSON | Clear operation; rack saves configuration/seed, not register or RNG state |

The key code paths are [rotation, output construction, and mutation](https://github.com/pellelil/InfNoiseRack/blob/44859c803389b01eabf5d01e3bf2f47e12ff88e0/src/TuringMachine.cpp#L284-L341), [clock and rotation processing](https://github.com/pellelil/InfNoiseRack/blob/44859c803389b01eabf5d01e3bf2f47e12ff88e0/src/TuringMachine.cpp#L547-L598), and [value and rhythm output](https://github.com/pellelil/InfNoiseRack/blob/44859c803389b01eabf5d01e3bf2f47e12ff88e0/src/TuringMachine.cpp#L627-L669).

At its default centred bit-probability control, `randomizeBit()` inverts the selected bit. Its separate change-probability control decides whether to do that at all. Rotation acts on the active segment, and happens before mutation when both triggers arrive. This makes the state transition easy to inspect and exposes both unchanged and always-inverted regimes. It is still not a drop-in hardware oracle: rightward rotation and mutating the low bit after rotation give a different state convention from the hardware's leftward shift and selected feedback tap.

Its two output weightings illustrate a useful design distinction. Binary weighting makes a bit's position important; equal weighting makes the output depend on the count of ones. Neither is the original five adjustable Volts weights. Its trigger mode also fires on the **rising transition of a bit condition**, not once per clock-high interval for every consecutive one. Calling both outputs “triggers” without specifying retriggering would hide a meaningful difference.

The comparison also demonstrates why another implementation must be checked rather than trusted wholesale. In the random-bit mode, the source selects modulo `max(length, 8)` at lines 316–319. That does not match the manual's description of choosing among the lowest eight bits, or fewer for short lengths: at length 16 it can select any of sixteen positions, and at length 3 it can select eight. Also, the configured bit-probability CV/trim identifiers are not read in `randomizeBit()` or the processing path in this file. These are source-level observations, not a live reproduction or a full plugin defect assessment.

The useful lesson for Oxurack is to separate memory, mutation, readout, and timing policies explicitly. It is not to copy this implementation's features or assume its manual is a specification of the Mk2. No third-party implementation code was incorporated into Oxurack during this review.

## Assessment of the original open hardware design

The design is coherent. A finite memory, a probabilistic keep/invert feedback switch, fixed binary readout, and related bit-derived outputs form a small system with musically legible behaviour. The choice to expose a probability continuum between two stable regimes is particularly important: it gives the performer more than a single lock/random axis.

Its performance limitations are real: a changed pattern is not recoverable through a digital undo, short feedback loops constrain the relationship between output taps, pitch requires an external tuning/quantization decision, and analogue noise calibration affects knob response. Those limitations are not evidence of poor design; they are constraints a software port must either reproduce or deliberately relax.

The original local analysis correctly identified the broad shift-register idea and the value of keeping a standalone engine. It did not reliably reconstruct the detailed circuit. Several precise-looking assertions—moving DAC tap, six adjacent-bit pulse outputs, Volts as scale quantization, and VCV clock divisions—are contradicted by the actual sources. The implementation largely follows those assertions. The repair therefore begins with a corrected behavioural contract, not a larger test count against the same inherited assumptions.
