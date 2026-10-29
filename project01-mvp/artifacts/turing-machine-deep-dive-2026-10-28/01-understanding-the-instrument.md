# Understanding the Turing Machine

The Music Thing Modular Turing Machine makes a small musical process available to your hands. You listen while it generates a pattern, reduce its willingness to change when something catches your ear, and let a little uncertainty back in when the pattern needs to move on. Understanding its circuitry helps explain why it has a recognisable musical character—and why implementing a generic random sequencer does not reproduce that character.

This account describes the Mk2 main module and its Pulses and Volts expanders. Software additions are identified separately. The [source comparison](02-sources-and-software-comparison.md) records the exact hardware and software revisions behind the explanation; the [audit](03-rust-audit.md) assesses Oxurack against it.

## Begin with a patch you can hear

Imagine a steady clock, a Turing Machine, an external pitch quantizer, an oscillator, and an envelope controlling a VCA. The clock advances the machine. Its main voltage output chooses pitch through the quantizer. Its pulse output can trigger the envelope. Alternatively, trigger the envelope with the master clock to hear every pitch step, including steps on which the machine's pulse output is silent.

Those two patches answer different musical questions. The first lets one underlying pattern influence both pitch and rhythm. The second lets you hear the entire pitch contour while the rhythm stays regular. Neither requires the Turing Machine itself to know about note names, keys, velocity, or MIDI.

The main output is a voltage held between changes. An oscillator interprets that voltage as pitch only because you patch it to a pitch input. The same sequence can control a filter, a wavefolder, a delay parameter, or another sequencer. A quantizer is a further musical interpretation, rather than part of the original main module.

## What the machine remembers

There are sixteen binary memory positions. Each holds a zero or a one. On each clock edge, every stored bit moves one position along the chain, and a new bit enters the first position. The length control selects an earlier or later position as the source of feedback.

In the notation below, `b0` is the newest bit and `b15` the oldest. This is a software notation chosen to make the arithmetic clear; the schematic's `B1`–`B8` labels run in a different order.

```mermaid
flowchart LR
    F[Selected feedback bit] --> C[Keep or invert]
    C --> B[New bit b0]
    B --> S[Shift through all 16 positions]
    S --> F
    S --> D[Fixed first 8 positions]
    D --> V[Binary weighted voltage]
    D --> G[Gate and pulse expansion]
    D --> W[Five adjustable Volts weights]
    N[Noise and main control] --> C
```

The important separation is between **where feedback is taken** and **where outputs are read**. Changing length moves the feedback connection. It does not move the DAC to a different group of eight memory positions. All sixteen positions keep shifting, including those beyond the selected feedback position.

The Mk2's eight length selections are **2, 3, 4, 5, 6, 8, 12, and 16**. The front schematic's switch connections establish this directly. Ten is not an original length selection. Seven is not one either. [Mk2 design files](https://github.com/TomWhitwell/TuringMachine/tree/ad812bba9c28e91fdcb269df54e30a257cfe9c7e/Hardware).

## The large knob chooses between keeping and inverting

The noise circuit does not simply pour replacement bits into the register. It influences a switch choosing between the selected feedback bit and its inverse. If feedback is one, the two possibilities are one and zero; if feedback is zero, they are zero and one.

Let `q` be the probability of inversion at a clock edge:

```text
feedback = b[L - 1]
incoming = feedback XOR invert_decision
new_register = ((old_register << 1) | incoming) & 0xffff
```

The designer's operating description gives three landmarks: at the clockwise extreme, the sequence recirculates; around noon it randomises; at the counterclockwise extreme, feedback is always inverted. Between those landmarks it changes less often than at the centre. [Designer’s operating guide](https://www.musicthing.co.uk/Turing-Machine/).

| Position | Idealised inversion probability | What you hear |
| --- | --- | --- |
| Clockwise extreme | `q = 0` | A preserved repeating pattern |
| Near clockwise extreme | Small `q` | A recognisable pattern with occasional changes |
| Centre | Approximately `q = 0.5` | Unpredictable incoming bits |
| Near counterclockwise extreme | `q` near one | A mostly inverted repeating process with occasional deviations |
| Counterclockwise extreme | `q = 1` | An inverted-feedback cycle, conventionally called double locking |

These are behavioural landmarks, not a measured calibration curve. The physical knob and CV set a comparator threshold against analogue noise. Its actual probability curve depends on that circuit and its adjustment. A software choice such as `q = 1 - knob_position` is a useful explicit idealisation, not a discovered component-level law.

### Why the other extreme doubles the cycle

With length four, consider the active four-bit word `1011`, written oldest to newest. If feedback is always inverted, the sequence of active words is:

```text
1011 → 0110 → 1101 → 1010 → 0100
0100 → 1001 → 0010 → 0101 → 1011
```

After four clocks, every bit has become its complement: `1011` becomes `0100`. After another four, the original word returns. For length sixteen, this creates a nominal thirty-two-clock cycle using sixteen bits of storage.

“Twice the length” describes the return period guaranteed by the process. Particular patterns can have a shorter fundamental period because of their internal symmetry. Musical quantization can also make distinct voltages sound like the same note. With short lengths, output positions beyond the feedback tap first need to fill with the recirculating pattern; arbitrary startup contents can create a short transient.

The complementary half of the cycle has a mathematical relationship to the first half. Once the eight-bit output window follows the inverted loop, complementing its bits changes its numeric value from `d` to `255 - d`. An ideal linear voltage output therefore reflects about its midpoint. Passing that through a musical quantizer can obscure the symmetry. This is an arithmetic deduction from the circuit topology, rather than a claim about measured pitch from a particular physical unit.

## How eight bits become a moving contour

The main DAC reads the first eight stages, using binary weights. With `b0` newest, its digital value is:

```text
d = b0 + 2*b1 + 4*b2 + 8*b3 + 16*b4 + 32*b5 + 64*b6 + 128*b7
```

Each successive stage carries twice the numerical weight. A bit entering at the low end makes a small contribution; as it travels along the register, its contribution grows. When it leaves the eight-bit output window, that contribution disappears. Other travelling bits overlap it. This is one source of the characteristic rising, folding, and dropping contour.

For an eight-bit locked loop beginning at `10110010`, the fixed-window values are:

| Clock offset | Output bits | Decimal DAC value |
| --- | --- | ---: |
| 0 | 10110010 | 178 |
| 1 | 01100101 | 101 |
| 2 | 11001010 | 202 |
| 3 | 10010101 | 149 |
| 4 | 00101011 | 43 |
| 5 | 01010110 | 86 |
| 6 | 10101100 | 172 |
| 7 | 01011001 | 89 |
| 8 | 10110010 | 178 |

This is not eight unrelated stored note values. Each value is made from almost the same travelling bits as the previous value. Even with independent fair incoming bits, adjacent eight-bit output windows share seven bits and are statistically dependent. “Fully random” at the centre does not mean independent random pitches at every step.

The SCALE knob attenuates the voltage excursion. It changes the pitch span when the output feeds a pitch input; it does not select a musical scale. Reducing excursion before an external quantizer can turn wide leaps into a compact melodic figure. A root/key selection in software is an additional pitch-processing policy.

I have not assigned a precise full-scale output voltage here. The schematic supports the topology and weighting; component references, tolerances, loading, and calibration matter for an exact voltage claim. A normalized `d / 255` representation is sufficient for the musical and software analysis.

## Why small changes can travel through several notes

A feedback-bit change is not a command to replace one isolated melody step. It changes a travelling bit. That bit influences successive output windows with different binary weights, and returns through feedback later. The effect can therefore spread across a contour and across subsequent repetitions.

At a low independent inversion probability `q`, the chance of at least one inversion during `L` clocks is:

```text
1 - (1 - q)^L
```

For `L = 16` and `q = 0.01`, this is about 14.9%. That calculation counts bit-inversion events under the independent-decision model. It does not predict an exactly audible change every seventh loop: repeated pitches, quantization, and previous mutations affect what you hear.

Near the other locked extreme, the rare event is a failure to invert, so the corresponding deviation probability is based on `1 - q`. Both ends can produce slowly evolving repetition. They have different underlying repetition structures.

## WRITE is a separate intervention

The main probability control and the WRITE switch are different controls. The Mk2 schematic labels the large potentiometer CHANGE. Its WRITE switch can force the incoming data toward zero or one while clocks move the register. Holding an override therefore edits or fills the pattern over time. It is not an instantaneous erase of all sixteen memory positions.

A software implementation can preserve this distinction with an explicit incoming-bit mode: normal feedback processing, force zero, or force one. A separate clear/reset operation may be useful, but it should be described as a software extension. In the inspected Mk2 schematic, the register reset pins are tied to ground; there is no front-panel reset jack matching Oxurack's current `reset()` description.

## Rhythm comes from the same travelling bits

An unmasked gate reports whether a particular memory bit is one. If consecutive incoming bits are both one, the gate can remain high across clock boundaries.

A hardware pulse is different. The backpack masks a bit with the clock level:

```text
gate_i  = b[i - 1]
pulse_i = gate_i AND clock_high
main_pulse = pulse_1
```

Thus consecutive ones can produce distinct pulses with a low interval between them, provided the clock returns low. Main PULSE OUT follows the newest bit masked by the clock, not the most significant bit of the pitch DAC. Those alternatives have very different musical consequences: selecting the DAC's most significant bit preferentially triggers the high half of its numeric pitch range.

The Pulses expander exposes seven individual pulse streams and four intersections:

| Panel label | Logic after clock masking |
| --- | --- |
| 1 through 7 | The corresponding single-bit pulse |
| 1+2 | Pulse 1 AND pulse 2 |
| 2+4 | Pulse 2 AND pulse 4 |
| 4+7 | Pulse 4 AND pulse 7 |
| 1+2 / 4+7 combined label | Pulse 1 AND pulse 2 AND pulse 4 AND pulse 7 |

The plus signs are panel naming for these intersections; they do not indicate addition, OR, fractions, or clock-division ratios. The expander schematic establishes the AND relationships. [Pulses schematic](https://github.com/TomWhitwell/Turing-Pulse-Expander/blob/1c127c88dcfc28beadcd21112bba602af2d16a8e/Hardware/pulses_rev2.sch).

Under independent fair bit assumptions, a single stage is high half the time, a two-stage intersection a quarter, and a four-stage intersection a sixteenth. Those are illustrative marginal probabilities. Short locked loops can repeat the same underlying bit at multiple taps, so the independence assumption fails; temporal relationships also remain correlated. A sparse output is not necessarily a regular divider.

## Volts changes the reading of the pattern

Volts takes five unmasked gate stages, attenuates each with a separate potentiometer, and sums their contributions. In an idealised description:

```text
v_volts = w1*gate_1 + w2*gate_2 + w3*gate_3 + w4*gate_4 + w5*gate_5
```

The hardware output circuitry supplies the actual gains and electrical range. Unlike the fixed binary DAC, these five weights are adjustable. You can make a bit contribute a large interval, a small interval, or almost nothing. The result follows the same evolving memory but can have a different melodic contour. It is not simply the main DAC output quantized into a second key. [Volts design files](https://github.com/TomWhitwell/Volts/tree/46d76d2fc71a03f4059c55491a8d4a7294ce1fee/Hardware).

A useful two-voice patch sends the main output through one pitch quantizer and Volts through another. Changes remain related because both voices read the same bits, but they need not move in parallel. That shared cause is part of the instrument's appeal.

## What software can usefully add

Software can add deterministic seeds, captured register state, exact bit editing, extra lengths, reverse movement, reset, dedicated lock controls, quantization, MIDI velocities, and additional rhythm outputs. These can be good musical choices. They become confusing when their names imply that they reproduce a circuit or panel control that does something else.

Oxurack's sampled random CC output is a sensible MIDI-domain addition. It is not the hardware's continuous audio-rate noise output. Likewise, a MIDI note-off policy, note duration, and velocity source must be chosen explicitly; the main hardware does not prescribe them.

My second opinion of the original design is favourable. It gets a rich musical relationship from a small number of parts: the same travelling bits govern repetition, contour, and related rhythms, while two qualitatively different locked regimes surround an area of uncertainty. Its limitations—no exact recall of a lost pattern and limited direct programming—help define its performance character. Software can relax those limitations while preserving the relationships that make the instrument distinctive.
