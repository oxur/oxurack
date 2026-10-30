//! Seeded software model of the Turing Machine Mk2's documented digital path.
//!
//! Canonical `q` is the probability of inverting the tapped feedback bit;
//! legacy `write_probability` / [`WriteKnob`] APIs retain the older `p` view.
//! The low-byte DAC readout and clock-masked gate follow the documented digital
//! path. `LengthSelector`, adjacent-pair pulses, dividers, secondary quantizer,
//! and reset are software facilities. [`PulsesOutputs`] models seven sampled-
//! clock stages and four digital conjunctions. [`StepOutputs::volts`] is a
//! normalized weighted software readout, not a measured analog voltage.
//!
//! ```
//! use oxurack_mod_turingmachine::TuringMachine;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mut tm = TuringMachine::with_seed(42);
//! tm.try_set_physical_length(16)?;
//! tm.try_set_inversion_probability(0.5)?;
//! tm.try_set_volts_weights([1.0, 0.5, 0.25, 0.75, 0.0])?;
//! let out = tm.tick();
//! assert_eq!(out.register_bits, 0xd13f);
//! assert_eq!(out.dac_byte, 0x3f);
//! assert_eq!(out.noise_cc, 125);
//! assert_eq!(out.volts.to_bits(), 0x3f00_0000);
//! let held = tm.read_outputs(false);
//! assert!(!held.gate);
//! assert_eq!(held.register_bits, out.register_bits);
//! assert_eq!(held.noise_cc, out.noise_cc);
//! # Ok(())
//! # }
//! ```
//!
//! This crate does not implement `serde` serialization for its engine or
//! outputs. Rack configuration uses the umbrella application's typed Patch RON
//! format; a saved configuration is not a register, RNG, or phase checkpoint.

mod clock;
mod engine;
mod error;
mod length;
#[cfg(feature = "midi-io")]
mod midi_io;
mod outputs;
mod quantizer;
#[cfg(feature = "rack")]
mod rack;
mod replay_rng;
mod shift_register;
mod write_knob;

// Re-export the public API at crate root.
pub use clock::ClockDivider;
pub use engine::{TuringMachine, WriteMode};
#[cfg(feature = "midi-io")]
pub use error::Error;
pub use error::ValidationError;
pub use length::{LengthSelector, MK2_LENGTHS};
#[cfg(feature = "midi-io")]
pub use midi_io::{MidiSender, MidiTuringMachine};
pub use outputs::{PulsesOutputs, StepOutputs};
pub use quantizer::{Quantizer, Scale};
#[cfg(feature = "rack")]
pub use rack::TuringMachineModule;
pub use shift_register::ShiftRegister;
pub use write_knob::WriteKnob;
