//! Models two dual-four-bit CD4015 packages (16 bits total)
//! for a MIDI Turing Machine.
//!
//! Bit layout:
//! - Bit 0 is the **newest** (rightmost) position.
//! - Bit 15 is the **oldest** (leftmost) position.
//!
//! On each clock pulse the register shifts left by one position and
//! the incoming bit is inserted at position 0.

use std::num::NonZeroUsize;

use rand::{Rng, RngExt};

use crate::ValidationError;

/// A 16-bit shift register modelling two dual-four-bit CD4015 packages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShiftRegister {
    bits: u16,
}

impl ShiftRegister {
    /// Creates a new shift register with all bits cleared.
    #[must_use]
    pub fn new() -> Self {
        Self { bits: 0 }
    }

    pub(crate) fn from_bits(bits: u16) -> Self {
        Self { bits }
    }

    /// Creates a new shift register filled with random bits.
    #[must_use]
    pub fn new_random(rng: &mut impl Rng) -> Self {
        Self {
            bits: rng.random::<u16>(),
        }
    }

    /// Shifts the register left by one position and inserts `new_bit`
    /// at position 0.
    pub fn clock(&mut self, new_bit: bool) {
        self.bits = (self.bits << 1) | u16::from(new_bit);
    }

    /// Returns the feedback bit — the bit at position `length - 1`.
    ///
    /// An invalid tap greater than 16 returns `false`; use
    /// [`try_feedback_bit`](Self::try_feedback_bit) to receive the validation error.
    #[must_use]
    pub fn feedback_bit(&self, length: NonZeroUsize) -> bool {
        self.try_feedback_bit(length).unwrap_or(false)
    }

    /// Returns a feedback bit after checking the tap lies in the 16-bit register.
    ///
    /// # Errors
    /// Returns [`ValidationError::InvalidTap`] when `length` exceeds 16.
    pub fn try_feedback_bit(&self, length: NonZeroUsize) -> Result<bool, ValidationError> {
        validate_tap(length)?;
        Ok((self.bits >> (length.get() - 1)) & 1 == 1)
    }

    /// Returns the raw 16-bit contents of the register.
    #[must_use]
    pub fn bits(&self) -> u16 {
        self.bits
    }

    /// Returns the fixed Mk2 DAC byte from stages 1 through 8 (word low byte).
    #[must_use]
    pub fn fixed_dac_byte(&self) -> u8 {
        self.bits as u8
    }

    /// Returns the newest stage masked by the sampled clock level.
    #[must_use]
    pub fn main_pulse(&self, clock_high: bool) -> bool {
        clock_high && (self.bits & 1 != 0)
    }

    /// Returns the legacy moving-window byte helper.
    ///
    /// The DAC reads the top 8 bits of the active loop window, i.e.
    /// bits `[length-1, length-2, …, length-8]`.  When `length < 8`
    /// the lower bits come from below the loop window, matching the
    /// hardware behaviour.
    /// An invalid tap greater than 16 returns zero; use
    /// [`try_dac_byte`](Self::try_dac_byte) to receive the validation error.
    #[must_use]
    pub fn dac_byte(&self, length: NonZeroUsize) -> u8 {
        self.try_dac_byte(length).unwrap_or(0)
    }

    /// Returns the current DAC byte after checking the tap lies in the register.
    ///
    /// This helper is retained for compatibility. The faithful core readout is
    /// [`fixed_dac_byte`](Self::fixed_dac_byte), the low byte independent of
    /// loop length; this moving window is a software extension, not the Mk2 DAC.
    ///
    /// # Errors
    /// Returns [`ValidationError::InvalidTap`] when `length` exceeds 16.
    pub fn try_dac_byte(&self, length: NonZeroUsize) -> Result<u8, ValidationError> {
        validate_tap(length)?;
        Ok(((self.bits >> length.get().saturating_sub(8)) & 0xFF) as u8)
    }

    /// Returns the legacy moving-window MSB helper.
    ///
    /// This compatibility helper is not the Mk2 main pulse: the faithful
    /// readout is the newest register bit AND the sampled clock level.
    /// An invalid tap greater than 16 returns `false`; use
    /// [`try_pulse_bit`](Self::try_pulse_bit) to receive the validation error.
    #[must_use]
    pub fn pulse_bit(&self, length: NonZeroUsize) -> bool {
        self.try_pulse_bit(length).unwrap_or(false)
    }

    /// Returns the pulse bit after checking the tap lies in the register.
    ///
    /// # Errors
    /// Returns [`ValidationError::InvalidTap`] when `length` exceeds 16.
    pub fn try_pulse_bit(&self, length: NonZeroUsize) -> Result<bool, ValidationError> {
        Ok((self.try_dac_byte(length)? >> 7) & 1 == 1)
    }

    /// Converts the register to an array of bools.
    ///
    /// Index 0 corresponds to bit 15 (oldest / leftmost) and index 15
    /// corresponds to bit 0 (newest / rightmost).
    #[must_use]
    pub fn to_bools(&self) -> [bool; 16] {
        let mut out = [false; 16];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = (self.bits >> (15 - i)) & 1 == 1;
        }
        out
    }

    /// Clears all bits to zero.
    pub fn reset(&mut self) {
        self.bits = 0;
    }
}

fn validate_tap(length: NonZeroUsize) -> Result<(), ValidationError> {
    if length.get() > 16 {
        return Err(ValidationError::InvalidTap {
            tap: length.get(),
            max: 16,
        });
    }
    Ok(())
}

impl Default for ShiftRegister {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn nz(n: usize) -> NonZeroUsize {
        NonZeroUsize::new(n).unwrap()
    }

    #[test]
    fn exhaustive_mk2_circuit_feedback_shift_and_fixed_dac_oracle() {
        const PHYSICAL: [usize; 8] = [2, 3, 4, 5, 6, 8, 12, 16];
        for word in 0_u32..=u16::MAX.into() {
            let word = word as u16;
            let machine = ShiftRegister::from_bits(word);
            assert_eq!(
                machine.fixed_dac_byte(),
                (word & 0xff) as u8,
                "DAC word={word:04x}"
            );
            for length in PHYSICAL {
                let expected_feedback = (word >> (length - 1)) & 1 != 0;
                assert_eq!(
                    machine.feedback_bit(nz(length)),
                    expected_feedback,
                    "feedback word={word:04x} length={length}"
                );
                for incoming in [false, true] {
                    let mut shifted = machine.clone();
                    shifted.clock(incoming);
                    let expected = ((u32::from(word) << 1) | u32::from(incoming)) as u16;
                    assert_eq!(
                        shifted.bits(),
                        expected,
                        "shift word={word:04x} incoming={incoming}"
                    );
                }
            }
        }
    }

    #[test]
    fn fixed_mk2_readouts_differ_from_legacy_window_negative_controls() {
        let word = ShiftRegister::from_bits(0xABCD);
        assert_eq!(word.fixed_dac_byte(), 0xCD);
        assert_eq!(word.dac_byte(nz(12)), 0xBC);
        assert_ne!(word.fixed_dac_byte(), word.dac_byte(nz(12)));
        assert!(!ShiftRegister::from_bits(0x0001).pulse_bit(nz(16)));
        assert!(ShiftRegister::from_bits(0x0001).main_pulse(true));
        assert!(ShiftRegister::from_bits(0x8000).pulse_bit(nz(16)));
        assert!(!ShiftRegister::from_bits(0x8000).main_pulse(true));
    }

    #[test]
    fn main_pulse_covers_every_raw_dac_byte_at_both_clock_levels() {
        for byte in 0_u16..=u8::MAX.into() {
            let register = ShiftRegister::from_bits(byte);
            for clock in [false, true] {
                assert_eq!(
                    register.main_pulse(clock),
                    clock && byte & 1 != 0,
                    "byte={byte:02x} clock={clock}"
                );
            }
        }
    }

    #[test]
    fn test_new_returns_zeroed_register() {
        let sr = ShiftRegister::new();
        assert_eq!(sr.bits(), 0);
    }

    #[test]
    fn test_default_delegates_to_new() {
        assert_eq!(ShiftRegister::default(), ShiftRegister::new());
    }

    #[test]
    fn test_new_random_produces_value() {
        let mut rng = rand::rng();
        let sr = ShiftRegister::new_random(&mut rng);
        // We cannot assert a specific value, but we can confirm it
        // round-trips through bits().
        let _ = sr.bits();
    }

    #[test]
    fn test_clock_shifts_left() {
        let mut sr = ShiftRegister::new();

        sr.clock(true);
        assert_eq!(sr.bits(), 0b1);

        sr.clock(false);
        assert_eq!(sr.bits(), 0b10);

        sr.clock(true);
        assert_eq!(sr.bits(), 0b101);
    }

    #[test]
    fn test_feedback_bit_respects_length() {
        let mut sr = ShiftRegister::new();
        // Clock in pattern: bits = 0b1010  (bit3=1, bit2=0, bit1=1, bit0=0)
        sr.clock(true); // 0b1
        sr.clock(false); // 0b10
        sr.clock(true); // 0b101
        sr.clock(false); // 0b1010

        // length=4 → feedback is bit 3
        assert!(sr.feedback_bit(nz(4)));

        // length=3 → feedback is bit 2
        assert!(!sr.feedback_bit(nz(3)));

        // length=2 → feedback is bit 1
        assert!(sr.feedback_bit(nz(2)));
    }

    #[test]
    fn test_dac_byte_length_16_is_upper_byte() {
        let sr = ShiftRegister { bits: 0xAB_CD };

        // length=16 → shift right by 8 → upper byte 0xAB
        assert_eq!(sr.dac_byte(nz(16)), 0xAB);
    }

    #[test]
    fn test_dac_byte_length_8_is_lower_byte() {
        let sr = ShiftRegister { bits: 0xAB_CD };

        // length=8 → shift right by 0 → lower byte 0xCD
        assert_eq!(sr.dac_byte(nz(8)), 0xCD);
    }

    #[test]
    fn test_dac_byte_length_less_than_8() {
        let sr = ShiftRegister { bits: 0x00_3F };

        // length=4 → saturating_sub(8) = 0 → lower byte = 0x3F
        assert_eq!(sr.dac_byte(nz(4)), 0x3F);
    }

    #[test]
    fn test_pulse_bit_is_msb_of_dac_byte() {
        let sr = ShiftRegister { bits: 0xFF_00 };

        // length=16 → dac_byte = 0xFF → MSB = 1
        assert!(sr.pulse_bit(nz(16)));

        // length=8 → dac_byte = 0x00 → MSB = 0
        assert!(!sr.pulse_bit(nz(8)));
    }

    #[test]
    fn test_to_bools_order() {
        let sr = ShiftRegister {
            bits: 0b1000_0000_0000_0001,
        };
        let bools = sr.to_bools();

        // Index 0 = bit 15 (oldest) = true
        assert!(bools[0]);
        // Index 15 = bit 0 (newest) = true
        assert!(bools[15]);
        // Everything else is false
        for (i, val) in bools.iter().enumerate().skip(1).take(14) {
            assert!(!val, "expected false at index {i}");
        }
    }

    #[test]
    fn test_reset_clears_register() {
        let mut sr = ShiftRegister { bits: 0xFFFF };
        sr.reset();
        assert_eq!(sr.bits(), 0);
    }

    #[test]
    fn test_feedback_bit_length_one() {
        let mut sr = ShiftRegister::new();
        sr.clock(true); // bit 0 = 1
        assert!(sr.feedback_bit(nz(1)));
        sr.clock(false); // bit 0 = 0
        assert!(!sr.feedback_bit(nz(1)));
    }

    #[test]
    fn test_feedback_bit_maximum_length() {
        let sr = ShiftRegister { bits: 0x8000 }; // bit 15 = 1
        assert!(sr.feedback_bit(nz(16)));
        let sr = ShiftRegister { bits: 0x7FFF }; // bit 15 = 0
        assert!(!sr.feedback_bit(nz(16)));
    }

    #[test]
    fn test_clock_overflow_discards_bit_16() {
        let mut sr = ShiftRegister { bits: 0xFFFF };
        sr.clock(false);
        // All bits shifted left, bit 15 fell off, bit 0 = false
        assert_eq!(sr.bits(), 0xFFFE);
    }

    #[test]
    fn checked_taps_cover_all_valid_lengths_and_reject_oversized_values() {
        let sr = ShiftRegister { bits: 0xA5C3 };
        for length in 1..=16 {
            let tap = nz(length);
            assert_eq!(
                sr.try_feedback_bit(tap).unwrap(),
                (sr.bits() >> (length - 1)) & 1 == 1
            );
            assert_eq!(
                sr.try_dac_byte(tap).unwrap(),
                ((sr.bits() >> length.saturating_sub(8)) & 0xFF) as u8
            );
            assert_eq!(
                sr.try_pulse_bit(tap).unwrap(),
                (sr.try_dac_byte(tap).unwrap() >> 7) & 1 == 1
            );
        }
        for length in [17, 24, usize::MAX] {
            let tap = nz(length);
            assert!(matches!(
                sr.try_feedback_bit(tap),
                Err(ValidationError::InvalidTap { tap: got, max: 16 }) if got == length
            ));
            assert!(matches!(
                sr.try_dac_byte(tap),
                Err(ValidationError::InvalidTap { .. })
            ));
            assert!(matches!(
                sr.try_pulse_bit(tap),
                Err(ValidationError::InvalidTap { .. })
            ));
            assert!(!sr.feedback_bit(tap));
            assert_eq!(sr.dac_byte(tap), 0);
            assert!(!sr.pulse_bit(tap));
        }
    }
}
