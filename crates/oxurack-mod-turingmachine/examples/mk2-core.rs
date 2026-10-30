//! Portable, dependency-light production-core trace for the Mk2 alignment.
use std::process::ExitCode;

use oxurack_mod_turingmachine::{TuringMachine, WriteMode};

#[derive(Debug)]
struct Args {
    seed: u64,
    steps: u64,
    length: usize,
    inversion: f32,
    mode: WriteMode,
    volts_weights: [f32; 5],
}

fn parse() -> Result<Option<Args>, String> {
    let mut args = std::env::args().skip(1);
    let mut out = Args {
        seed: 42,
        steps: 16,
        length: 16,
        inversion: 0.5,
        mode: WriteMode::Normal,
        volts_weights: [1.0; 5],
    };
    while let Some(flag) = args.next() {
        let Some(value) = args.next() else {
            if flag == "--help" || flag == "-h" {
                return Ok(None);
            }
            return Err(format!("missing value for {flag}"));
        };
        match flag.as_str() {
            "--seed" => {
                out.seed = value
                    .parse()
                    .map_err(|_| "--seed must be an unsigned 64-bit integer".to_owned())?
            }
            "--steps" => {
                out.steps = value
                    .parse()
                    .map_err(|_| "--steps must be a positive integer".to_owned())?
            }
            "--length" => {
                out.length = value
                    .parse()
                    .map_err(|_| "--length must be a physical Mk2 length".to_owned())?
            }
            "--inversion" => {
                out.inversion = value
                    .parse()
                    .map_err(|_| "--inversion must be finite in 0..=1".to_owned())?
            }
            "--mode" => {
                out.mode = match value.as_str() {
                    "normal" => WriteMode::Normal,
                    "force_zero" => WriteMode::ForceZero,
                    "force_one" => WriteMode::ForceOne,
                    _ => return Err("--mode must be normal, force_zero, or force_one".to_owned()),
                }
            }
            "--volts-weights" => {
                let parsed: Result<Vec<f32>, _> = value.split(',').map(str::parse).collect();
                let parsed = parsed.map_err(|_| {
                    "--volts-weights must contain five comma-separated floats".to_owned()
                })?;
                out.volts_weights = parsed.try_into().map_err(|_| {
                    "--volts-weights must contain exactly five comma-separated floats".to_owned()
                })?;
            }
            _ => return Err(format!("unknown argument {flag}")),
        }
    }
    if out.steps == 0 || out.steps > 1_000_000 {
        return Err("--steps must be in 1..=1000000".into());
    }
    if ![2, 3, 4, 5, 6, 8, 12, 16].contains(&out.length) {
        return Err("--length must be 2, 3, 4, 5, 6, 8, 12, or 16".into());
    }
    if !out.inversion.is_finite() || !(0.0..=1.0).contains(&out.inversion) {
        return Err("--inversion must be finite in 0..=1".into());
    }
    for (index, weight) in out.volts_weights.iter().copied().enumerate() {
        if !weight.is_finite() || !(0.0..=1.0).contains(&weight) {
            return Err(format!(
                "--volts-weights item {} must be finite in 0..=1",
                index + 1
            ));
        }
    }
    Ok(Some(out))
}

fn print_row(sample: u64, level: &str, out: &oxurack_mod_turingmachine::StepOutputs) {
    print!(
        "{sample},{level},{:04x},{},{:08x},{},{},{},{},{:08x},{}",
        out.register_bits,
        out.dac_byte,
        out.main_cv.to_bits(),
        out.note.map_or_else(|| "".into(), |n| n.to_string()),
        out.note.is_some(),
        out.velocity.map_or_else(|| "".into(), |v| v.to_string()),
        out.noise_cc,
        out.inversion_probability.to_bits(),
        out.gate
    );
    for stage in out.pulses_mk2.stages {
        print!(",{}", u8::from(stage));
    }
    for pulse in [
        out.pulses_mk2.pulse_1_2,
        out.pulses_mk2.pulse_2_4,
        out.pulses_mk2.pulse_4_7,
        out.pulses_mk2.pulse_1_2_4_7,
    ] {
        print!(",{}", u8::from(pulse));
    }
    println!(
        ",{:08x},{},{}",
        out.volts.to_bits(),
        out.volts_note.map_or_else(|| "".into(), |n| n.to_string()),
        out.volts_note.is_some()
    );
}

fn run(args: Args) {
    let mut machine = TuringMachine::with_seed(args.seed);
    machine
        .try_set_physical_length(args.length)
        .expect("validated length");
    machine.set_inversion_probability(args.inversion);
    machine.set_write_mode(args.mode);
    machine
        .try_set_volts_weights(args.volts_weights)
        .expect("CLI validated Volts weights");
    println!(
        "sample,clock,register_bits,dac_byte,main_cv_bits,note,note_valid,velocity,noise_cc,inversion_bits,gate,pulse_stage_1,pulse_stage_2,pulse_stage_3,pulse_stage_4,pulse_stage_5,pulse_stage_6,pulse_stage_7,pulse_1_2,pulse_2_4,pulse_4_7,pulse_1_2_4_7,volts_bits,volts_note,volts_note_valid"
    );
    for sample in 0..args.steps {
        let high = machine.tick();
        print_row(sample, "high", &high);
        let low = machine.read_outputs(false);
        print_row(sample, "low", &low);
    }
}

fn main() -> ExitCode {
    match parse() {
        Ok(None) => {
            println!(
                "Usage: mk2-core [--seed U64] [--steps 1..=1000000] [--length 2|3|4|5|6|8|12|16] [--inversion 0..=1] [--mode normal|force_zero|force_one] [--volts-weights W1,W2,W3,W4,W5]"
            );
            ExitCode::SUCCESS
        }
        Ok(Some(args)) => {
            run(args);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mk2-core: {error}");
            ExitCode::FAILURE
        }
    }
}
