# oxurack-mod-turingmachine

A MIDI-domain software model of the documented digital path of the
[Music Thing Modular Turing Machine Mk2](https://musicthing.co.uk/pages/turing.html).
It applies seeded shift-register randomisation and looping to MIDI note,
velocity, gate, and CC streams; it does not simulate analog voltages or claim
complete electrical equivalence.

The library is designed for two primary use cases:

1. Embedding in an application (DAW plugin, standalone sequencer).
2. Live-coding / REPL experimentation with a minimal-ceremony API.

The optional `rack` feature exposes `TuringMachineModule`, an ECS adapter for
the same seeded software engine. The model follows the documented Mk2 digital main path and models the Pulses
stage/AND relationships; it does not model analog circuitry. Its Volts
readout is a normalized software model; it does not claim measured electrical
Volts-expander equivalence. It has six
inputs (`clock`, `write_modulation`, `change_modulation`, `write_override`,
`reset`, and `move`) and 45 scalar outputs: `step`; `note`/`note_valid`;
`velocity`/`velocity_valid`; `gate`; `scale_note`/`scale_note_valid`;
`pulse_1` through `pulse_6`; `gate_1` through `gate_8`; `div2`, `div4`,
`noise_cc`, `register_bits`, `length`, `write_probability`, `dac_byte`,
`main_cv`, and `inversion_probability`; clock-masked `pulse_stage_1` through
`pulse_stage_7`, the actual `pulse_1_2`, `pulse_2_4`, `pulse_4_7`, and
`pulse_1_2_4_7` conjunctions; plus `volts` and `volts_note`/`volts_note_valid`.
Its 16 canonical parameters are
`inversion_probability`, `write_mode`, `engine_version`, `length`,
`length_position`, `scale`, `root`, `note_min`, `note_max`,
`scale_output_scale`, `scale_output_root`, and `volts_weight_1` through
`volts_weight_5`. The `write_probability` getter
and setter remain a legacy alias outside the schema.

The adapter follows the rack's five-phase sample contract. It reads input
edges during `Consume`, advances the standalone engine there, and publishes
the resulting `StepOutputs` during the following sample's `Produce` phase.
Only a false-to-true gate transition triggers `clock`, `reset`, or `move`;
simultaneous rising edges are resolved as reset, then move, then clock. A
stopped rack preserves pending work and held outputs for resume. The adapter
uses the patch's `ModuleSpawnContext` seed and does not open MIDI endpoints or
perform real-time I/O; the existing `midi-io` feature remains a separate
standalone wrapper.

The configured canonical control is inversion probability `q`: zero preserves
the feedback bit, one always inverts it, and one half flips fairly. The legacy
`write_probability` alias maps `p` to `q=(1-p)/2`; its getter is the lossy
`max(0, 1-2q)`. Held `write_modulation` retains that legacy CV meaning, while
`change_modulation` adds directly to q. Every Consume queues a clock-masked
readout; Produce publishes it one sample later and asserts `step` only for an
explicit clock, move, or reset event.

## Signal chain

The diagram below shows the hardware signal path and its Rust equivalent.
Each box is a struct re-exported at the crate root.

```
                          CLOCK tick
                              |
                              v
                   +---------------------+
                   |   ShiftRegister     |  16-bit software state
                   |   .clock(new_bit)   |
                   +---------------------+
                              ^
                              |
              +-------------------------------+
              |  q-controlled feedback       |  software model
              |  normal / force-zero / one   |
              +-------------------------------+
                              ^
                              |
                   feedback_bit(length)
                   physical selector            positions 0..=7
                              |
                              v
              +-------------------------------+
              |   fixed dac_byte = bits 0..7  |  digital readout
              +-------------------------------+
               /          |           \
              v           v            v
   +-------------+  +------------+  +--------------------+
   | Quantizer   |  | Quantizer  |  | newest bit (bit 0) |
   | note_from_  |  | velocity_  |  +--------------------+
   | dac()       |  | from_dac() |           |
   +-------------+  +------------+           v
         |                |          +--------------------+
         v                v          | AND sampled       |
                                     | clock-high         |
                                     +--------------------+
                                               |
                                               v
                                      StepOutputs::gate
  StepOutputs::note  ::velocity
                                   bits[0..7]
                                    /       \
                                   v         v
                          pulses[0..5]   gates[0..7]
                       (software pairs) (software readout)

             bits 0..6 AND sampled clock ---> Pulses stages 1..7
             stages 1&2, 2&4, 4&7, 1&2&4&7 ---> four physical AND outputs

Main gate and Pulses outputs use the sampled clock level independently.
`read_outputs(false)` lowers both without advancing the register or consuming
RNG; the read leaves `rawVolts` unchanged.

             bits 0..4 x weights 1..5
                        |
                        v
              sum(weight[i] * bit[i]) / 5 ---> normalized `volts`
                        |
                        v
              round(volts * 255) -> main quantizer -> `volts_note`

              +---------------+  +---------------+
              | ClockDivider  |  | ClockDivider  |
              | division=2    |  | division=4    |
              +---------------+  +---------------+
                     |                  |
                     v                  v
              StepOutputs::div2  StepOutputs::div4

              +-------------------------------+
              |  second RNG draw >> 57          |  software noise value
              +-------------------------------+
                              |
                              v
                    StepOutputs::noise_cc
```

## Quick start

Add the dependency to your `Cargo.toml`:

```toml
[dependencies]
oxurack-mod-turingmachine = { path = "crates/oxurack-mod-turingmachine" }
```

Create an engine, tick it, and read the outputs:

```rust
use oxurack_mod_turingmachine::{TuringMachine, Scale};

let mut tm = TuringMachine::new();

// Optionally configure before ticking.
tm.set_scale(Scale::pentatonic_minor());
tm.set_root(2);               // D
tm.set_length(8);              // 8-step loop
tm.set_inversion_probability(0.5); // fair feedback inversion
tm.set_note_range(48..=72);    // C3--C5

let out = tm.tick();

if out.gate {
    println!(
        "Note ON: note={}, vel={}",
        out.note.unwrap_or(0),
        out.velocity.unwrap_or(0),
    );
}
```

For **deterministic / reproducible** sequences, use a seeded constructor:

```rust
use oxurack_mod_turingmachine::TuringMachine;

let mut tm = TuringMachine::with_seed(42);
// Two engines built with the same seed produce identical output.
```

## Live-coding example

A tight loop simulating a sequencer session. Each tick prints the register
state and the current note.

```rust
use oxurack_mod_turingmachine::{TuringMachine, Scale};
use std::thread;
use std::time::Duration;

fn main() {
    let mut tm = TuringMachine::with_seed(123);
    tm.set_scale(Scale::dorian());
    tm.set_root(0);          // C
    tm.set_length(8);
    tm.set_write(0.8);       // mostly looping, occasional mutation

    for step in 0..32 {
        let out = tm.tick();

        print!("step {:>3}  reg {}  ", step, tm);

        if out.gate {
            println!(
                "NOTE {:>3}  vel {:>3}",
                out.note.unwrap_or(0),
                out.velocity.unwrap_or(0),
            );
        } else {
            println!("--rest--");
        }

        // Simulate a 120 BPM clock (500 ms per beat).
        thread::sleep(Duration::from_millis(500));
    }
}
```

## Validated MIDI sender example (feature-gated)

Enable `midi-io` to use `MidiTuringMachine`, the production wrapper that
converts engine ticks to Note On, Note Off, and optional CC messages. The
shipped example runs that wrapper with a recording sender, so it can be
executed and inspected without opening a MIDI endpoint:

```toml
[dependencies]
oxurack-mod-turingmachine = { path = "crates/oxurack-mod-turingmachine", features = ["midi-io"] }
```

```sh
cargo run -p oxurack-mod-turingmachine --example validated-midi --features midi-io
```

The example writes recorded MIDI bytes as hex to stdout and a short run
diagnostic to stderr. Applications can construct the same wrapper with a
`midir::MidiOutputConnection` for actual port I/O.

```rust,no_run
use oxurack_mod_turingmachine::{MidiTuringMachine, Scale, TuringMachine};

let midi_out = midir::MidiOutput::new("oxurack-mod-turingmachine")?;
let port = midi_out.ports().first().expect("no MIDI output port found").clone();
let connection = midi_out.connect(&port, "tm-out")?;
let mut engine = TuringMachine::with_seed(42);
engine.try_set_quantization(Scale::major(), 0, 48..=72)?;
let mut machine = MidiTuringMachine::new(engine, connection, 0);
machine.tick()?;
machine.all_notes_off()?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Validation and MIDI note semantics

Checked configuration methods return the public `ValidationError` and leave
the previous state intact when a range has no playable scale note or a
probability is non-finite. Compatibility setters keep their signatures: an
invalid update is a documented no-op, and the legacy software `WriteKnob::new`
falls back to 0.5 for a non-finite constructor value. Finite probability values retain their
historical clamp to 0.0--1.0.

MIDI note 0 is a valid key number. `None` represents a missing note; velocity
is always 1--127 when present because MIDI receivers commonly interpret
velocity 0 as Note Off. The standalone sender wrapper records the original
channel and note for each active voice. A failed Note Off preserves that pair
for retry and aborts that tick before starting another note; a later channel
change applies only to future messages. `all_notes_off` uses the same retryable
release path. Pulses outputs model the seven sampled-clock stages and four
documented AND combinations. Volts weights default to one and are independently
configurable; the resulting normalized value is not an analog voltage.

## Versioned patch migration

Rack patches must include the typed RON parameter `"engine_version": String("mk2-v1")`.
Older unmarked patches are rejected with a parameter error instead of silently
changing their sound. A canonical parameter map uses explicit RON variants:

```ron
parameters: {
    "engine_version": String("mk2-v1"),
    "write_mode": String("normal"),
    "inversion_probability": Float(0.5),
    "volts_weight_1": Float(1.0),
    "volts_weight_2": Float(1.0),
    "volts_weight_3": Float(1.0),
    "volts_weight_4": Float(1.0),
    "volts_weight_5": Float(1.0),
}
```

For a manual migration, preserve a copy, add that marker, convert each old
`write_probability: p` to `inversion_probability: (1-p)/2`, choose a
`write_mode` (`normal`, `force_zero`, or `force_one`), and migrate the old
selector manually. Old position 7 maps to physical position 6 (length 12), and
old position 8 maps to physical position 7 (length 16). Old position 6 paired
with old length 10 needs an explicit choice: physical position 5 (length 8) or
position 6 (length 12). When old length and position conflict, use the old
position as the selector and update the length to match; remove the old p field
when adding q because supplying both is ambiguous and rejected. A marker plus p
alone is accepted as a temporary migration alias. The legacy `LengthSelector`
and six adjacent-bit AND-pair outputs are software extensions. Marked patches
without `volts_weight_1` through `volts_weight_5` use the five default weights
of 1.0; saving them writes all five. Older module versions reject the new
weight names as unknown parameters.

The engine identifies its replay stream as `mk2-v1`. With the currently locked
`rand` 0.10.1 dependency, that stream uses Xoshiro256++; the manifest's
`rand = "0.10.1"` requirement permits compatible updates, so the lockfile is
part of the replay environment. A seed is expanded into four little-endian
64-bit words by wrapping SplitMix64. The first draw's low 16 bits initialize
the register. Each tick and move consumes exactly two draws: the top 24 bits of
the first decide inversion using `floor(q * 2^24)`; the top seven bits of the
second produce noise. Forced modes still consume the inversion draw before
replacing the incoming bit. Reads, rejected updates, and reset consume no
draws; reset preserves the stream. Identical replay is scoped to the named
engine version, dependency lock, seed, finite ordered controls, and clock-event
sequence. Cross-architecture measurements cover 64-bit arm64 and x86-64 on one
physical host; they do not establish 32-bit, cross-host, or whole-rack LFO
equivalence. Rack Patch RON stores a configured restart, not register, RNG, or
phase state; this crate exposes no `serde` engine serialization or checkpoint.
For the seed-42 example below, the first four normal-mode steps begin with
`register/DAC/noise` values `d13f/3f/7d`, `a27f/7f/65`, `44ff/ff/10`, and
`89fe/fe/1a` (hexadecimal). These are fixed-width engine vectors; the measured
cross-architecture result has the narrower host/target envelope described
above.
`mk2-core` is a std-only CSV consumer for the actual production engine:

```sh
cargo run --locked -p oxurack-mod-turingmachine --example mk2-core -- \
  --seed 42 --steps 16 --length 16 --inversion 0.5 --mode normal
```

The core example can also set all five Volts weights before ticking. Each value
must be finite and within `0.0..=1.0`:

```sh
cargo run --locked -p oxurack-mod-turingmachine --example mk2-core -- \
  --seed 42 --steps 16 --length 16 --inversion 0.5 --mode normal \
  --volts-weights 1,0.5,0.25,0.75,0
```

## Parameter reference

| Method                          | Hardware equivalent                | Description                                       |
|---------------------------------|------------------------------------|---------------------------------------------------|
| `set_inversion_probability(f32)` | Software control | q: probability of inverting feedback. 0 preserves, 1 always inverts, 0.5 is fair. |
| `set_write(f32)`                | Legacy software alias | Maps old p to q=(1-p)/2; retained for source migration. |
| `modulate_write(f32)`           | Legacy software alias | Signed p offset; checked rejection when q>0.5. |
| `modulate_inversion_probability(f32)` | Software control | Signed q offset, clamped to 0.0..=1.0. |
| `set_length(usize)`             | Physical selector | Nearest physical length: 2, 3, 4, 5, 6, 8, 12, or 16. |
| `set_length_position(usize)`    | Physical selector | Position 0..=7; position 6 = 12 and position 7 = 16. |
| `set_scale(Scale)`              | *(no hardware equivalent)*        | Replaces the main quantizer's musical scale.       |
| `set_root(u8)`                  | *(no hardware equivalent)*        | Root note for quantization. 0 = C, 1 = C#, ..., 11 = B. Clamped to 0--11. |
| `set_note_range(RangeInclusive<u8>)` | *(no hardware equivalent)*   | MIDI note output range. Default is `36..=84` (C2--C6). |
| `set_scale_output_scale(Scale)` | Software extension | Independent scale for the secondary MIDI quantizer. |
| `set_scale_output_root(u8)`     | Software extension | Independent root note for the secondary MIDI quantizer. |
| `reset()`                       | Software operation | Clears register/dividers/count, preserving configuration and RNG stream. |
| `move_step()`                   | MOVE jack/button (VCV addition)   | Advances the register one step without ticking clock dividers or step count. |
| `volts_weights()`               | Volts expander controls | Returns the five configured stage weights, each defaulting to 1.0. |
| `try_set_volts_weights([f32; 5])` | Volts expander controls | Atomically sets all finite weights in `0.0..=1.0`; invalid input leaves the previous weights intact. |
| `try_set_volts_weight(index, f32)` | Volts expander controls | Sets one zero-based stage weight with the same checked range. |

## Scale reference

Fourteen built-in scales are available as constructors on `Scale`:

| Constructor                | Intervals (semitones)            |
|----------------------------|----------------------------------|
| `Scale::chromatic()`       | 0 1 2 3 4 5 6 7 8 9 10 11       |
| `Scale::major()`           | 0 2 4 5 7 9 11                   |
| `Scale::natural_minor()`   | 0 2 3 5 7 8 10                   |
| `Scale::harmonic_minor()`  | 0 2 3 5 7 8 11                   |
| `Scale::pentatonic_major()`| 0 2 4 7 9                        |
| `Scale::pentatonic_minor()`| 0 3 5 7 10                       |
| `Scale::blues()`           | 0 3 5 6 7 10                     |
| `Scale::dorian()`          | 0 2 3 5 7 9 10                   |
| `Scale::phrygian()`        | 0 1 3 5 7 8 10                   |
| `Scale::lydian()`          | 0 2 4 6 7 9 11                   |
| `Scale::mixolydian()`      | 0 2 4 5 7 9 10                   |
| `Scale::whole_tone()`      | 0 2 4 6 8 10                     |
| `Scale::diminished()`      | 0 2 3 5 6 8 9 11                 |
| `Scale::augmented()`       | 0 3 4 7 8 11                     |

Custom scales can be created with `Scale::new(intervals, name)`.

## Output reference

Every call to `tick()` returns a `StepOutputs` struct. The table below lists
each field with its type and the hardware jack it models.

| Field              | Type             | Hardware equivalent                        | Description |
|--------------------|------------------|--------------------------------------------|-------------|
| `note`             | `Option<u8>`     | CV OUT (digital low-byte readout)        | Quantized MIDI note number (0--127). |
| `velocity`         | `Option<u8>`     | *(derived from DAC byte)*                  | MIDI velocity (1--127, never 0). |
| `gate`             | `bool`           | Main digital gate relationship | Newest register bit AND sampled clock-high. |
| `scale_note`       | `Option<u8>`     | Software extension                         | Independently quantized MIDI note (may use a different scale). |
| `pulses`           | `[bool; 6]`      | Software adjacent-bit AND pairs | `pulses[n] = bits[n] AND bits[n+1]` for n in 0..6; not physical PULSE outputs. |
| `gates`            | `[bool; 8]`      | Software gate readout              | Individual gate values for shift register bits 0--7. |
| `div2`             | `bool`           | 1/2 clock out (VCV addition)               | Fires every 2 master clocks. |
| `div4`             | `bool`           | 1/4 clock out (VCV addition)               | Fires every 4 master clocks. |
| `noise_cc`         | `u8`             | NOISE OUT (software random value)      | Random CC value (0--127) each step. |
| `register_bits`    | `u16`            | LED display                                | Raw shift register state. Bit 15 = oldest, bit 0 = newest. |
| `length`           | `usize`          | LENGTH rotary readback                     | Active loop length at this step. |
| `write_probability`| `f32`            | Legacy effective p alias | `max(0, 1-2q)` after held CV. |
| `dac_byte` | `u8` | Fixed low-byte readout | `register_bits & 255`, independent of loop length. |
| `main_cv` | `f32` | Software readout | `dac_byte / 255.0`; no analog-voltage claim. |
| `inversion_probability` | `f32` | Effective q | Configured q after held CV and clamping. |
| `pulses_mk2` | `PulsesOutputs` | Pulses Mk2 expander model | Seven sampled-clock-masked stages (bits 0--6) and the specified digital conjunction relationships, exposed in Rust as `and_1_2`, `and_2_4`, `and_4_7`, and `and_1_2_4_7`. These do not claim measured electrical equivalence. Rack ports and CSV columns retain their `pulse_*` names. The older `pulses` field remains the separate six software adjacent-bit pairs. |
| `volts` | `f32` | Volts expander readout model | `sum(weight[i] * bit[i], i=0..4) / 5`; normalized software value, not an electrical voltage. |
| `volts_note` | `Option<u8>` | Software convenience | Main quantizer applied to `round(volts * 255)` after the first tick/move; `None` after reset. |

## Hardware-to-MIDI mapping

For the complete mapping between hardware signals and this crate's types:

| Hardware signal          | Hardware component             | MIDI equivalent in this crate       |
|--------------------------|-------------------------------|--------------------------------------|
| CV_OUT (fixed low-byte value)| digital low-byte readout    | `StepOutputs::note` (quantized)      |
| PULSE_OUT (newest bit AND clock) | digital gate relationship | `StepOutputs::gate`           |
| NOISE_OUT (bounded random value)  | software random value     | `StepOutputs::noise_cc` (random u8)  |
| LENGTH rotary            | physical length selector   | `MK2_LENGTHS` (eight physical values); legacy `LengthSelector` separately retains software length 10 |
| WRITE knob               | software feedback control     | Legacy software `WriteKnob` retains historical p semantics |
| CV_IN (write mod)        | software modulation control          | Software compatibility method `TuringMachine::modulate_write()` |
| RESET jack               | Software-only control | `TuringMachine::reset()` is software-only |
| MOVE jack/button (VCV)   | Software extension | `TuringMachine::move_step()`         |
| SCALE out (VCV)          | Software extension            | `StepOutputs::scale_note`            |
| PULSE1--PULSE6 (software)| Software adjacent-bit AND pairs| `StepOutputs::pulses[0..5]`          |
| Pulses stages 1--7       | Pulses expander AND gates      | `StepOutputs::pulses_mk2.stages`; register bits 0--6 masked by sampled clock |
| Pulses 1&2, 2&4, 4&7, 1&2&4&7 | Pulses expander AND gates | `StepOutputs::pulses_mk2` conjunction fields |
| Volts OUT               | Five weighted inputs/summing network | `StepOutputs::volts`; configured weight model and normalized software value with no measured-voltage claim |
| GATE1--GATE8 (software)  | Individual low-byte bit values       | `StepOutputs::gates[0..7]`           |
| 1/2 clock out (VCV)      | Not on hardware; VCV addition | `StepOutputs::div2`                  |
| 1/4 clock out (VCV)      | Not on hardware; VCV addition | `StepOutputs::div4`                  |

## Features

| Feature   | Default | Description |
|-----------|---------|-------------|
| `midi-io` | no      | Enables `MidiTuringMachine` wrapper backed by `midir` for real MIDI port I/O. |
| `serde`   | —       | Not provided: the earlier advertised feature had no serialization implementation and was withdrawn. |

## License

MIT OR Apache-2.0
