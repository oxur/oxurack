use std::{collections::HashMap, num::NonZeroUsize, panic::{catch_unwind, AssertUnwindSafe}};
use bevy_app::{App, Update};
use bevy_ecs::schedule::ScheduleLabel;
use oxurack_core::{CorePlugin, CurrentValue, OxurackModule, ParameterValue, Port, Value};
use oxurack_mod_turingmachine::{LengthSelector, Quantizer, Scale, ShiftRegister, TuringMachine, TuringMachineModule, WriteKnob};
use rand::{SeedableRng, rngs::SmallRng};

fn nz(n: usize) -> NonZeroUsize { NonZeroUsize::new(n).unwrap() }
fn register(word: u16) -> ShiftRegister {
    let mut r = ShiftRegister::new();
    for bit in (0..16).rev() { r.clock(word & (1 << bit) != 0); }
    r
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let r = register(0xabcd);
    for len in [8,12,16] { println!("DAC length={len}: actual={:02x}, fixed_first_eight={:02x}", r.dac_byte(nz(len)), r.bits() & 255); }
    println!("LENGTHS {:?}", LengthSelector::VALID_LENGTHS);
    for p in [0.0,0.5,1.0] {
        let knob = WriteKnob::new(p);
        let mut rng = SmallRng::seed_from_u64(42);
        let flips = (0..100_000).filter(|_| !knob.resolve(true, &mut rng)).count();
        println!("WRITE {p}: changed {flips}/100000 feedback-ones");
    }
    let mut tm = TuringMachine::with_seed(42);
    tm.set_write(1.0); tm.set_length(16);
    for step in 1..=16 {
        let o = tm.tick();
        if o.gate != (o.register_bits & 1 != 0) {
            println!("MAIN-PULSE step={step} bits={:04x} actual={} newest_bit={}", o.register_bits, o.gate, o.register_bits & 1 != 0); break;
        }
    }
    let mut tm = TuringMachine::with_seed(42); tm.set_write(f32::NAN);
    println!("NAN write_value_is_nan={} output_is_nan={}", tm.write_probability().is_nan(), tm.tick().write_probability.is_nan());
    let mut q = Quantizer::new(Scale::major(),0); q.set_range(61..=64);
    println!("QUANT Cmajor range=61..64 DAC=0 => {} (nearest valid within range is 62)", q.note_from_dac(0));
    q.set_range(72..=60);
    println!("QUANT reversed_range_panics={}", catch_unwind(AssertUnwindSafe(||q.note_from_dac(0))).is_err());
    q.set_range(200..=255);
    println!("QUANT above_MIDI_range => {}", q.note_from_dac(0));
    q.set_range(0..=0);
    println!("QUANT zero_only_range => {}", q.note_from_dac(0));
    println!("SCALE chromatic.quantize(255,0) => {}", Scale::chromatic().quantize(255,0));
    println!("REGISTER feedback_length17_panics={}",catch_unwind(||r.feedback_bit(nz(17))).is_err());
    println!("REGISTER dac_length24_panics={}",catch_unwind(||r.dac_byte(nz(24))).is_err());
    let mut app = App::new(); app.add_plugins(CorePlugin);
    let p = HashMap::from([("write_probability".into(), ParameterValue::Float(1.0))]);
    TuringMachineModule::spawn(app.world_mut(),"audit",&p).unwrap();
    // Register production systems on the same schedule used by core.
    TuringMachineModule::register_systems(&mut app, Update.intern());
    let mut query=app.world_mut().query::<(bevy_ecs::entity::Entity, &Port)>();
    let ports: HashMap<String,_> = query.iter(app.world()).map(|(e,p)|(p.name.as_ref().to_owned(),e)).collect();
    for level in [true,false,true,false] {
        app.world_mut().get_mut::<CurrentValue>(ports["clock"]).unwrap().0=Value::Gate(level);
        app.update();
    }
    let before=app.world().get::<CurrentValue>(ports["div2"]).unwrap().0;
    app.update();
    println!("RACK div2 at second_tick={before:?}, idle_next_sample={:?}",app.world().get::<CurrentValue>(ports["div2"]).unwrap().0);
    let before=app.world().get::<CurrentValue>(ports["register_bits"]).unwrap().0;
    app.world_mut().get_mut::<CurrentValue>(ports["reset"]).unwrap().0=Value::Gate(true);
    app.update(); app.update();
    println!("RACK reset register_output_before={before:?}, two_samples_after={:?}",app.world().get::<CurrentValue>(ports["register_bits"]).unwrap().0);
    let params=HashMap::from([("note_min".into(),ParameterValue::Int(0)),("note_max".into(),ParameterValue::Int(0))]);
    println!("RACK accepts_zero_only_range={}",TuringMachineModule::spawn(app.world_mut(),"zero",&params).is_ok());
}
