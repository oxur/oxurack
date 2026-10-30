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
mod shift_register;
mod write_knob;

// Re-export the public API at crate root.
pub use clock::ClockDivider;
pub use engine::TuringMachine;
#[cfg(feature = "midi-io")]
pub use error::Error;
pub use error::ValidationError;
pub use length::LengthSelector;
#[cfg(feature = "midi-io")]
pub use midi_io::{MidiSender, MidiTuringMachine};
pub use outputs::StepOutputs;
pub use quantizer::{Quantizer, Scale};
#[cfg(feature = "rack")]
pub use rack::TuringMachineModule;
pub use shift_register::ShiftRegister;
pub use write_knob::WriteKnob;
