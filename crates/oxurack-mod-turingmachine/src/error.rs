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
