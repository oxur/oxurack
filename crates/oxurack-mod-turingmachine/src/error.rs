#[cfg(feature = "midi-io")]
use std::fmt;

use thiserror::Error as ThisError;

/// A recoverable validation failure from a checked Turing Machine API.
///
/// This error is available in the pure standalone feature set and is
/// independent of MIDI device I/O.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, ThisError)]
pub enum ValidationError {
    /// The inclusive MIDI note range is reversed or exceeds the MIDI limit.
    #[error("invalid MIDI note range {start}..={end}; expected 0 <= start <= end <= {max}")]
    InvalidRange { start: u8, end: u8, max: u8 },

    /// The selected scale and root have no note in the inclusive MIDI range.
    #[error("no playable note in MIDI range {start}..={end} for root {root}")]
    NoPlayableNote { start: u8, end: u8, root: u8 },

    /// A probability or modulation value was not finite.
    #[error("{field} must be finite")]
    NonFiniteProbability { field: &'static str },

    /// A shift-register tap is longer than the register.
    #[error("tap length {tap} exceeds the {max}-bit register")]
    InvalidTap { tap: usize, max: usize },

    /// A canonical Mk2 length is not one of the eight physical switch values.
    #[error("invalid Mk2 length {length}; expected one of 2, 3, 4, 5, 6, 8, 12, or 16")]
    InvalidPhysicalLength { length: usize },

    /// A canonical Mk2 selector position is outside 0..=7.
    #[error("invalid Mk2 length position {position}; expected 0..=7")]
    InvalidPhysicalPosition { position: usize },

    /// Legacy probability modulation cannot represent the inverted-lock regime.
    #[error("legacy write modulation is unavailable when inversion probability exceeds 0.5")]
    LegacyModulationInInvertedRegime,

    /// A Volts weight index is outside the five-stage control.
    #[error("Volts weight index {index} is invalid; expected 0..=4")]
    InvalidVoltsWeightIndex { index: usize },

    /// A Volts weight was not finite.
    #[error("Volts weight at index {index} must be finite")]
    NonFiniteVoltsWeight { index: usize },

    /// A Volts weight was outside the supported inclusive range.
    #[error("Volts weight at index {index} must be in 0.0..=1.0")]
    VoltsWeightOutOfRange { index: usize },
}

/// Crate-level error type.
///
/// Available when the `midi-io` feature is enabled. This error represents
/// failures while sending to a MIDI device; configuration validation uses
/// [`ValidationError`] and remains available in pure builds.
#[cfg(feature = "midi-io")]
#[derive(Debug)]
pub struct Error(midir::SendError);

#[cfg(feature = "midi-io")]
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MIDI send error: {}", self.0)
    }
}

#[cfg(feature = "midi-io")]
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

#[cfg(feature = "midi-io")]
impl From<midir::SendError> for Error {
    fn from(e: midir::SendError) -> Self {
        Self(e)
    }
}

#[cfg(all(test, feature = "midi-io"))]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_invalid_data() {
        let send_err = midir::SendError::InvalidData("bad MIDI message");
        let error: Error = send_err.into();
        let display = format!("{error}");
        assert!(
            display.contains("MIDI send error"),
            "display should mention 'MIDI send error': {display}"
        );
        assert!(
            display.contains("bad MIDI message"),
            "display should contain the inner message: {display}"
        );
    }

    #[test]
    fn test_error_display_other() {
        let send_err = midir::SendError::Other("port closed");
        let error: Error = send_err.into();
        let display = format!("{error}");
        assert!(
            display.contains("port closed"),
            "display should contain the inner message: {display}"
        );
    }

    #[test]
    fn test_error_debug() {
        let send_err = midir::SendError::InvalidData("test");
        let error: Error = send_err.into();
        let debug = format!("{error:?}");
        assert!(
            debug.contains("Error"),
            "debug output should contain type name: {debug}"
        );
    }

    #[test]
    fn test_error_source() {
        use std::error::Error as StdError;

        let send_err = midir::SendError::InvalidData("test");
        let error: Error = send_err.into();
        let source = error.source();
        assert!(source.is_some(), "source should be Some");
        let source_display = format!("{}", source.unwrap());
        assert!(
            source_display.contains("test"),
            "source display should contain inner message: {source_display}"
        );
    }

    #[test]
    fn test_error_from_send_error() {
        let _err1: Error = midir::SendError::InvalidData("invalid").into();
        let _err2: Error = midir::SendError::Other("other").into();
    }
}
