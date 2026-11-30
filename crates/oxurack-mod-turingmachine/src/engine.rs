//! Top-level Turing Machine engine.
//!
//! [`TuringMachine`] wires together the shift register, write knob, length
//! selector, quantizers, and clock dividers into a single step-driven
//! sequencer.  Each call to [`tick`](TuringMachine::tick) advances the
//! internal state by one clock pulse and returns a [`StepOutputs`] snapshot
//! of every output.

use std::fmt;
use std::num::{NonZeroU32, NonZeroUsize};
use std::ops::RangeInclusive;

use crate::ValidationError;
use crate::clock::ClockDivider;
use crate::length::LengthSelector;
use crate::outputs::{PulsesOutputs, StepOutputs};
use crate::quantizer::{Quantizer, Scale};
use crate::replay_rng::ReplayRng;
use crate::shift_register::ShiftRegister;

/// A complete MIDI Turing Machine engine.
///
/// Combines a 16-bit shift register, write-probability knob, loop-length
/// selector, two quantizers (main and scale output), and two clock dividers
/// into a single step-driven sequencer.
#[derive(Debug)]
pub struct TuringMachine {
    register: ShiftRegister,
    inversion_probability: f32,
    write_mode: WriteMode,
    length_position: usize,
    quantizer: Quantizer,
    scale_quantizer: Quantizer,
    div2: ClockDivider,
    div4: ClockDivider,
    rng: ReplayRng,
    step_count: u64,
    last_noise_cc: u8,
    last_div2: bool,
    last_div4: bool,
    musical_valid: bool,
    volts_weights: [f32; 5],
}

/// Clocked write intervention. Forced modes replace the incoming bit only.
///
/// The default `Normal` mode uses inversion probability `q`, where a draw below
/// `q` inverts the feedback bit. This is not the historical keep/resample law.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WriteMode {
    #[default]
    Normal,
    ForceZero,
    ForceOne,
}

impl TuringMachine {
    /// Creates a new `TuringMachine` with default settings.
    ///
    /// Defaults:
    /// - Length: 16
    /// - Inversion probability `q`: 0.5 (the lossy legacy write-probability
    ///   getter therefore reports `p = 0.0`)
    /// - Scale: chromatic
    /// - Root: C (0)
    /// - Note range: 36..=84 (C2–C6)
    /// - RNG seeded from the operating system
    #[must_use]
    pub fn new() -> Self {
        Self::with_seed(rand::random())
    }

    /// Creates a new `TuringMachine` with a deterministic seed.
    ///
    /// Two engines built with the same seed will produce identical output
    /// sequences, making this constructor ideal for testing and
    /// reproducibility.
    #[must_use]
    pub fn with_seed(seed: u64) -> Self {
        Self::build(seed)
    }

    /// Shared constructor logic.
    fn build(seed: u64) -> Self {
        let mut rng = ReplayRng::from_seed(seed);
        let register = ShiftRegister::from_bits(rng.next_u64() as u16);
        Self {
            register,
            inversion_probability: 0.5,
            write_mode: WriteMode::Normal,
            length_position: 7,
            quantizer: Quantizer::new(Scale::chromatic(), 0),
            scale_quantizer: Quantizer::new(Scale::chromatic(), 0),
            div2: ClockDivider::new(NonZeroU32::new(2).unwrap()),
            div4: ClockDivider::new(NonZeroU32::new(4).unwrap()),
            rng,
            step_count: 0,
            last_noise_cc: 0,
            last_div2: false,
            last_div4: false,
            musical_valid: false,
            volts_weights: [1.0; 5],
        }
    }

    /// Advances the engine by one clock pulse and returns all outputs.
    ///
    /// Signal path:
    /// 1. Read the feedback bit from the position `length - 1` tap.
    /// 2. Draw one inversion decision and apply the configured write mode.
    /// 3. Clock the shift register with the resolved bit.
    /// 4. Read the DAC byte and derive note, velocity, gate, and auxiliary
    ///    outputs.
    /// 5. Tick the clock dividers.
    /// 6. Increment the step counter.
    pub fn tick(&mut self) -> StepOutputs {
        let outputs = self.step_inner(true);
        self.step_count += 1;
        outputs
    }

    /// Clears register, divider, and readout state without rewinding the RNG.
    ///
    /// Clears the shift register, resets both clock dividers, and zeroes
    /// the step counter and held readouts. Scale, root, inversion probability,
    /// write mode, and length settings are preserved. Reset consumes no random
    /// values; the next clock continues with the next pair in the RNG stream.
    pub fn reset(&mut self) {
        self.register.reset();
        self.div2.reset();
        self.div4.reset();
        self.step_count = 0;
        self.last_noise_cc = 0;
        self.last_div2 = false;
        self.last_div4 = false;
        self.musical_valid = false;
    }

    /// Advances the register by one step without ticking clock dividers
    /// or incrementing the step counter. It consumes the same two RNG draws
    /// as a clocked step.
    ///
    /// Useful for "preview" or manual-advance scenarios where the master
    /// clock should not progress.
    pub fn move_step(&mut self) -> StepOutputs {
        self.step_inner(false)
    }

    // -- Parameter setters ----------------------------------------------------

    /// Sets the legacy write probability `p`, mapping it to canonical
    /// inversion probability `q = (1 - clamp(p, 0, 1)) / 2`.
    ///
    /// Non-finite values are ignored and leave the prior probability intact.
    pub fn set_write(&mut self, probability: f32) {
        let _ = self.try_set_write(probability);
    }

    /// Sets the write probability after rejecting non-finite values.
    ///
    /// Finite values keep the legacy clamp to `[0.0, 1.0]`.
    ///
    /// # Errors
    /// Returns [`ValidationError::NonFiniteProbability`] without mutation.
    pub fn try_set_write(&mut self, probability: f32) -> Result<(), ValidationError> {
        if !probability.is_finite() {
            return Err(ValidationError::NonFiniteProbability {
                field: "probability",
            });
        }
        self.inversion_probability = (1.0 - probability.clamp(0.0, 1.0)) / 2.0;
        Ok(())
    }

    /// Adds an offset to the current write probability (result is clamped).
    ///
    /// A non-finite offset is ignored and leaves the prior probability intact.
    pub fn modulate_write(&mut self, offset: f32) {
        let _ = self.try_modulate_write(offset);
    }

    /// Applies a finite write-probability modulation offset.
    ///
    /// # Errors
    /// Returns [`ValidationError::NonFiniteProbability`] without mutation.
    pub fn try_modulate_write(&mut self, offset: f32) -> Result<(), ValidationError> {
        if !offset.is_finite() {
            return Err(ValidationError::NonFiniteProbability { field: "offset" });
        }
        if self.inversion_probability > 0.5 {
            return Err(ValidationError::LegacyModulationInInvertedRegime);
        }
        let old_p = 1.0 - 2.0 * self.inversion_probability;
        let new_p = (old_p + offset).clamp(0.0, 1.0);
        self.inversion_probability = (1.0 - new_p) / 2.0;
        Ok(())
    }

    /// Sets the canonical inversion probability q, clamping finite values to 0..=1.
    pub fn set_inversion_probability(&mut self, probability: f32) {
        let _ = self.try_set_inversion_probability(probability);
    }

    /// Checked canonical inversion-probability setter.
    pub fn try_set_inversion_probability(
        &mut self,
        probability: f32,
    ) -> Result<(), ValidationError> {
        if !probability.is_finite() {
            return Err(ValidationError::NonFiniteProbability {
                field: "inversion_probability",
            });
        }
        self.inversion_probability = probability.clamp(0.0, 1.0);
        Ok(())
    }

    /// Sets q to its current value plus a finite offset, clamped to 0..=1.
    pub fn modulate_inversion_probability(&mut self, offset: f32) {
        let _ = self.try_modulate_inversion_probability(offset);
    }

    /// Checked canonical q modulation.
    pub fn try_modulate_inversion_probability(
        &mut self,
        offset: f32,
    ) -> Result<(), ValidationError> {
        if !offset.is_finite() {
            return Err(ValidationError::NonFiniteProbability { field: "offset" });
        }
        self.inversion_probability = (self.inversion_probability + offset).clamp(0.0, 1.0);
        Ok(())
    }

    /// Returns the canonical inversion probability.
    #[must_use]
    pub fn inversion_probability(&self) -> f32 {
        self.inversion_probability
    }

    /// Selects the incoming-bit intervention, applied after the inversion
    /// decision; forced modes still consume the decision draw.
    pub fn set_write_mode(&mut self, mode: WriteMode) {
        self.write_mode = mode;
    }

    /// Returns the configured incoming-bit intervention.
    #[must_use]
    pub fn write_mode(&self) -> WriteMode {
        self.write_mode
    }

    /// Sets a software selector position, clamping to the eight physical
    /// positions 0..=7. The older `LengthSelector` helper separately exposes
    /// a software-only length 10 value.
    pub fn set_length_position(&mut self, pos: usize) {
        self.length_position = pos.min(7);
    }

    /// Sets the loop length to the nearest physical Mk2 value.
    pub fn set_length(&mut self, len: usize) {
        self.length_position = LengthSelector::MK2_LENGTHS
            .iter()
            .enumerate()
            .min_by_key(|(_, candidate)| candidate.abs_diff(len))
            .map_or(7, |(position, _)| position);
    }

    /// Sets an exact physical Mk2 selector position.
    pub fn try_set_physical_length_position(&mut self, pos: usize) -> Result<(), ValidationError> {
        if pos >= 8 {
            return Err(ValidationError::InvalidPhysicalPosition { position: pos });
        }
        self.length_position = pos;
        Ok(())
    }

    /// Sets an exact physical Mk2 loop length.
    pub fn try_set_physical_length(&mut self, len: usize) -> Result<(), ValidationError> {
        let Some(position) = LengthSelector::MK2_LENGTHS
            .iter()
            .position(|&candidate| candidate == len)
        else {
            return Err(ValidationError::InvalidPhysicalLength { length: len });
        };
        self.length_position = position;
        Ok(())
    }

    /// Replaces the main quantizer's scale when the resulting configuration is playable.
    ///
    /// An invalid scale is ignored and leaves the current configuration intact.
    pub fn set_scale(&mut self, scale: Scale) {
        let _ = self.try_set_scale(scale);
    }

    /// Replaces the main scale if its current root and range remain playable.
    ///
    /// # Errors
    /// Returns a validation error without changing the quantizer.
    pub fn try_set_scale(&mut self, scale: Scale) -> Result<(), ValidationError> {
        self.quantizer.try_set_scale(scale)
    }

    /// Sets the main quantizer's root note (0 = C, …, 11 = B), clamped to
    /// 0–11. An update that leaves no scale note in the current range is ignored.
    pub fn set_root(&mut self, root: u8) {
        let _ = self.try_set_root(root);
    }

    /// Sets the main quantizer root, retaining 0–11 clamping.
    ///
    /// # Errors
    /// Returns a validation error without changing the quantizer.
    pub fn try_set_root(&mut self, root: u8) -> Result<(), ValidationError> {
        self.quantizer.try_set_root(root)
    }

    /// Sets the main quantizer's MIDI note output range when it is valid and playable.
    ///
    /// An invalid range is ignored and leaves the current configuration intact.
    pub fn set_note_range(&mut self, range: RangeInclusive<u8>) {
        let _ = self.try_set_note_range(range);
    }

    /// Sets the main quantizer's inclusive MIDI range.
    ///
    /// # Errors
    /// Returns a validation error without changing the quantizer.
    pub fn try_set_note_range(&mut self, range: RangeInclusive<u8>) -> Result<(), ValidationError> {
        self.quantizer.try_set_range(range)
    }

    /// Atomically replaces the main scale, root, and MIDI note range.
    ///
    /// # Errors
    /// Returns a validation error without changing the current quantizer.
    pub fn try_set_quantization(
        &mut self,
        scale: Scale,
        root: u8,
        range: RangeInclusive<u8>,
    ) -> Result<(), ValidationError> {
        self.quantizer.try_configure(scale, root, range)
    }

    /// Replaces the scale-output quantizer's scale when the resulting configuration is playable.
    ///
    /// An invalid scale is ignored and leaves the current configuration intact.
    pub fn set_scale_output_scale(&mut self, scale: Scale) {
        let _ = self.try_set_scale_output_scale(scale);
    }

    /// Replaces the secondary scale while preserving a playable configuration.
    ///
    /// # Errors
    /// Returns a validation error without mutation.
    pub fn try_set_scale_output_scale(&mut self, scale: Scale) -> Result<(), ValidationError> {
        self.scale_quantizer.try_set_scale(scale)
    }

    /// Sets the scale-output quantizer's root note (0 = C, …, 11 = B), clamped
    /// to 0–11. An update that leaves no scale note in its range is ignored.
    pub fn set_scale_output_root(&mut self, root: u8) {
        let _ = self.try_set_scale_output_root(root);
    }

    /// Sets the secondary root, retaining 0–11 clamping.
    ///
    /// # Errors
    /// Returns a validation error without mutation.
    pub fn try_set_scale_output_root(&mut self, root: u8) -> Result<(), ValidationError> {
        self.scale_quantizer.try_set_root(root)
    }

    // -- Inspection -----------------------------------------------------------

    /// Returns the raw 16-bit shift-register contents.
    #[must_use]
    pub fn register_bits(&self) -> u16 {
        self.register.bits()
    }

    /// Returns the currently active loop length.
    #[must_use]
    pub fn current_length(&self) -> usize {
        LengthSelector::MK2_LENGTHS[self.length_position]
    }

    /// Returns the current physical loop selector position (0..=7).
    #[must_use]
    pub fn length_position(&self) -> usize {
        self.length_position
    }

    /// Returns the main quantizer's active scale.
    #[must_use]
    pub fn scale(&self) -> &Scale {
        self.quantizer.scale()
    }

    /// Returns the main quantizer's active root note.
    #[must_use]
    pub fn root(&self) -> u8 {
        self.quantizer.root()
    }

    /// Returns the main quantizer's MIDI note range.
    #[must_use]
    pub fn note_range(&self) -> RangeInclusive<u8> {
        self.quantizer.range()
    }

    /// Returns the scale-output quantizer's active scale.
    #[must_use]
    pub fn scale_output_scale(&self) -> &Scale {
        self.scale_quantizer.scale()
    }

    /// Returns the scale-output quantizer's active root note.
    #[must_use]
    pub fn scale_output_root(&self) -> u8 {
        self.scale_quantizer.root()
    }

    /// Returns the current write-knob probability.
    #[must_use]
    pub fn write_probability(&self) -> f32 {
        (1.0 - 2.0 * self.inversion_probability).max(0.0)
    }

    /// Returns a nonadvancing snapshot of current state and the supplied clock level.
    #[must_use]
    pub fn read_outputs(&self, clock_high: bool) -> StepOutputs {
        self.outputs(clock_high)
    }

    /// Returns the five configured stage weights used by the software Volts
    /// readout.
    #[must_use]
    pub const fn volts_weights(&self) -> [f32; 5] {
        self.volts_weights
    }

    /// Replaces all five Volts weights after validating the complete candidate.
    ///
    /// Validation proceeds in ascending index order and leaves the previous
    /// weights unchanged on failure.
    pub fn try_set_volts_weights(&mut self, weights: [f32; 5]) -> Result<(), ValidationError> {
        validate_volts_weights(&weights)?;
        self.volts_weights = weights;
        Ok(())
    }

    /// Sets one Volts weight. Indices are checked before the supplied value.
    pub fn try_set_volts_weight(
        &mut self,
        index: usize,
        weight: f32,
    ) -> Result<(), ValidationError> {
        if index >= self.volts_weights.len() {
            return Err(ValidationError::InvalidVoltsWeightIndex { index });
        }
        validate_volts_weight(index, weight)?;
        self.volts_weights[index] = weight;
        Ok(())
    }

    /// Returns the number of ticks processed since creation or the last
    /// reset.
    #[must_use]
    pub fn step_count(&self) -> u64 {
        self.step_count
    }

    // -- Private helpers ------------------------------------------------------

    /// Core step logic shared by [`tick`] and [`move_step`].
    ///
    /// When `advance_clock` is `true` the clock dividers are ticked;
    /// otherwise their outputs are reported as `false`.
    fn step_inner(&mut self, advance_clock: bool) -> StepOutputs {
        let len = NonZeroUsize::new(self.current_length()).expect("physical lengths are nonzero");
        let fb = self.register.feedback_bit(len);
        let decision = self.rng.next_u64();
        let noise = self.rng.next_u64();
        let threshold = (self.inversion_probability as f64 * 16_777_216.0).floor() as u32;
        let flip = (decision >> 40) < u64::from(threshold);
        let mut new_bit = fb ^ flip;
        new_bit = match self.write_mode {
            WriteMode::Normal => new_bit,
            WriteMode::ForceZero => false,
            WriteMode::ForceOne => true,
        };
        self.register.clock(new_bit);
        self.last_noise_cc = (noise >> 57) as u8;
        self.musical_valid = true;

        // Per-bit gate outputs (low 8 bits of the register).
        let bit = |pos: usize| -> bool { (self.register.bits() >> pos) & 1 == 1 };

        let mut gates = [false; 8];
        for (n, gate) in gates.iter_mut().enumerate() {
            *gate = bit(n);
        }

        // AND-gate pulse outputs: pulse[n] = bit(n) && bit(n+1).
        let mut pulses = [false; 6];
        for (n, pulse) in pulses.iter_mut().enumerate() {
            *pulse = bit(n) && bit(n + 1);
        }

        if advance_clock {
            self.last_div2 = self.div2.tick();
            self.last_div4 = self.div4.tick();
        } else {
            self.last_div2 = false;
            self.last_div4 = false;
        }
        self.outputs(true)
    }

    fn outputs(&self, clock_high: bool) -> StepOutputs {
        let dac = self.register.fixed_dac_byte();
        let bit = |pos: usize| -> bool { (self.register.bits() >> pos) & 1 == 1 };
        let gates = std::array::from_fn(&bit);
        let pulses = std::array::from_fn(|n| bit(n) && bit(n + 1));
        let active = std::array::from_fn(|index| clock_high && bit(index));
        let pulse_1_2 = active[0] && active[1];
        let pulse_2_4 = active[1] && active[3];
        let pulse_4_7 = active[3] && active[6];
        let pulse_1_2_4_7 = pulse_1_2 && active[3] && active[6];
        let mut volts_sum = 0.0_f32;
        for (index, weight) in self.volts_weights.iter().enumerate() {
            if bit(index) {
                volts_sum += *weight;
            }
        }
        let volts = volts_sum / 5.0;
        StepOutputs {
            note: self
                .musical_valid
                .then(|| self.quantizer.note_from_dac(dac)),
            velocity: self
                .musical_valid
                .then(|| self.quantizer.velocity_from_dac(dac)),
            gate: self.register.main_pulse(clock_high),
            scale_note: self
                .musical_valid
                .then(|| self.scale_quantizer.note_from_dac(dac)),
            pulses,
            gates,
            div2: self.last_div2,
            div4: self.last_div4,
            noise_cc: self.last_noise_cc,
            register_bits: self.register.bits(),
            length: self.current_length(),
            write_probability: self.write_probability(),
            dac_byte: dac,
            main_cv: f32::from(dac) / 255.0,
            inversion_probability: self.inversion_probability,
            pulses_mk2: PulsesOutputs {
                stages: active,
                and_1_2: pulse_1_2,
                and_2_4: pulse_2_4,
                and_4_7: pulse_4_7,
                and_1_2_4_7: pulse_1_2_4_7,
            },
            volts,
            volts_note: self
                .musical_valid
                .then(|| self.quantizer.note_from_dac((volts * 255.0).round() as u8)),
        }
    }
}

pub(crate) fn validate_volts_weights(weights: &[f32; 5]) -> Result<(), ValidationError> {
    for (index, weight) in weights.iter().copied().enumerate() {
        validate_volts_weight(index, weight)?;
    }
    Ok(())
}

fn validate_volts_weight(index: usize, weight: f32) -> Result<(), ValidationError> {
    if !weight.is_finite() {
        return Err(ValidationError::NonFiniteVoltsWeight { index });
    }
    if !(0.0..=1.0).contains(&weight) {
        return Err(ValidationError::VoltsWeightOutOfRange { index });
    }
    Ok(())
}

impl Default for TuringMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for TuringMachine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let len = self.current_length();
        let bools = self.register.to_bools();
        let split = 16 - len;
        for (i, &b) in bools.iter().enumerate() {
            if i == split {
                f.write_str("[")?;
            }
            f.write_str(if b { "1" } else { "0" })?;
        }
        f.write_str("]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn deterministic_with_seed() {
        let mut a = TuringMachine::with_seed(42);
        let mut b = TuringMachine::with_seed(42);

        let outputs_a: Vec<StepOutputs> = (0..32).map(|_| a.tick()).collect();
        let outputs_b: Vec<StepOutputs> = (0..32).map(|_| b.tick()).collect();

        assert_eq!(outputs_a, outputs_b);
    }

    #[test]
    fn locked_loop_repeats() {
        let mut tm = TuringMachine::with_seed(99);
        tm.set_write(1.0);
        tm.set_length(8);

        let outputs: Vec<StepOutputs> = (0..16).map(|_| tm.tick()).collect();

        // After `length` ticks the loop window has fully cycled.  Ticks
        // (length+1) through (2*length) should reproduce ticks 1 through
        // length.  We compare notes because clock-divider state differs.
        for i in 0..8 {
            assert_eq!(
                outputs[i].note,
                outputs[i + 8].note,
                "note mismatch at step {i}"
            );
            assert_eq!(
                outputs[i].velocity,
                outputs[i + 8].velocity,
                "velocity mismatch at step {i}"
            );
            assert_eq!(
                outputs[i].gate,
                outputs[i + 8].gate,
                "gate mismatch at step {i}"
            );
        }
    }

    #[test]
    fn fully_random_no_repeat() {
        let mut tm = TuringMachine::with_seed(7);
        tm.set_write(0.0);

        let outputs: Vec<StepOutputs> = (0..64).map(|_| tm.tick()).collect();
        let first_note = outputs[0].note;
        let all_same = outputs.iter().all(|o| o.note == first_note);

        assert!(
            !all_same,
            "at write=0.0, 64 ticks should not all produce the same note"
        );
    }

    #[test]
    fn reset_zeroes_register() {
        let mut tm = TuringMachine::with_seed(42);
        for _ in 0..10 {
            tm.tick();
        }
        tm.reset();
        assert_eq!(tm.register_bits(), 0);
    }

    #[test]
    fn display_shows_brackets() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_length(8);

        let display = tm.to_string();

        assert!(display.contains('['), "display should contain '['");
        assert!(display.contains(']'), "display should contain ']'");
        assert_eq!(display.len(), 18, "display should be 18 chars: {display}");

        // Exactly 8 characters between the brackets.
        let open = display.find('[').unwrap();
        let close = display.find(']').unwrap();
        let between = close - open - 1;
        assert_eq!(
            between, 8,
            "expected 8 chars between brackets, got {between}: {display}"
        );
    }

    #[test]
    fn step_count_increments() {
        let mut tm = TuringMachine::with_seed(42);
        assert_eq!(tm.step_count(), 0);
        tm.tick();
        assert_eq!(tm.step_count(), 1);
    }

    #[test]
    fn pulses_are_and_of_adjacent_bits() {
        let mut tm = TuringMachine::with_seed(42);
        let outputs = tm.tick();

        for n in 0..6 {
            assert_eq!(
                outputs.pulses[n],
                outputs.gates[n] && outputs.gates[n + 1],
                "pulse[{n}] should equal gate[{n}] && gate[{}]",
                n + 1
            );
        }
    }

    // -- move_step tests ------------------------------------------------------

    #[test]
    fn test_move_step_advances_register() {
        let mut tm = TuringMachine::with_seed(42);
        let bits_before = tm.register_bits();

        let outputs = tm.move_step();

        // The register should have shifted.
        assert_ne!(
            tm.register_bits(),
            bits_before,
            "move_step should advance the shift register"
        );
        // step_count must NOT increment.
        assert_eq!(
            tm.step_count(),
            0,
            "move_step should not increment step_count"
        );
        // Clock dividers must not fire.
        assert!(!outputs.div2, "move_step should not tick div2");
        assert!(!outputs.div4, "move_step should not tick div4");
    }

    #[test]
    fn test_move_step_vs_tick() {
        let mut tm_move = TuringMachine::with_seed(42);
        let mut tm_tick = TuringMachine::with_seed(42);

        let out_move = tm_move.move_step();
        let out_tick = tm_tick.tick();

        // Notes and register state should be identical — same seed, same
        // register mutation path.
        assert_eq!(out_move.note, out_tick.note);
        assert_eq!(out_move.register_bits, out_tick.register_bits);

        // Clock divider outputs differ: move_step always reports false,
        // tick reports the actual divider state.
        assert!(!out_move.div2);
        assert!(!out_move.div4);
        // After one tick, div2 is false (fires on tick 2), div4 is false.
        // But the key difference is that move_step skips divider advancement
        // entirely, so after a second call the states diverge.
        let _out_move2 = tm_move.move_step();
        let out_tick2 = tm_tick.tick();
        assert!(out_tick2.div2, "tick should fire div2 on the second tick");
        assert!(!out_move.div2, "move_step should never fire div2");
    }

    // -- set_length_position test --------------------------------------------

    #[test]
    fn test_set_length_position() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_length_position(3);

        // Position 3 in VALID_LENGTHS = [2, 3, 4, 5, 6, 8, 10, 12, 16]
        // corresponds to length 5.
        assert_eq!(
            tm.current_length(),
            5,
            "set_length_position(3) should select length 5"
        );
    }

    #[test]
    fn test_configuration_getters_cover_both_quantizers() {
        let main_scale = Scale::new(vec![0, 2, 5, 7, 9], "Main Getter Scale");
        let output_scale = Scale::new(vec![0, 3, 6, 8, 10], "Output Getter Scale");
        let mut tm = TuringMachine::with_seed(42);
        tm.set_length(12);
        assert_eq!(tm.current_length(), 12);
        tm.set_length_position(3);
        tm.set_scale(main_scale.clone());
        tm.set_root(7);
        tm.set_note_range(41..=73);
        tm.set_scale_output_scale(output_scale.clone());
        tm.set_scale_output_root(5);

        assert_eq!(tm.length_position(), 3);
        assert_eq!(tm.current_length(), 5);
        assert_eq!(tm.scale(), &main_scale);
        assert_eq!(tm.root(), 7);
        assert_eq!(tm.note_range(), 41..=73);
        assert_eq!(tm.scale_output_scale(), &output_scale);
        assert_eq!(tm.scale_output_root(), 5);
        tm.set_length(16);
        assert_eq!(tm.length_position(), 7);
        assert_eq!(tm.current_length(), 16);
    }

    // -- modulate_write test -------------------------------------------------

    #[test]
    fn test_modulate_write() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_write(0.5);
        assert!((tm.inversion_probability() - 0.25).abs() < f32::EPSILON);
        assert!((tm.write_probability() - 0.5).abs() < f32::EPSILON);

        tm.modulate_write(0.2);
        assert!(
            (tm.write_probability() - 0.7).abs() < f32::EPSILON,
            "write probability should be 0.7 after modulating +0.2, got {}",
            tm.write_probability()
        );
    }

    // -- new() (unseeded) test -----------------------------------------------

    #[test]
    fn test_new_produces_output() {
        let mut tm = TuringMachine::new();
        let outputs = tm.tick();

        // We cannot predict exact values but can verify the structural
        // invariants hold.
        assert!(outputs.note.is_some(), "note should be Some");
        assert!(outputs.velocity.is_some(), "velocity should be Some");
        assert!(outputs.note.unwrap() <= 127, "MIDI note must be in range");
        assert!(outputs.velocity.unwrap() >= 1, "velocity must be >= 1");
        assert!(outputs.velocity.unwrap() <= 127, "velocity must be <= 127");
        assert_eq!(outputs.length, 16, "default length should be 16");
    }

    #[test]
    fn frozen_seed42_draw_schedule_and_raw_readouts_match_literal_vectors() {
        let expected_half = [
            (0xd13f, 0x3f, true, 0x7d),
            (0xa27f, 0x7f, true, 0x65),
            (0x44ff, 0xff, true, 0x10),
            (0x89fe, 0xfe, false, 0x1a),
        ];
        let mut half = TuringMachine::with_seed(42);
        half.set_inversion_probability(0.5);
        assert_eq!(half.register_bits(), 0x689f);
        for (word, dac, newest, noise) in expected_half {
            let output = half.tick();
            assert_eq!(output.register_bits, word);
            assert_eq!(output.dac_byte, dac);
            assert_eq!(output.gate, newest);
            assert_eq!(output.noise_cc, noise);
            assert_eq!(output.main_cv, f32::from(dac) / 255.0);
        }

        let expected_zero = [
            (0xd13e, 0x3e, false, 0x7d),
            (0xa27d, 0x7d, true, 0x65),
            (0x44fb, 0xfb, true, 0x10),
            (0x89f6, 0xf6, false, 0x1a),
        ];
        let mut zero = TuringMachine::with_seed(42);
        zero.set_inversion_probability(0.0);
        for (word, dac, newest, noise) in expected_zero {
            let output = zero.tick();
            assert_eq!(output.register_bits, word);
            assert_eq!(output.dac_byte, dac);
            assert_eq!(output.gate, newest);
            assert_eq!(output.noise_cc, noise);
        }
    }

    #[test]
    fn all_byte_raw_reads_have_newest_bit_gate_and_do_not_advance_state() {
        for byte in 0_u16..=255 {
            let mut machine = TuringMachine::with_seed(7);
            machine.reset();
            machine.set_length_position(7);
            for bit in (0..8).rev() {
                machine.set_write_mode(if byte & (1 << bit) == 0 {
                    WriteMode::ForceZero
                } else {
                    WriteMode::ForceOne
                });
                machine.tick();
            }
            let word = machine.register_bits();
            assert_eq!(
                (word & 0xff) as u8,
                byte as u8,
                "constructed byte {byte:02x}"
            );
            let high = machine.read_outputs(true);
            let low = machine.read_outputs(false);
            assert_eq!(high.register_bits, word);
            assert_eq!(low.register_bits, word);
            assert_eq!(high.dac_byte, byte as u8);
            assert_eq!(low.dac_byte, byte as u8);
            assert_eq!(high.gate, byte & 1 != 0);
            assert!(!low.gate);
            assert_eq!(high.noise_cc, low.noise_cc);
            assert_eq!(high.div2, low.div2);
            assert_eq!(high.div4, low.div4);
            assert_eq!(machine.register_bits(), word);
        }
    }

    #[test]
    fn canonical_endpoints_recur_for_every_physical_length_and_force_modes_clock() {
        const LENGTHS: [usize; 8] = [2, 3, 4, 5, 6, 8, 12, 16];
        for length in LENGTHS {
            for (q, period) in [(0.0_f32, length), (1.0_f32, 2 * length)] {
                let mut engine = TuringMachine::with_seed(0x42);
                engine.try_set_physical_length(length).unwrap();
                engine.try_set_inversion_probability(q).unwrap();
                let mut word = engine.register_bits();
                let mut states = Vec::new();
                for step in 0..(16 + 2 * length + 1) {
                    let feedback = ((word >> (length - 1)) & 1) != 0;
                    let incoming = feedback ^ (q == 1.0);
                    word = (word << 1) | u16::from(incoming);
                    let actual = engine.tick();
                    assert_eq!(actual.register_bits, word, "q={q} L={length} step={step}");
                    assert_eq!(actual.dac_byte, (word & 0xff) as u8);
                    states.push(word);
                }
                let warmed = 16;
                assert_eq!(states[warmed], states[warmed + period], "q={q} L={length}");
                if q == 1.0 {
                    assert_eq!(
                        states[warmed] ^ states[warmed + length],
                        u16::MAX,
                        "q=1 L={length}"
                    );
                }
            }
        }

        for (q, mode, forced) in [
            (0.0, WriteMode::ForceZero, false),
            (0.0, WriteMode::ForceOne, true),
            (1.0, WriteMode::ForceZero, false),
            (1.0, WriteMode::ForceOne, true),
        ] {
            let mut engine = TuringMachine::with_seed(42);
            let mut draw_reference = TuringMachine::with_seed(42);
            engine.set_inversion_probability(q);
            draw_reference.set_inversion_probability(q);
            engine.set_write_mode(mode);
            for _ in 0..3 {
                let output = engine.tick();
                let draw_output = draw_reference.tick();
                assert_eq!(output.register_bits & 1 != 0, forced);
                assert_eq!(
                    output.noise_cc, draw_output.noise_cc,
                    "two draws q={q} mode={mode:?}"
                );
            }
            assert_eq!(engine.step_count(), 3);
        }

        let mut read_only = TuringMachine::with_seed(42);
        let mut untouched = TuringMachine::with_seed(42);
        let bits = read_only.register_bits();
        for clock in [false, true, false, true] {
            let output = read_only.read_outputs(clock);
            assert_eq!(output.register_bits, bits);
            assert_eq!(output.gate, clock && bits & 1 != 0);
        }
        assert_eq!(
            read_only.tick(),
            untouched.tick(),
            "read_outputs must not shift or draw"
        );
    }

    // -- Display edge cases --------------------------------------------------

    #[test]
    fn test_display_default_length() {
        let tm = TuringMachine::with_seed(42);
        let display = tm.to_string();

        // With default length 16, the bracket opens at position 0:
        // "[" + 16 bits + "]" = 18 chars total.
        assert_eq!(
            display.len(),
            18,
            "display with length 16 should be 18 chars: {display}"
        );
        assert!(display.starts_with('['), "should start with '[': {display}");
        assert!(display.ends_with(']'), "should end with ']': {display}");
    }

    #[test]
    fn test_display_short_length() {
        let mut tm = TuringMachine::with_seed(42);
        // Position 0 corresponds to length 2 (the shortest valid length).
        tm.set_length_position(0);

        let display = tm.to_string();

        // 14 non-loop bits + "[" + 2 loop bits + "]" = 18 chars.
        assert_eq!(
            display.len(),
            18,
            "display should always be 18 chars: {display}"
        );

        let open = display.find('[').unwrap();
        let close = display.find(']').unwrap();
        let between = close - open - 1;
        assert_eq!(
            between, 2,
            "expected 2 chars between brackets for length-2, got {between}: {display}"
        );
    }

    // -- Register-state edge cases -------------------------------------------

    #[test]
    fn test_all_ones_register() {
        // Lock the loop and tick enough times for the register to stabilize
        // into a repeating pattern, then verify the pulse-output invariant
        // against the actual register bits.
        let mut tm = TuringMachine::with_seed(0);
        tm.set_write(1.0);
        tm.set_length(16);

        for _ in 0..32 {
            tm.tick();
        }

        let outputs = tm.tick();
        let bits = outputs.register_bits;

        // Verify the AND-gate pulse relationship holds regardless of content.
        for (n, &pulse) in outputs.pulses.iter().enumerate() {
            let expected = ((bits >> n) & 1 == 1) && ((bits >> (n + 1)) & 1 == 1);
            assert_eq!(
                pulse,
                expected,
                "pulse[{n}] should be AND of bits {n} and {}",
                n + 1
            );
        }
    }

    #[test]
    fn physical_pulses_match_independent_clocked_truth_table_for_every_low_byte() {
        for byte in 0_u16..=255 {
            let mut machine = TuringMachine::with_seed(42);
            for position in (0..16).rev() {
                machine.set_write_mode(if (byte >> (position % 8)) & 1 == 1 {
                    WriteMode::ForceOne
                } else {
                    WriteMode::ForceZero
                });
                machine.tick();
            }
            assert_eq!(machine.register_bits() & 0xff, byte);
            for clock_high in [false, true] {
                let snapshot = machine.read_outputs(clock_high);
                let expected = |bit: u32| clock_high && (byte & (1 << bit)) != 0;
                assert_eq!(
                    snapshot.pulses_mk2.stages,
                    std::array::from_fn(|n| expected(n as u32))
                );
                assert_eq!(snapshot.pulses_mk2.and_1_2, expected(0) && expected(1));
                assert_eq!(snapshot.pulses_mk2.and_2_4, expected(1) && expected(3));
                assert_eq!(snapshot.pulses_mk2.and_4_7, expected(3) && expected(6));
                assert_eq!(
                    snapshot.pulses_mk2.and_1_2_4_7,
                    expected(0) && expected(1) && expected(3) && expected(6)
                );
                let old_pairs =
                    std::array::from_fn(|n| ((byte >> n) & 1 != 0) && ((byte >> (n + 1)) & 1 != 0));
                assert_eq!(snapshot.pulses, old_pairs, "legacy pairs for {byte:#04x}");
            }
        }
        for (byte, pulse_mask, old_mask, stage1) in [
            (0x01_u16, 0, 0, true),
            (0x0a, 0x02, 0, false),
            (0x03, 0x01, 0x01, true),
            (0x80, 0, 0, false),
        ] {
            let mut machine = TuringMachine::with_seed(42);
            for position in (0..16).rev() {
                machine.set_write_mode(if (byte >> (position % 8)) & 1 == 1 {
                    WriteMode::ForceOne
                } else {
                    WriteMode::ForceZero
                });
                machine.tick();
            }
            let snapshot = machine.read_outputs(true);
            let actual_mask = (snapshot.pulses_mk2.and_1_2 as u16)
                | ((snapshot.pulses_mk2.and_2_4 as u16) << 1)
                | ((snapshot.pulses_mk2.and_4_7 as u16) << 2)
                | ((snapshot.pulses_mk2.and_1_2_4_7 as u16) << 3);
            assert_eq!(actual_mask, pulse_mask, "negative control {byte:#04x}");
            assert_eq!(snapshot.pulses_mk2.stages[0], stage1);
            assert_eq!(snapshot.pulses[0] as u16, old_mask);
        }
    }

    #[test]
    fn volts_weights_are_checked_atomic_and_downstream_of_the_original_engine() {
        let mut subject = TuringMachine::with_seed(42);
        let mut control = TuringMachine::with_seed(42);
        assert_eq!(subject.volts_weights(), [1.0; 5]);
        subject.set_write_mode(WriteMode::ForceZero);
        control.set_write_mode(WriteMode::ForceZero);
        for _ in 0..16 {
            subject.tick();
            control.tick();
        }
        // Construct a raw word with active stages 1, 2, 3, and 5.
        subject.set_write_mode(WriteMode::ForceOne);
        control.set_write_mode(WriteMode::ForceOne);
        for bit in [1, 0, 1, 1, 1] {
            subject.set_write_mode(if bit == 1 {
                WriteMode::ForceOne
            } else {
                WriteMode::ForceZero
            });
            control.set_write_mode(if bit == 1 {
                WriteMode::ForceOne
            } else {
                WriteMode::ForceZero
            });
            subject.tick();
            control.tick();
        }
        subject
            .try_set_volts_weights([1.0, 0.5, 0.25, 0.75, 0.0])
            .unwrap();
        let read = subject.read_outputs(false);
        assert_eq!(read.volts.to_bits(), 0x3eb33333);
        assert_eq!(read.note, control.read_outputs(false).note);
        assert_eq!(read.pulses_mk2.stages, [false; 7]);
        assert_eq!(subject.register_bits(), control.register_bits());
        assert_eq!(read.noise_cc, control.read_outputs(false).noise_cc);

        let before = subject.volts_weights();
        assert!(matches!(
            subject.try_set_volts_weight(5, f32::NAN),
            Err(ValidationError::InvalidVoltsWeightIndex { index: 5 })
        ));
        assert!(matches!(
            subject.try_set_volts_weight(usize::MAX, f32::NAN),
            Err(ValidationError::InvalidVoltsWeightIndex { index: usize::MAX })
        ));
        for (index, value, expected) in [
            (
                0,
                f32::NAN,
                ValidationError::NonFiniteVoltsWeight { index: 0 },
            ),
            (
                2,
                f32::INFINITY,
                ValidationError::NonFiniteVoltsWeight { index: 2 },
            ),
            (
                4,
                -f32::EPSILON,
                ValidationError::VoltsWeightOutOfRange { index: 4 },
            ),
            (
                3,
                1.0 + f32::EPSILON,
                ValidationError::VoltsWeightOutOfRange { index: 3 },
            ),
        ] {
            assert_eq!(subject.try_set_volts_weight(index, value), Err(expected));
            assert_eq!(subject.volts_weights(), before);
        }
        assert!(matches!(
            subject.try_set_volts_weights([0.0, 0.0, 0.0, 0.0, f32::NAN]),
            Err(ValidationError::NonFiniteVoltsWeight { index: 4 })
        ));
        assert_eq!(subject.volts_weights(), before);
        // The failed edits consumed no RNG and changed no historical outputs.
        subject.try_set_volts_weights([1.0; 5]).unwrap();
        assert_eq!(subject.tick(), control.tick());
        subject.try_set_volts_weights([0.0; 5]).unwrap();
        assert_eq!(subject.read_outputs(true).volts, 0.0);
        assert_eq!(subject.read_outputs(true).volts_note, Some(36));
        subject.reset();
        assert_eq!(subject.volts_weights(), [0.0; 5]);
        assert_eq!(subject.read_outputs(true).volts, 0.0);
        assert_eq!(subject.read_outputs(true).volts_note, None);
    }

    #[test]
    fn volts_formula_uses_the_first_five_bits_and_fixed_divisor() {
        fn read_word(word: u8, weights: [f32; 5]) -> StepOutputs {
            let mut engine = TuringMachine::with_seed(42);
            engine.reset();
            engine
                .try_set_volts_weights(weights)
                .expect("valid weights");
            for bit in (0..8).rev() {
                engine.set_write_mode(if word & (1 << bit) == 0 {
                    WriteMode::ForceZero
                } else {
                    WriteMode::ForceOne
                });
                engine.tick();
            }
            engine.read_outputs(true)
        }

        let zero = read_word(0, [1.0; 5]);
        assert_eq!(zero.volts.to_bits(), 0x0000_0000);
        assert_eq!(zero.volts_note, Some(36));
        let full = read_word(0x1f, [1.0; 5]);
        assert_eq!(full.volts.to_bits(), 0x3f80_0000);
        assert_eq!(full.volts_note, Some(84));
        assert_eq!(
            read_word(0xff, [1.0; 5]).volts,
            1.0,
            "bits 5..7 are excluded"
        );
        let one_bit = read_word(1, [1.0; 5]);
        assert_eq!(one_bit.volts.to_bits(), 0x3e4c_cccd);
        assert_eq!(one_bit.volts_note, Some(46));
        assert_eq!(
            read_word(4, [0.0, 0.0, 1.0, 0.0, 0.0]).volts.to_bits(),
            0x3e4c_cccd
        );
        let weights = [1.0, 0.5, 0.25, 0.75, 0.0];
        let mixed_15 = read_word(0x15, weights); // bits 0, 2, 4
        assert_eq!(mixed_15.volts.to_bits(), 0x3e80_0000);
        assert_eq!(mixed_15.volts_note, Some(48));
        assert_eq!(read_word(0x0a, weights).volts.to_bits(), 0x3e80_0000); // bits 1, 3
        assert_eq!(read_word(0x01, [0.0; 5]).volts, 0.0);
        for bit in 0..5 {
            assert_eq!(read_word(1 << bit, [1.0; 5]).volts.to_bits(), 0x3e4c_cccd);
            let mut single_weight = [0.0; 5];
            single_weight[bit] = 1.0;
            assert_eq!(
                read_word(1 << bit, single_weight).volts.to_bits(),
                0x3e4c_cccd
            );
        }

        let mut zero_range_engine = TuringMachine::with_seed(42);
        zero_range_engine.try_set_note_range(0..=0).unwrap();
        zero_range_engine.try_set_volts_weights([0.0; 5]).unwrap();
        assert_eq!(zero_range_engine.read_outputs(false).volts_note, None);
        zero_range_engine.tick();
        let zero_range = zero_range_engine.read_outputs(true);
        assert_eq!(zero_range.volts, 0.0);
        assert_eq!(
            zero_range.volts_note,
            Some(0),
            "MIDI note zero remains a value"
        );
        let boundary = read_word(0x1f, [1.0; 5]);
        assert_eq!(boundary.volts_note, Some(84)); // round(1.0 * 255), then main quantizer
    }

    #[test]
    fn test_all_zeros_register() {
        let mut tm = TuringMachine::with_seed(42);
        tm.reset(); // register = 0x0000

        // With a zeroed register and write=1.0, feedback bit is 0, so
        // clocking preserves zeros.
        tm.set_write(1.0);
        let outputs = tm.tick();

        assert_eq!(
            outputs.register_bits & 0xFF,
            0,
            "lower 8 bits should be zero after reset with write=1.0 (feedback is 0)"
        );
        // All pulse outputs should be false (0 AND 0 = 0).
        for (n, &pulse) in outputs.pulses.iter().enumerate() {
            assert!(
                !pulse,
                "pulse[{n}] should be false when register is all zeros"
            );
        }
        // All gate outputs should be false.
        for (n, &gate) in outputs.gates.iter().enumerate() {
            assert!(
                !gate,
                "gate[{n}] should be false when register is all zeros"
            );
        }
    }

    // -- Default impl ---------------------------------------------------------

    #[test]
    fn test_default_impl() {
        let tm = TuringMachine::default();
        assert_eq!(tm.step_count(), 0);
        assert_eq!(tm.current_length(), 16);
        assert!((tm.write_probability() - 0.0).abs() < f32::EPSILON);
    }

    // -- set_scale / set_root / set_note_range --------------------------------

    #[test]
    fn test_set_scale_changes_output() {
        let mut tm_chromatic = TuringMachine::with_seed(42);
        let mut tm_penta = TuringMachine::with_seed(42);
        tm_penta.set_scale(Scale::pentatonic_major());

        // Collect notes from both engines with identical register state
        // but different scales.
        let notes_chromatic: Vec<Option<u8>> = (0..16).map(|_| tm_chromatic.tick().note).collect();
        let notes_penta: Vec<Option<u8>> = (0..16).map(|_| tm_penta.tick().note).collect();

        // The note sequences should differ because pentatonic quantizes
        // differently from chromatic.
        assert_ne!(
            notes_chromatic, notes_penta,
            "switching scale should change the note output"
        );
    }

    #[test]
    fn test_set_root_changes_output() {
        let mut tm_c = TuringMachine::with_seed(42);
        tm_c.set_scale(Scale::major());

        let mut tm_e = TuringMachine::with_seed(42);
        tm_e.set_scale(Scale::major());
        tm_e.set_root(4); // E major

        let notes_c: Vec<Option<u8>> = (0..16).map(|_| tm_c.tick().note).collect();
        let notes_e: Vec<Option<u8>> = (0..16).map(|_| tm_e.tick().note).collect();

        assert_ne!(
            notes_c, notes_e,
            "changing root should shift quantized notes"
        );
    }

    #[test]
    fn test_set_note_range() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_note_range(60..=72);

        for _ in 0..32 {
            let outputs = tm.tick();
            let note = outputs.note.unwrap();
            assert!(
                (60..=72).contains(&note),
                "note {note} should be within 60..=72"
            );
        }
    }

    // -- set_scale_output_scale / set_scale_output_root -----------------------

    #[test]
    fn test_set_scale_output_scale() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_scale_output_scale(Scale::blues());

        let outputs = tm.tick();
        assert!(
            outputs.scale_note.is_some(),
            "scale_note should be Some after setting scale output"
        );
    }

    #[test]
    fn test_set_scale_output_root() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_scale_output_root(7); // G

        let outputs = tm.tick();
        assert!(
            outputs.scale_note.is_some(),
            "scale_note should be Some after setting scale output root"
        );
    }

    #[test]
    fn test_scale_note_independent_of_main_note() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_scale(Scale::major());
        tm.set_scale_output_scale(Scale::pentatonic_minor());
        tm.set_write(1.0);

        // Collect both outputs and verify they can differ.
        let mut any_differ = false;
        for _ in 0..32 {
            let outputs = tm.tick();
            if outputs.note != outputs.scale_note {
                any_differ = true;
                break;
            }
        }
        assert!(
            any_differ,
            "main note and scale_note should differ when using different scales"
        );
    }

    // -- reset clears step_count and dividers ---------------------------------

    #[test]
    fn test_reset_clears_step_count() {
        let mut tm = TuringMachine::with_seed(42);
        for _ in 0..10 {
            tm.tick();
        }
        assert_eq!(tm.step_count(), 10);
        tm.reset();
        assert_eq!(tm.step_count(), 0, "step_count should be 0 after reset");
    }

    #[test]
    fn test_reset_clears_dividers() {
        let mut tm = TuringMachine::with_seed(42);
        // Tick once so div counters advance.
        tm.tick();
        tm.reset();

        // After reset, the next two ticks should behave as if starting
        // fresh: tick 1 = no div2, tick 2 = div2.
        let out1 = tm.tick();
        assert!(!out1.div2, "div2 should not fire on first tick after reset");
        let out2 = tm.tick();
        assert!(out2.div2, "div2 should fire on second tick after reset");
    }

    // -- outputs field coverage -----------------------------------------------

    #[test]
    fn test_noise_cc_range() {
        let mut tm = TuringMachine::with_seed(42);
        for _ in 0..100 {
            let outputs = tm.tick();
            assert!(
                outputs.noise_cc <= 127,
                "noise_cc must be <= 127, got {}",
                outputs.noise_cc
            );
        }
    }

    #[test]
    fn test_write_probability_in_outputs() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_write(0.75);
        let outputs = tm.tick();
        assert!(
            (outputs.write_probability - 0.75).abs() < f32::EPSILON,
            "outputs.write_probability should reflect set_write value, got {}",
            outputs.write_probability
        );
    }

    #[test]
    fn test_length_in_outputs() {
        let mut tm = TuringMachine::with_seed(42);
        tm.set_length(5);
        let outputs = tm.tick();
        assert_eq!(
            outputs.length, 5,
            "outputs.length should reflect set_length value"
        );
    }

    #[test]
    fn checked_probability_and_quantization_updates_are_atomic_and_do_not_advance_rng() {
        let mut subject = TuringMachine::with_seed(42);
        let mut control = TuringMachine::with_seed(42);
        subject.set_scale(Scale::chromatic());
        subject.set_note_range(61..=61);
        control.set_scale(Scale::chromatic());
        control.set_note_range(61..=61);
        let before_probability = subject.write_probability();
        let before_scale = subject.scale().clone();
        let before_root = subject.root();
        let before_range = subject.note_range();
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(subject.try_set_write(value).is_err());
            assert!(subject.try_modulate_write(value).is_err());
            assert_eq!(subject.write_probability(), before_probability);
            subject.set_write(value);
            subject.modulate_write(value);
            assert_eq!(subject.write_probability(), before_probability);
        }
        assert!(
            subject
                .try_set_note_range(RangeInclusive::new(72, 60))
                .is_err()
        );
        assert!(subject.try_set_scale(Scale::major()).is_err());
        assert!(
            subject
                .try_set_quantization(Scale::major(), 0, 61..=61)
                .is_err()
        );
        subject.set_note_range(RangeInclusive::new(72, 60));
        subject.set_note_range(61..=61);
        assert_eq!(subject.scale(), &before_scale);
        assert_eq!(subject.root(), before_root);
        assert_eq!(subject.note_range(), before_range);

        // No rejected operation consumed a random draw or advanced the engine.
        assert_eq!(subject.tick(), control.tick());
    }

    #[test]
    fn finite_probability_outliers_keep_the_historical_clamp() {
        let mut tm = TuringMachine::with_seed(42);
        tm.try_set_write(2.0).unwrap();
        assert_eq!(tm.write_probability(), 1.0);
        tm.try_set_write(-1.0).unwrap();
        assert_eq!(tm.write_probability(), 0.0);
        tm.try_set_write(0.5).unwrap();
        tm.try_modulate_write(0.25).unwrap();
        assert_eq!(tm.write_probability(), 0.75);
    }

    #[test]
    fn canonical_non_finite_and_legacy_inverted_regime_rejections_are_atomic() {
        let mut subject = TuringMachine::with_seed(42);
        let mut control = TuringMachine::with_seed(42);
        subject.set_inversion_probability(0.75);
        control.set_inversion_probability(0.75);
        for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let word = subject.register_bits();
            assert!(subject.try_set_inversion_probability(invalid).is_err());
            assert!(subject.try_modulate_inversion_probability(invalid).is_err());
            subject.set_inversion_probability(invalid);
            subject.modulate_inversion_probability(invalid);
            assert_eq!(subject.inversion_probability(), 0.75);
            assert_eq!(subject.register_bits(), word);
            assert_eq!(subject.tick(), control.tick());
        }
        assert!(matches!(
            subject.try_modulate_write(0.25),
            Err(ValidationError::LegacyModulationInInvertedRegime)
        ));
        subject.modulate_write(0.25);
        assert_eq!(subject.inversion_probability(), 0.75);
        assert_eq!(subject.tick(), control.tick());

        for (legacy_p, canonical_q) in [(0.0, 0.5), (0.25, 0.375), (1.0, 0.0)] {
            subject.set_write(legacy_p);
            assert_eq!(subject.inversion_probability(), canonical_q);
        }

        // Build words through the public clock/write-mode API. At q=1,
        // actual inversion differs from the superseded keep/resample law:
        // the independent old-law specimens produce words 0 and 5, while
        // this product must produce words 1 and 4.
        for (initial_word, expected, old_law_word) in [(0_u16, 1_u16, 0_u16), (2, 4, 5)] {
            let mut machine = TuringMachine::with_seed(42);
            machine.reset();
            machine.set_length(2);
            machine.set_write_mode(WriteMode::ForceOne);
            machine.tick();
            machine.set_write_mode(WriteMode::ForceZero);
            machine.tick();
            if initial_word == 0 {
                machine.reset();
            }
            assert_eq!(machine.register_bits(), initial_word);
            machine.set_write_mode(WriteMode::Normal);
            machine.set_inversion_probability(1.0);
            let actual = machine.tick().register_bits;
            let feedback = ((initial_word >> 1) & 1) != 0;
            let old_keep = false;
            let old_fresh = feedback;
            let old_incoming = if old_keep { feedback } else { old_fresh };
            let old_law = (initial_word << 1) | u16::from(old_incoming);
            assert_eq!(
                old_law, old_law_word,
                "old-law specimen for {initial_word:#06x}"
            );
            assert_eq!(actual, expected, "q=1 public tick for {initial_word:#06x}");
            assert_ne!(actual, old_law);
        }

        let mut switched = TuringMachine::with_seed(42);
        switched.reset();
        switched.set_length(2);
        switched.set_write_mode(WriteMode::ForceOne);
        switched.tick();
        switched.set_write_mode(WriteMode::ForceZero);
        switched.tick();
        assert_eq!(switched.register_bits(), 2);
        for (q, mode, expected) in [
            (0.0, WriteMode::Normal, 5),
            (1.0, WriteMode::Normal, 11),
            (0.0, WriteMode::Normal, 23),
            (1.0, WriteMode::ForceZero, 46),
            (0.0, WriteMode::ForceOne, 93),
            (0.0, WriteMode::Normal, 186),
        ] {
            let before = switched.register_bits();
            switched.set_inversion_probability(q);
            switched.set_write_mode(mode);
            assert_eq!(
                switched.register_bits(),
                before,
                "mode/q edit must not clock"
            );
            assert_eq!(switched.tick().register_bits, expected);
        }
    }

    #[test]
    fn seed42_q_one_and_forced_modes_keep_the_two_draw_noise_schedule() {
        let expected_q_one = [(0xd13f, 125), (0xa27e, 101), (0x44fc, 16), (0x89f9, 26)];
        let mut q_one = TuringMachine::with_seed(42);
        q_one.set_inversion_probability(1.0);
        for (word, noise) in expected_q_one {
            let output = q_one.tick();
            assert_eq!(output.register_bits, word);
            assert_eq!(output.noise_cc, noise);
        }

        let expected_force_one = [(0xd13f, 125), (0xa27f, 101), (0x44ff, 16), (0x89ff, 26)];
        let mut force_one = TuringMachine::with_seed(42);
        force_one.set_inversion_probability(0.0);
        force_one.set_write_mode(WriteMode::ForceOne);
        for (word, noise) in expected_force_one {
            let before = force_one.register_bits();
            let output = force_one.tick();
            assert_ne!(output.register_bits, before);
            assert_eq!(output.register_bits, word);
            assert_eq!(output.noise_cc, noise);
        }

        let expected_force_zero = [(0xd13e, 125), (0xa27c, 101), (0x44f8, 16), (0x89f0, 26)];
        let mut force_zero = TuringMachine::with_seed(42);
        force_zero.set_inversion_probability(1.0);
        force_zero.set_write_mode(WriteMode::ForceZero);
        for (word, noise) in expected_force_zero {
            let output = force_zero.tick();
            assert_eq!(output.register_bits, word);
            assert_eq!(output.noise_cc, noise);
        }
    }

    #[test]
    fn move_and_reset_consume_or_preserve_exact_rng_pairs() {
        let mut moved = TuringMachine::with_seed(42);
        let move_output = moved.move_step();
        assert_eq!(move_output.noise_cc, 125);
        assert!(!move_output.div2);
        assert!(!move_output.div4);
        let clock_output = moved.tick();
        assert_eq!(clock_output.noise_cc, 101);
        assert!(!clock_output.div4);
        assert!(!clock_output.div2);
        let next_clock = moved.tick();
        assert_eq!(next_clock.noise_cc, 16);
        assert!(next_clock.div2);

        let mut reset = TuringMachine::with_seed(42);
        assert_eq!(reset.tick().noise_cc, 125);
        reset.reset();
        assert_eq!(reset.register_bits(), 0);
        let after_reset = reset.tick();
        assert_eq!(after_reset.register_bits, 0);
        assert_eq!(after_reset.noise_cc, 101);
        assert!(!after_reset.div4);
        assert!(!after_reset.div2);
        let next_after_reset = reset.tick();
        assert_eq!(next_after_reset.noise_cc, 16);
        assert!(next_after_reset.div2);
    }
}
