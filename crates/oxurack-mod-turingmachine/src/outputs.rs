/// Snapshot of all outputs produced by a single step of the Turing Machine.
///
/// Each field corresponds to a physical or virtual output jack on the
/// module.  The struct is marked `#[non_exhaustive]` so that new outputs
/// can be added in future versions without a breaking change.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct StepOutputs {
    /// Quantized MIDI note number (0--127), including note 0.
    ///
    /// `None` means this sample has no note candidate. The DAC search is
    /// restricted to the configured range and active scale.
    pub note: Option<u8>,

    /// Velocity in the MIDI-safe range 1--127. An engine step supplies
    /// `Some` even when [`gate`](Self::gate) is false; `None` represents an
    /// absent value, such as the default snapshot. Zero is reserved for Note
    /// Off by MIDI receivers.
    pub velocity: Option<u8>,

    /// Pulse / gate output for the current step.
    pub gate: bool,

    /// Independently quantized MIDI note (may use a different scale).
    pub scale_note: Option<u8>,

    /// Six AND-gate outputs derived from register bits.
    pub pulses: [bool; 6],

    /// Per-bit gate outputs for the low eight bits of the register.
    pub gates: [bool; 8],

    /// Clock divided by 2.
    pub div2: bool,

    /// Clock divided by 4.
    pub div4: bool,

    /// Random continuous-controller value in the range 0--127.
    pub noise_cc: u8,

    /// Raw shift-register state.
    pub register_bits: u16,

    /// Currently active loop length.
    pub length: usize,

    /// Currently active write probability (0.0 = fully random, 1.0 = locked).
    pub write_probability: f32,

    /// Raw fixed Mk2 DAC byte (the low byte of the register).
    pub dac_byte: u8,

    /// Normalized main software readout, `dac_byte / 255.0`.
    pub main_cv: f32,

    /// Effective inversion probability for this snapshot.
    pub inversion_probability: f32,
}
