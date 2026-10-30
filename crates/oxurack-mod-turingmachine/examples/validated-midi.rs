//! Run the production MIDI wrapper against a sender that records messages.
//!
//! This example validates wrapper behavior without opening a MIDI endpoint.

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use oxurack_mod_turingmachine::{MidiSender, MidiTuringMachine, Scale, TuringMachine};

#[derive(Clone, Default)]
struct RecordingSender(Arc<Mutex<Vec<Vec<u8>>>>);

impl MidiSender for RecordingSender {
    fn send(&mut self, message: &[u8]) -> Result<(), midir::SendError> {
        self.0
            .lock()
            .expect("recording sender lock poisoned")
            .push(message.to_vec());
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = TuringMachine::with_seed(42);
    engine.try_set_quantization(Scale::major(), 0, 48..=72)?;
    engine.try_set_inversion_probability(0.0)?;
    engine.set_write_mode(oxurack_mod_turingmachine::WriteMode::ForceOne);
    let sender = RecordingSender::default();
    let messages = Arc::clone(&sender.0);
    let mut machine = MidiTuringMachine::new(engine, sender, 0);

    let mut stdout = io::BufWriter::new(io::stdout().lock());
    let mut stderr = io::BufWriter::new(io::stderr().lock());
    writeln!(
        stderr,
        "Recording 16 deterministic production-wrapper ticks."
    )?;

    for _ in 0..16 {
        machine.tick()?;
    }
    machine.all_notes_off()?;

    let messages = messages.lock().expect("recording sender lock poisoned");
    for message in messages.iter() {
        writeln!(
            stdout,
            "{}",
            message
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        )?;
    }
    stdout.flush()?;
    writeln!(
        stderr,
        "Recorded {} MIDI messages; no endpoint was opened.",
        messages.len()
    )?;
    Ok(())
}
