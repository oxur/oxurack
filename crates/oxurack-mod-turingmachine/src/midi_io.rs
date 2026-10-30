//! Feature-gated MIDI I/O layer for the Turing Machine.
//!
//! This module is only compiled when the `midi-io` feature is enabled.
//! It wraps a [`TuringMachine`] engine and a [`midir::MidiOutputConnection`]
//! to send MIDI Note On/Off and CC messages on each tick.

use std::fmt;

use midir::MidiOutputConnection;

use crate::engine::TuringMachine;
use crate::error::Error;
use crate::outputs::StepOutputs;

/// A message sender for the direct MIDI wrapper.
///
/// The borrowed byte slice is a complete channel message. Implementations
/// should send it before returning; the wrapper does not retain the slice.
pub trait MidiSender {
    /// Sends one MIDI channel message.
    fn send(&mut self, message: &[u8]) -> Result<(), midir::SendError>;
}

impl MidiSender for MidiOutputConnection {
    fn send(&mut self, message: &[u8]) -> Result<(), midir::SendError> {
        MidiOutputConnection::send(self, message)
    }
}

/// A [`TuringMachine`] wired to a MIDI message sender.
///
/// On each [`tick`](Self::tick) the engine advances one step and the
/// resulting note, velocity, gate, and CC values are sent as MIDI
/// messages over the wrapped sender. The default sender remains
/// [`MidiOutputConnection`].
pub struct MidiTuringMachine<S: MidiSender = MidiOutputConnection> {
    engine: TuringMachine,
    sender: S,
    channel: u8,
    note_cc: Option<u8>,
    velocity_cc: Option<u8>,
    noise_cc_num: Option<u8>,
    gate_note: u8,
    last_note: Option<(u8, u8)>,
}

// `MidiOutputConnection` does not implement `Debug`, so we provide a
// manual implementation that uses a placeholder for that field.
impl<S: MidiSender> fmt::Debug for MidiTuringMachine<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MidiTuringMachine")
            .field("engine", &self.engine)
            .field("channel", &self.channel)
            .field("note_cc", &self.note_cc)
            .field("velocity_cc", &self.velocity_cc)
            .field("noise_cc_num", &self.noise_cc_num)
            .field("gate_note", &self.gate_note)
            .field("last_note", &self.last_note)
            .field("sender", &"<MidiSender>")
            .finish()
    }
}

impl<S: MidiSender> MidiTuringMachine<S> {
    /// Creates a new `MidiTuringMachine`.
    ///
    /// `channel` is clamped to the valid MIDI range 0--15. All CC
    /// routing options start disabled and `gate_note` defaults to 60
    /// (middle C). Existing construction with [`MidiOutputConnection`]
    /// continues to infer the default sender type.
    #[must_use]
    pub fn new(engine: TuringMachine, sender: S, channel: u8) -> Self {
        Self {
            engine,
            sender,
            channel: channel.min(15),
            note_cc: None,
            velocity_cc: None,
            noise_cc_num: None,
            gate_note: 60,
            last_note: None,
        }
    }

    /// Advances the engine by one step and sends the resulting MIDI
    /// messages over the output connection.
    ///
    /// # Signal flow
    ///
    /// 1. Tick the inner [`TuringMachine`] to obtain [`StepOutputs`].
    /// 2. Send Note Off for the previously sounding note (if any).
    /// 3. If the gate is high and a note is available, send Note On and
    ///    record its channel and note for future Note Off.
    /// 4. A failed send retains only the note that is still active.
    /// 5. Send CC messages for any configured routings.
    ///
    /// # Errors
    ///
    /// Returns [`Error`] if any MIDI send operation fails.
    pub fn tick(&mut self) -> Result<StepOutputs, Error> {
        let outputs = self.engine.tick();

        // Release the previous note on the channel where it was started.
        // Failure leaves that exact cleanup state available for retry.
        self.release_active_note()?;

        // Note On / gate tracking.
        if outputs.gate
            && let Some(note) = outputs.note
        {
            let velocity = outputs.velocity.unwrap_or(64);
            self.sender.send(&[0x90 | self.channel, note, velocity])?;
            self.last_note = Some((self.channel, note));
        }

        // CC routing.
        if let Some(cc_num) = self.noise_cc_num {
            self.sender
                .send(&[0xB0 | self.channel, cc_num, outputs.noise_cc])?;
        }
        if let Some(cc_num) = self.note_cc
            && let Some(note) = outputs.note
        {
            self.sender.send(&[0xB0 | self.channel, cc_num, note])?;
        }
        if let Some(cc_num) = self.velocity_cc
            && let Some(velocity) = outputs.velocity
        {
            self.sender.send(&[0xB0 | self.channel, cc_num, velocity])?;
        }

        Ok(outputs)
    }

    /// Sends a Note Off for the currently sounding note (if any) and
    /// clears the last-note tracker.
    ///
    /// # Errors
    ///
    /// Returns [`Error`] if the MIDI send operation fails.
    pub fn all_notes_off(&mut self) -> Result<(), Error> {
        self.release_active_note()
    }

    fn release_active_note(&mut self) -> Result<(), Error> {
        if let Some((channel, note)) = self.last_note {
            self.sender.send(&[0x80 | channel, note, 0])?;
            self.last_note = None;
        }
        Ok(())
    }

    /// Sets the MIDI channel (clamped to 0--15).
    pub fn set_channel(&mut self, channel: u8) {
        self.channel = channel.min(15);
    }

    /// Routes the noise CC output to the given MIDI CC number.
    ///
    /// The CC number is masked to the valid 7-bit range (0--127).
    pub fn route_noise_to_cc(&mut self, cc: u8) {
        self.noise_cc_num = Some(cc & 0x7F);
    }

    /// Routes the note output to the given MIDI CC number.
    ///
    /// The CC number is masked to the valid 7-bit range (0--127).
    pub fn route_note_to_cc(&mut self, cc: u8) {
        self.note_cc = Some(cc & 0x7F);
    }

    /// Routes the velocity output to the given MIDI CC number.
    ///
    /// The CC number is masked to the valid 7-bit range (0--127).
    pub fn route_velocity_to_cc(&mut self, cc: u8) {
        self.velocity_cc = Some(cc & 0x7F);
    }

    /// Returns a shared reference to the inner [`TuringMachine`] engine.
    #[must_use]
    pub fn engine(&self) -> &TuringMachine {
        &self.engine
    }

    /// Returns an exclusive reference to the inner [`TuringMachine`]
    /// engine, allowing parameter changes between ticks.
    pub fn engine_mut(&mut self) -> &mut TuringMachine {
        &mut self.engine
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct RecordingSender {
        messages: Vec<Vec<u8>>,
        fail_next: bool,
        fail_on_call: Option<usize>,
        calls: usize,
    }

    impl MidiSender for RecordingSender {
        fn send(&mut self, message: &[u8]) -> Result<(), midir::SendError> {
            self.calls += 1;
            if std::mem::take(&mut self.fail_next) || self.fail_on_call == Some(self.calls) {
                return Err(midir::SendError::Other("injected send failure"));
            }
            self.messages.push(message.to_vec());
            Ok(())
        }
    }

    fn seeded_machine() -> MidiTuringMachine<RecordingSender> {
        let mut engine = TuringMachine::with_seed(42);
        engine.set_write(1.0);
        engine.set_write_mode(crate::WriteMode::ForceOne);
        MidiTuringMachine::new(engine, RecordingSender::default(), 0)
    }

    #[test]
    fn channel_changes_release_the_old_note_on_its_original_channel() {
        let mut machine = seeded_machine();
        machine.tick().unwrap();
        assert_eq!(machine.sender.messages[0], [0x90, 48, 63]);

        machine.set_channel(1);
        machine.tick().unwrap();
        assert_eq!(machine.sender.messages[1], [0x80, 48, 0]);
        for _ in 0..64 {
            machine.tick().unwrap();
            if machine
                .sender
                .messages
                .iter()
                .any(|message| message[0] == 0x91)
            {
                break;
            }
        }
        assert!(
            machine
                .sender
                .messages
                .iter()
                .any(|message| message[0] == 0x91)
        );

        machine.set_channel(2);
        machine.all_notes_off().unwrap();
        assert_eq!(machine.sender.messages.last().unwrap()[0], 0x81);
    }

    #[test]
    fn failed_note_off_retains_original_note_for_exactly_one_retry() {
        let mut machine = seeded_machine();
        machine.tick().unwrap();
        machine.set_channel(1);
        machine.sender.fail_next = true;

        assert!(machine.all_notes_off().is_err());
        assert_eq!(machine.sender.messages, vec![vec![0x90, 48, 63]]);
        machine.all_notes_off().unwrap();
        assert_eq!(machine.sender.messages[1], [0x80, 48, 0]);
        machine.all_notes_off().unwrap();
        assert_eq!(machine.sender.messages.len(), 2);
    }

    #[test]
    fn failed_note_on_records_no_phantom_active_note() {
        let mut machine = seeded_machine();
        machine.sender.fail_next = true;
        assert!(machine.tick().is_err());
        assert!(machine.sender.messages.is_empty());
        machine.all_notes_off().unwrap();
        assert!(machine.sender.messages.is_empty());
    }

    #[test]
    fn failed_cc_keeps_a_successfully_started_note_available_for_cleanup() {
        let mut engine = TuringMachine::with_seed(42);
        engine.set_write(1.0);
        engine.set_write_mode(crate::WriteMode::ForceOne);
        let sender = RecordingSender {
            fail_on_call: Some(2),
            ..RecordingSender::default()
        };
        let mut machine = MidiTuringMachine::new(engine, sender, 0);
        machine.route_noise_to_cc(7);
        assert!(machine.tick().is_err());
        assert_eq!(machine.sender.messages, vec![vec![0x90, 48, 63]]);
        machine.all_notes_off().unwrap();
        assert_eq!(machine.sender.messages[1], [0x80, 48, 0]);
    }
}
