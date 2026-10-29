//! Compiles the unchanged production wrapper against a recording/failing sender.
extern crate self as midir;
use std::sync::{Arc, Mutex};
#[derive(Debug)] pub struct SendError;
#[derive(Default,Debug)] struct Recorder { sent: Vec<Vec<u8>>, fail: bool }
pub struct MidiOutputConnection(Arc<Mutex<Recorder>>);
impl MidiOutputConnection {
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), SendError> {
        let mut r=self.0.lock().unwrap();
        if r.fail { return Err(SendError); }
        r.sent.push(bytes.to_vec()); Ok(())
    }
}
mod engine { pub use oxurack_mod_turingmachine::TuringMachine; }
mod outputs { pub use oxurack_mod_turingmachine::StepOutputs; }
mod error {
    #[derive(Debug)] pub struct Error;
    impl From<crate::SendError> for Error { fn from(_:crate::SendError)->Self {Self} }
}
#[path="/Users/oubiwann/lab/oxur/oxurack/crates/oxurack-mod-turingmachine/src/midi_io.rs"]
mod production;
fn new() -> (production::MidiTuringMachine,Arc<Mutex<Recorder>>) {
    let r=Arc::new(Mutex::new(Recorder::default()));
    let mut e=engine::TuringMachine::with_seed(42);e.set_write(1.0);
    (production::MidiTuringMachine::new(e,MidiOutputConnection(r.clone()),0),r)
}
fn main() {
    let (mut m,r)=new(); m.tick().unwrap(); m.set_channel(1);m.all_notes_off().unwrap();
    println!("CHANNEL-CHANGE messages={:?}",r.lock().unwrap().sent);
    let (mut m,r)=new();m.tick().unwrap();r.lock().unwrap().fail=true;
    println!("CLEANUP first_attempt_failed={}",m.all_notes_off().is_err());
    r.lock().unwrap().fail=false;m.all_notes_off().unwrap();
    println!("CLEANUP after_retry messages={:?}",r.lock().unwrap().sent);
}
