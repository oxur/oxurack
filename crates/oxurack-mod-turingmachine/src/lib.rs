//! Seeded software model of the Turing Machine Mk2's documented digital path.
//!
//! Canonical `q` is the probability of inverting the tapped feedback bit;
//! legacy `write_probability` / [`WriteKnob`] APIs retain the older `p` view.
//! The low-byte DAC readout and newest-bit clocked gate follow the analyzed
//! circuit. `LengthSelector`, the moving-window DAC helpers, adjacent-pair
//! pulses, dividers, secondary quantizer and reset are software facilities.
//! [`PulsesOutputs`] models the documented seven clock-masked stages and four
//! AND combinations. [`StepOutputs::volts`] is a normalized weighted software
//! readout, not a measured analog voltage; [`StepOutputs::volts_note`] applies
//! the main quantizer to that value.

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
