//! Public rack replay and lifecycle proof for the Turing Machine adapter.

use std::collections::BTreeMap;
use std::env;
use std::num::NonZeroUsize;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy_app::App;
use bevy_ecs::hierarchy::Children;
use bevy_ecs::prelude::{Entity, Query, Res, ResMut, Resource, World};
use bevy_ecs::schedule::{InternedScheduleLabel, IntoScheduleConfigs};
use bevy_time::TimeUpdateStrategy;
use oxurack::{
    CoreError, ObservationStart, Oxurack, ParameterSchema, ParameterValue, Patch, Port, PortSchema,
    SampleTime, ScopeSelector, SimulationDriver, TickPhase, Value,
};
use oxurack_core::{
    CurrentValue, Module, OxurackModule, RackConfig, deserialize_patch, save_patch_to_file,
    spawn_module_entity,
};
use oxurack_mod_clock::ClockModule;
use oxurack_mod_turingmachine::{Scale, StepOutputs, TuringMachine, TuringMachineModule};

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/turing-machine.ron"
);
const MIDI_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/patches/turing-machine-midi.ron"
);
const CHILD_ENV: &str = "OXURACK_TURING_MACHINE_CHILD";
const MIDI_CHILD_ENV: &str = "OXURACK_TURING_MACHINE_MIDI_CHILD_PATCH";
static TEMP_PATCH_COUNTER: AtomicUsize = AtomicUsize::new(0);

const OUTPUT_NAMES: [&str; 45] = [
    "step",
    "note",
    "note_valid",
    "velocity",
    "velocity_valid",
    "gate",
    "scale_note",
    "scale_note_valid",
    "pulse_1",
    "pulse_2",
    "pulse_3",
    "pulse_4",
    "pulse_5",
    "pulse_6",
    "gate_1",
    "gate_2",
    "gate_3",
    "gate_4",
    "gate_5",
    "gate_6",
    "gate_7",
    "gate_8",
    "div2",
    "div4",
    "noise_cc",
    "register_bits",
    "length",
    "write_probability",
    "dac_byte",
    "main_cv",
    "inversion_probability",
    "pulse_stage_1",
    "pulse_stage_2",
    "pulse_stage_3",
    "pulse_stage_4",
    "pulse_stage_5",
    "pulse_stage_6",
    "pulse_stage_7",
    "pulse_1_2",
    "pulse_2_4",
    "pulse_4_7",
    "pulse_1_2_4_7",
    "volts",
    "volts_note",
    "volts_note_valid",
];

#[derive(Resource, Default, Clone, Debug, PartialEq)]
struct Trace {
    rows: BTreeMap<String, Vec<TraceRow>>,
}

#[derive(Clone, Debug, PartialEq)]
struct TraceRow {
    sample: u64,
    values: Vec<(String, Value)>,
}

struct TraceObserver;

impl OxurackModule for TraceObserver {
    const KIND: &'static str = "turing_machine_trace_consumer";
    const DISPLAY_NAME: &'static str = "Turing Machine Trace Consumer";

    fn port_schema() -> &'static [PortSchema] {
        &[]
    }

    fn parameter_schema() -> &'static [ParameterSchema] {
        &[]
    }

    fn spawn(
        world: &mut World,
        instance_name: &str,
        _parameters: &std::collections::HashMap<String, ParameterValue>,
    ) -> Result<Entity, CoreError> {
        Ok(spawn_module_entity(world, Self::KIND, instance_name))
    }

    fn register_systems(app: &mut App, schedule: InternedScheduleLabel) {
        app.init_resource::<Trace>().add_systems(
            schedule,
            observe_turing_machine_outputs.in_set(TickPhase::Observe),
        );
    }
}

fn observe_turing_machine_outputs(
    sample_time: Res<SampleTime>,
    modules: Query<(&Module, &Children)>,
    ports: Query<(&Port, &CurrentValue)>,
    mut trace: ResMut<Trace>,
) {
    let Some(sample) = sample_time.last_index() else {
        return;
    };
    let mut found = Vec::new();
    for (module, children) in &modules {
        if module.kind.as_ref() != TuringMachineModule::KIND {
            continue;
        }
        let mut by_name = BTreeMap::new();
        for child in children.iter() {
            if let Ok((port, value)) = ports.get(*child) {
                by_name.insert(port.name.as_ref().to_owned(), value.0);
            }
        }
        let values = OUTPUT_NAMES
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    *by_name
                        .get(*name)
                        .expect("Turing Machine output must be present"),
                )
            })
            .collect();
        found.push((module.instance_name.clone(), TraceRow { sample, values }));
    }
    found.sort_by(|left, right| left.0.cmp(&right.0));
    for (name, row) in found {
        trace.rows.entry(name).or_default().push(row);
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Run {
    trace: Trace,
    sample_time: SampleTime,
}

fn fixture() -> Patch {
    deserialize_patch(&std::fs::read_to_string(FIXTURE).expect("fixture should be readable"))
        .expect("Turing Machine fixture should parse")
}

fn new_rack() -> Oxurack {
    let mut rack = Oxurack::new();
    rack.install::<ClockModule>();
    rack.install::<ClockModule>();
    rack.install::<TuringMachineModule>();
    rack.install::<TuringMachineModule>();
    rack.install::<TraceObserver>();
    rack.install::<TraceObserver>();
    rack
}

fn run_patch(patch: &Patch, groups: &[u32], live: bool) -> Run {
    let path = env::temp_dir().join(format!(
        "oxurack_turing_machine_{}_{}_{}.ron",
        std::process::id(),
        TEMP_PATCH_COUNTER.fetch_add(1, Ordering::Relaxed),
        if live { "live" } else { "manual" }
    ));
    save_patch_to_file(patch, &path).expect("temporary patch should save");
    let mut rack = new_rack();
    rack.load_patch(&path)
        .expect("public Turing Machine patch load");
    let _ = std::fs::remove_file(&path);

    if live {
        rack.start();
        let mut app = rack.into_app();
        for group in groups {
            app.insert_resource(TimeUpdateStrategy::FixedTimesteps(*group));
            app.update();
        }
        let sample_time = *app.world().resource::<SampleTime>();
        let trace = app.world().resource::<Trace>().clone();
        Run { trace, sample_time }
    } else {
        rack.set_driver_mode(SimulationDriver::Manual).start();
        for group in groups {
            assert_eq!(
                rack.advance_samples(u64::from(*group))
                    .expect("manual samples should run"),
                u64::from(*group)
            );
        }
        let sample_time = rack.sample_time();
        let app = rack.into_app();
        let trace = app.world().resource::<Trace>().clone();
        Run { trace, sample_time }
    }
}

fn expected_snapshot_values(outputs: &StepOutputs, step: bool) -> Vec<(String, Value)> {
    let mut values = Vec::with_capacity(45);
    values.push(("step".to_owned(), Value::Gate(step)));
    optional_values(&mut values, "note", "note_valid", outputs.note);
    optional_values(&mut values, "velocity", "velocity_valid", outputs.velocity);
    values.push(("gate".to_owned(), Value::Gate(outputs.gate)));
    optional_values(
        &mut values,
        "scale_note",
        "scale_note_valid",
        outputs.scale_note,
    );
    for (index, value) in outputs.pulses.iter().copied().enumerate() {
        values.push((format!("pulse_{}", index + 1), Value::Gate(value)));
    }
    for (index, value) in outputs.gates.iter().copied().enumerate() {
        values.push((format!("gate_{}", index + 1), Value::Gate(value)));
    }
    values.push(("div2".to_owned(), Value::Gate(outputs.div2)));
    values.push(("div4".to_owned(), Value::Gate(outputs.div4)));
    values.push((
        "noise_cc".to_owned(),
        Value::Raw(u16::from(outputs.noise_cc)),
    ));
    values.push((
        "register_bits".to_owned(),
        Value::Raw(outputs.register_bits),
    ));
    values.push((
        "length".to_owned(),
        Value::Raw(u16::try_from(outputs.length).expect("engine length fits")),
    ));
    values.push((
        "write_probability".to_owned(),
        Value::Float(outputs.write_probability),
    ));
    values.push((
        "dac_byte".to_owned(),
        Value::Raw(u16::from(outputs.dac_byte)),
    ));
    values.push(("main_cv".to_owned(), Value::Float(outputs.main_cv)));
    values.push((
        "inversion_probability".to_owned(),
        Value::Float(outputs.inversion_probability),
    ));
    for (index, value) in outputs.pulses_mk2.stages.into_iter().enumerate() {
        values.push((format!("pulse_stage_{}", index + 1), Value::Gate(value)));
    }
    values.extend([
        (
            "pulse_1_2".to_owned(),
            Value::Gate(outputs.pulses_mk2.and_1_2),
        ),
        (
            "pulse_2_4".to_owned(),
            Value::Gate(outputs.pulses_mk2.and_2_4),
        ),
        (
            "pulse_4_7".to_owned(),
            Value::Gate(outputs.pulses_mk2.and_4_7),
        ),
        (
            "pulse_1_2_4_7".to_owned(),
            Value::Gate(outputs.pulses_mk2.and_1_2_4_7),
        ),
        ("volts".to_owned(), Value::Float(outputs.volts)),
        (
            "volts_note".to_owned(),
            Value::Raw(u16::from(outputs.volts_note.unwrap_or_default())),
        ),
        (
            "volts_note_valid".to_owned(),
            Value::Gate(outputs.volts_note.is_some()),
        ),
    ]);
    values
}

fn optional_values(
    values: &mut Vec<(String, Value)>,
    name: &str,
    valid_name: &str,
    value: Option<u8>,
) {
    values.push((
        name.to_owned(),
        Value::Raw(u16::from(value.unwrap_or_default())),
    ));
    values.push((valid_name.to_owned(), Value::Gate(value.is_some())));
}

fn configured_engine(master_seed: u64, instance_name: &str, primary: bool) -> TuringMachine {
    let mut engine = TuringMachine::with_seed(
        oxurack_core::ModuleSpawnContext::new(master_seed, instance_name).instance_seed(),
    );
    if primary {
        engine.set_inversion_probability(0.125);
        engine.set_length(12);
        engine.set_length_position(6);
        engine.set_scale(Scale::new(vec![0, 2, 4, 7, 9], "Primary Five"));
        engine.set_root(5);
        engine.set_note_range(40..=76);
        engine.set_scale_output_scale(Scale::new(vec![0, 3, 5, 7, 10], "Primary Blues"));
        engine.set_scale_output_root(8);
    } else {
        engine.set_inversion_probability(0.375);
        engine.set_length(8);
        engine.set_scale(Scale::new(vec![0, 2, 3, 5, 7, 10], "Secondary Minor"));
        engine.set_root(1);
        engine.set_note_range(48..=72);
        engine.set_scale_output_scale(Scale::new(vec![0, 2, 4, 6, 8, 10], "Secondary Whole"));
        engine.set_scale_output_root(6);
    }
    engine
}

fn assert_delayed_standalone_match(run: &Run) {
    assert_delayed_standalone_match_for(run, 42, "tm_primary");
}

fn assert_delayed_standalone_match_for(run: &Run, master_seed: u64, primary_name: &str) {
    for (name, primary) in [(primary_name, true), ("tm_secondary", false)] {
        let rows = run.trace.rows.get(name).expect("TM trace should exist");
        assert_eq!(rows.len(), 24, "complete Observe trace for {name}");
        for (sample, row) in rows.iter().enumerate() {
            assert_eq!(row.sample, sample as u64);
            assert_eq!(row.values.len(), 45);
            assert_eq!(
                row.values
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>(),
                OUTPUT_NAMES
            );
        }
        let mut engine = configured_engine(master_seed, name, primary);
        let mut pending = (engine.read_outputs(false), false);
        for sample in 0..24_u64 {
            let expected = expected_snapshot_values(&pending.0, pending.1);
            assert_eq!(
                rows[sample as usize].values, expected,
                "standalone full-sample oracle differs for {name} at sample {sample}",
            );
            pending = if sample % 2 == 0 {
                (engine.tick(), true)
            } else {
                (engine.read_outputs(false), false)
            };
        }
    }
}

#[test]
fn public_fixture_has_complete_delayed_trace_and_standalone_oracle() {
    let patch = fixture();
    assert_eq!(patch.master_seed, 42);
    assert_eq!(
        patch.modules.iter().filter(|m| m.kind == "clock").count(),
        2
    );
    assert_eq!(
        patch
            .modules
            .iter()
            .filter(|m| m.kind == "turing_machine")
            .count(),
        2
    );
    assert!(patch.cables.iter().all(|cable| cable.source.1 == "pulse"));
    let run = run_patch(&patch, &[24], false);
    assert_eq!(run.sample_time.completed_samples(), 24);
    for rows in run.trace.rows.values() {
        assert_eq!(rows.len(), 24);
    }
    assert_eq!(
        run.trace.rows["tm_primary"]
            .iter()
            .filter_map(|row| match row.values[0].1 {
                Value::Gate(true) => Some(row.sample),
                _ => None,
            })
            .collect::<Vec<_>>(),
        vec![1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23]
    );
    assert_delayed_standalone_match(&run);
}

#[test]
fn manual_live_groupings_and_reversed_patch_order_match() {
    let patch = fixture();
    let manual_one = run_patch(&patch, &[24], false);
    let manual_groups = run_patch(&patch, &[1, 2, 3, 5, 13], false);
    let live_one = run_patch(
        &patch,
        &[
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        ],
        true,
    );
    let live_groups = run_patch(&patch, &[1, 2, 3, 5, 13], true);
    assert_eq!(manual_one, manual_groups);
    assert_eq!(manual_one, live_one);
    assert_eq!(manual_one, live_groups);

    let mut reversed = patch.clone();
    reversed.modules.reverse();
    reversed.cables.reverse();
    assert_eq!(run_patch(&reversed, &[24], false), manual_one);

    let mut inserted = patch.clone();
    let mut extra_observer = inserted
        .modules
        .iter()
        .find(|module| module.kind == TraceObserver::KIND)
        .expect("fixture observer")
        .clone();
    extra_observer.instance_name = "trace_extra".to_owned();
    let first_tm = inserted
        .modules
        .iter()
        .position(|module| module.kind == TuringMachineModule::KIND)
        .expect("fixture TM");
    inserted.modules.insert(first_tm, extra_observer);
    assert_eq!(run_patch(&inserted, &[24], false), manual_one);

    let mut removed = patch.clone();
    removed
        .modules
        .retain(|module| module.instance_name != "trace_unrelated");
    assert_eq!(run_patch(&removed, &[24], false), manual_one);
}

#[test]
fn changed_seed_and_instance_name_change_trace() {
    let patch = fixture();
    let baseline = run_patch(&patch, &[24], false);
    assert_delayed_standalone_match(&baseline);

    let mut seed_changed = patch.clone();
    seed_changed.master_seed = 43;
    let changed_seed_run = run_patch(&seed_changed, &[24], false);
    assert_delayed_standalone_match_for(&changed_seed_run, 43, "tm_primary");
    assert_eq!(
        changed_seed_run.trace.rows["tm_primary"].len(),
        baseline.trace.rows["tm_primary"].len()
    );
    assert_eq!(
        changed_seed_run.trace.rows["tm_secondary"].len(),
        baseline.trace.rows["tm_secondary"].len()
    );
    assert!(
        baseline.trace.rows["tm_primary"]
            .iter()
            .zip(&changed_seed_run.trace.rows["tm_primary"])
            .any(|(before, after)| before.values != after.values),
        "changed master seed must change primary output contents"
    );

    let mut name_changed = patch.clone();
    for module in &mut name_changed.modules {
        if module.instance_name == "tm_primary" {
            module.instance_name = "tm_renamed".to_owned();
        }
    }
    for cable in &mut name_changed.cables {
        if cable.target.0 == "tm_primary" {
            cable.target.0 = "tm_renamed".to_owned();
        }
    }
    let renamed_run = run_patch(&name_changed, &[24], false);
    assert_delayed_standalone_match_for(&renamed_run, 42, "tm_renamed");
    let baseline_rows = &baseline.trace.rows["tm_primary"];
    let renamed_rows = &renamed_run.trace.rows["tm_renamed"];
    assert_eq!(baseline_rows.len(), renamed_rows.len());
    assert!(
        baseline_rows
            .iter()
            .zip(renamed_rows)
            .any(|(a, b)| a.values != b.values)
    );
    assert_eq!(
        baseline.trace.rows["tm_secondary"],
        renamed_run.trace.rows["tm_secondary"]
    );
}

#[test]
fn stop_pending_resume_and_reinstall_preserve_progress() {
    fn collect(rack: Oxurack) -> Run {
        let app = rack.into_app();
        Run {
            trace: app.world().resource::<Trace>().clone(),
            sample_time: *app.world().resource::<SampleTime>(),
        }
    }
    fn assert_stopped(rack: &mut Oxurack) {
        let time = rack.sample_time();
        assert_eq!(rack.advance_samples(0).unwrap(), 0);
        assert_eq!(rack.advance_samples(3).unwrap(), 0);
        assert_eq!(
            rack.sample_time(),
            time,
            "stopped calls leave SampleTime unchanged"
        );
    }

    let uninterrupted = run_patch(&fixture(), &[24], false);
    assert_delayed_standalone_match(&uninterrupted);

    // Stop after Consume created the sample-0 snapshot but before Produce 1.
    // Clock is high at this boundary and its pending TM snapshot must survive.
    let mut pending = new_rack();
    pending.load_patch(Path::new(FIXTURE)).unwrap();
    pending.set_driver_mode(SimulationDriver::Manual).start();
    assert_eq!(pending.advance_samples(1).unwrap(), 1);
    pending.stop();
    assert_stopped(&mut pending);
    pending.install::<ClockModule>();
    pending.install::<TuringMachineModule>();
    pending.start();
    assert_eq!(pending.advance_samples(23).unwrap(), 23);
    pending.stop();
    let pending_run = collect(pending);
    assert_eq!(
        pending_run, uninterrupted,
        "pending snapshot and idempotent reinstall preserve full trace"
    );
    assert_delayed_standalone_match(&pending_run);

    // Pause after sample 1 published a step; resume through the same remaining
    // 22 executed samples and compare every named value and time index.
    let mut published = new_rack();
    published.load_patch(Path::new(FIXTURE)).unwrap();
    published.set_driver_mode(SimulationDriver::Manual).start();
    assert_eq!(published.advance_samples(2).unwrap(), 2);
    published.stop();
    assert_stopped(&mut published);
    published.start();
    assert_eq!(published.advance_samples(22).unwrap(), 22);
    published.stop();
    let published_run = collect(published);
    assert_eq!(
        published_run, uninterrupted,
        "pause after publication preserves continued lifecycle"
    );
    assert_delayed_standalone_match(&published_run);

    // Exercise the high Clock boundary independently from the pending/reinstall
    // case: a held high across stop/resume cannot create an additional edge.
    let mut high_boundary = new_rack();
    high_boundary.load_patch(Path::new(FIXTURE)).unwrap();
    high_boundary
        .set_driver_mode(SimulationDriver::Manual)
        .start();
    assert_eq!(high_boundary.advance_samples(1).unwrap(), 1);
    high_boundary.stop();
    assert_stopped(&mut high_boundary);
    high_boundary.start();
    assert_eq!(high_boundary.advance_samples(23).unwrap(), 23);
    high_boundary.stop();
    let high_run = collect(high_boundary);
    assert_eq!(
        high_run, uninterrupted,
        "held Clock input does not retrigger on resume"
    );
    assert_delayed_standalone_match(&high_run);
}

#[test]
fn fresh_process_replays_canonical_trace_twice() {
    if let Some(mode) = env::var_os(CHILD_ENV) {
        let mut patch = fixture();
        match mode.to_string_lossy().as_ref() {
            "seed43" => patch.master_seed = 43,
            "renamed" => {
                for module in &mut patch.modules {
                    if module.instance_name == "tm_primary" {
                        module.instance_name = "tm_renamed".to_owned();
                    }
                }
                for cable in &mut patch.cables {
                    if cable.target.0 == "tm_primary" {
                        cable.target.0 = "tm_renamed".to_owned();
                    }
                }
            }
            "canonical" => {}
            other => panic!("unknown child mode {other}"),
        }
        let run = run_patch(&patch, &[24], false);
        println!("TRACE_BEGIN");
        for (name, rows) in run.trace.rows {
            for row in rows {
                println!("{name}|{}|{:?}", row.sample, row.values);
            }
        }
        println!("TRACE_END");
        return;
    }

    fn child(mode: &str) -> String {
        let output = Command::new(env::current_exe().expect("test executable path"))
            .args([
                "--exact",
                "fresh_process_replays_canonical_trace_twice",
                "--nocapture",
            ])
            .env(CHILD_ENV, mode)
            .output()
            .expect("child process should start");
        assert!(
            output.status.success(),
            "child failed: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).expect("child stdout should be UTF-8");
        let begin = stdout.find("TRACE_BEGIN\n").expect("trace begin marker");
        let end = stdout[begin..]
            .find("TRACE_END\n")
            .expect("trace end marker");
        stdout[begin + "TRACE_BEGIN\n".len()..begin + end].to_owned()
    }

    fn rows(trace: &str) -> BTreeMap<(String, u64), String> {
        trace
            .lines()
            .map(|line| {
                let mut parts = line.splitn(3, '|');
                let name = parts.next().unwrap().to_owned();
                let sample = parts.next().unwrap().parse().unwrap();
                let values = parts.next().unwrap().to_owned();
                ((name, sample), values)
            })
            .collect()
    }

    let canonical = child("canonical");
    assert_eq!(canonical, child("canonical"));
    let canonical_rows = rows(&canonical);
    let changed_seed_rows = rows(&child("seed43"));
    assert!(
        canonical_rows.iter().any(|((name, sample), values)| {
            name == "tm_primary" && changed_seed_rows.get(&(name.clone(), *sample)) != Some(values)
        }),
        "fresh child with master seed 43 must change corresponding primary content"
    );
    let renamed_rows = rows(&child("renamed"));
    let primary_changed = (0..24_u64).any(|sample| {
        canonical_rows.get(&("tm_primary".to_owned(), sample))
            != renamed_rows.get(&("tm_renamed".to_owned(), sample))
    });
    assert!(
        primary_changed,
        "fresh child rename must change corresponding output content"
    );
    for sample in 0..24_u64 {
        assert_eq!(
            canonical_rows.get(&("tm_secondary".to_owned(), sample)),
            renamed_rows.get(&("tm_secondary".to_owned(), sample)),
            "renaming primary must preserve secondary sample {sample}",
        );
    }
}

#[test]
fn facade_note_zero_atomic_configuration_save_replay_and_cleanup() {
    type MidiTrace = Vec<(u64, [u8; 3])>;

    fn path(label: &str) -> std::path::PathBuf {
        env::temp_dir().join(format!(
            "oxurack_turing_machine_midi_{}_{}_{}.ron",
            std::process::id(),
            TEMP_PATCH_COUNTER.fetch_add(1, Ordering::Relaxed),
            label,
        ))
    }

    fn rack_from(path: &Path) -> Oxurack {
        let mut rack = Oxurack::new();
        rack.install::<ClockModule>();
        rack.install::<TuringMachineModule>();
        rack.install::<oxurack::MidiOutModule>();
        rack.load_patch(path).unwrap();
        rack.set_driver_mode(SimulationDriver::Manual).start();
        rack
    }

    fn configured_original_patch(write_probability: f32) -> Patch {
        let mut patch = deserialize_patch(&std::fs::read_to_string(MIDI_FIXTURE).unwrap()).unwrap();
        patch.modules[0]
            .parameters
            .insert("bpm".into(), ParameterValue::Float(1000.0));
        patch.modules[0]
            .parameters
            .insert("ppqn".into(), ParameterValue::Int(30));
        let machine = patch
            .modules
            .iter_mut()
            .find(|module| module.instance_name == "tm_main")
            .unwrap();
        machine.parameters.insert(
            "scale".into(),
            ParameterValue::Scale(oxurack::Scale::chromatic(0)),
        );
        machine
            .parameters
            .insert("root".into(), ParameterValue::Int(0));
        machine
            .parameters
            .insert("note_min".into(), ParameterValue::Int(0));
        machine
            .parameters
            .insert("note_max".into(), ParameterValue::Int(0));
        machine.parameters.remove("write_probability");
        machine.parameters.insert(
            "inversion_probability".into(),
            ParameterValue::Float((1.0 - write_probability) / 2.0),
        );
        patch
    }

    fn run(path: &Path, samples: u64) -> (MidiTrace, MidiTrace) {
        let mut rack = rack_from(path);
        let mut events = Vec::new();
        for _ in 0..samples {
            assert_eq!(rack.advance_samples(1).unwrap(), 1);
            events.extend(
                rack.drain_midi()
                    .map(|event| (event.sample, event.message.to_bytes())),
            );
        }
        rack.stop();
        rack.unload_patch().unwrap();
        let cleanup = rack
            .drain_midi()
            .map(|event| (event.sample, event.message.to_bytes()))
            .collect();
        (events, cleanup)
    }

    fn encode_trace(events: &MidiTrace, cleanup: &MidiTrace) -> String {
        let mut encoded = String::new();
        for (kind, trace) in [("EVENT", events), ("CLEANUP", cleanup)] {
            for (sample, message) in trace {
                encoded.push_str(&format!(
                    "{kind}|{sample}|{:02X} {:02X} {:02X}\n",
                    message[0], message[1], message[2]
                ));
            }
        }
        encoded
    }

    fn assert_saved_configuration(path: &Path) {
        let mut reader = rack_from(path);
        assert_eq!(
            reader.parameter("tm_main", "scale").unwrap(),
            ParameterValue::Scale(oxurack::Scale::chromatic(0))
        );
        assert_eq!(
            reader.parameter("tm_main", "root").unwrap(),
            ParameterValue::Int(0)
        );
        assert_eq!(
            reader.parameter("tm_main", "note_min").unwrap(),
            ParameterValue::Int(0)
        );
        assert_eq!(
            reader.parameter("tm_main", "note_max").unwrap(),
            ParameterValue::Int(0)
        );
        assert_eq!(
            reader
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            ParameterValue::Float(0.375)
        );
        assert_eq!(
            reader.parameter("tm_main", "write_mode").unwrap(),
            ParameterValue::String("normal".into())
        );
        assert_eq!(
            reader.parameter("tm_main", "engine_version").unwrap(),
            ParameterValue::String("mk2-v1".into())
        );
        let saved = reader.snapshot_patch().unwrap();
        let saved_machine = saved
            .modules
            .iter()
            .find(|module| module.instance_name == "tm_main")
            .unwrap();
        assert!(!saved_machine.parameters.contains_key("write_probability"));
        reader.stop();
        reader.unload_patch().unwrap();
        let _ = reader.drain_midi().count();
    }

    if let Some(saved_path) = env::var_os(MIDI_CHILD_ENV) {
        let saved_path = std::path::PathBuf::from(saved_path);
        assert_saved_configuration(&saved_path);
        let (events, cleanup) = run(&saved_path, 24);
        assert!(
            !events.is_empty(),
            "fresh child must emit a nonempty MIDI trace"
        );
        assert!(events.iter().any(|(_, message)| {
            message[0] & 0xF0 == 0x90 && message[1] == 0 && message[2] > 0
        }));
        println!("MIDI_TRACE_BEGIN");
        print!("{}", encode_trace(&events, &cleanup));
        println!("MIDI_TRACE_END");
        return;
    }

    let source = path("source");
    let saved = path("saved");
    let reference = path("independent-reference");
    let patch = configured_original_patch(0.75);
    let expected_patch = configured_original_patch(0.25);
    save_patch_to_file(&patch, &source).unwrap();
    save_patch_to_file(&expected_patch, &reference).unwrap();

    let mut live = rack_from(&source);
    let before = live.snapshot_patch().unwrap();
    let invalid = oxurack::Scale::new(vec![1], 0, Some("no note zero".to_owned()));
    assert!(
        live.set_parameter("tm_main", "scale", ParameterValue::Scale(invalid),)
            .is_err()
    );
    assert_eq!(live.snapshot_patch().unwrap(), before);
    assert_eq!(
        live.parameter("tm_main", "scale").unwrap(),
        ParameterValue::Scale(oxurack::Scale::chromatic(0))
    );
    live.set_parameter(
        "tm_main",
        "inversion_probability",
        ParameterValue::Float(0.375),
    )
    .unwrap();
    live.save_patch(&saved).unwrap();
    let persisted = deserialize_patch(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    assert_eq!(
        persisted
            .modules
            .iter()
            .find(|module| module.instance_name == "tm_main")
            .unwrap()
            .parameters
            .get("inversion_probability"),
        Some(&ParameterValue::Float(0.375))
    );
    assert_saved_configuration(&saved);
    live.stop();
    live.unload_patch().unwrap();
    let _ = live.drain_midi().count();

    let (expected, expected_cleanup) = run(&reference, 24);
    let (first, first_cleanup) = run(&saved, 24);
    let (replay, replay_cleanup) = run(&saved, 24);
    assert!(
        !expected.is_empty(),
        "independent reference trace must be nonempty"
    );
    assert!(!first.is_empty(), "saved MIDI trace must be nonempty");
    assert_eq!(
        first, expected,
        "saved trace matches the independent original-Patch reference"
    );
    assert_eq!(
        replay, expected,
        "reloaded saved trace matches the independent reference"
    );
    assert_eq!(
        first_cleanup, expected_cleanup,
        "saved cleanup matches the exact reference cleanup"
    );
    assert_eq!(
        replay_cleanup, expected_cleanup,
        "reloaded cleanup matches the exact reference cleanup"
    );
    assert!(
        first
            .iter()
            .any(|(_, message)| { message[0] & 0xF0 == 0x90 && message[1] == 0 && message[2] > 0 }),
        "MIDI note zero remains a valid note with nonzero velocity"
    );
    assert_eq!(
        first_cleanup
            .iter()
            .map(|(_, message)| *message)
            .collect::<Vec<_>>(),
        vec![[0x80, 0, 0], [0xB0, 123, 0], [0xB0, 120, 0]],
        "terminal cleanup emits the exact all-notes-off and all-sounds-off messages"
    );

    fn fresh_child_trace(saved: &Path) -> String {
        let output = Command::new(env::current_exe().expect("test executable path"))
            .args([
                "--exact",
                "facade_note_zero_atomic_configuration_save_replay_and_cleanup",
                "--nocapture",
            ])
            .env(MIDI_CHILD_ENV, saved)
            .output()
            .expect("fresh MIDI child should start");
        assert!(
            output.status.success(),
            "fresh MIDI child failed: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).expect("child stdout should be UTF-8");
        assert!(
            stdout.contains("running 1 test"),
            "child must select exactly one test: {stdout}"
        );
        let begin = stdout
            .find("MIDI_TRACE_BEGIN\n")
            .expect("trace begin marker");
        let end = stdout[begin..]
            .find("MIDI_TRACE_END\n")
            .expect("trace end marker");
        stdout[begin + "MIDI_TRACE_BEGIN\n".len()..begin + end].to_owned()
    }

    let expected_process_trace = encode_trace(&expected, &expected_cleanup);
    let child_one = fresh_child_trace(&saved);
    let child_two = fresh_child_trace(&saved);
    assert!(
        !child_one.is_empty(),
        "fresh child exposes a nonempty trace"
    );
    assert_eq!(
        child_one, expected_process_trace,
        "fresh child matches independent reference"
    );
    assert_eq!(
        child_two, expected_process_trace,
        "second fresh child matches independent reference"
    );

    let _ = std::fs::remove_file(source);
    let _ = std::fs::remove_file(saved);
    let _ = std::fs::remove_file(reference);
}

#[test]
fn facade_invalid_candidate_preserves_control_and_embedded_root_applies_atomically() {
    fn path() -> std::path::PathBuf {
        env::temp_dir().join(format!(
            "oxurack_turing_machine_atomic_{}_{}.ron",
            std::process::id(),
            TEMP_PATCH_COUNTER.fetch_add(1, Ordering::Relaxed),
        ))
    }

    fn rack_from(path: &Path) -> Oxurack {
        let mut rack = Oxurack::new();
        rack.install::<ClockModule>();
        rack.install::<TuringMachineModule>();
        rack.install::<oxurack::MidiOutModule>();
        rack.load_patch(path).unwrap();
        rack.configure_scope(&[ScopeSelector::new("tm_main", "note")], 256)
            .unwrap();
        rack.set_driver_mode(SimulationDriver::Manual).start();
        rack
    }

    fn advance_and_drain(rack: &mut Oxurack, count: u64) -> Vec<(u64, [u8; 3])> {
        let mut events = Vec::new();
        for _ in 0..count {
            assert_eq!(rack.advance_samples(1).unwrap(), 1);
            events.extend(
                rack.drain_midi()
                    .map(|event| (event.sample, event.message.to_bytes())),
            );
        }
        events
    }

    let input = path();
    let mut patch = deserialize_patch(&std::fs::read_to_string(MIDI_FIXTURE).unwrap()).unwrap();
    patch.modules[0]
        .parameters
        .insert("bpm".into(), ParameterValue::Float(1000.0));
    patch.modules[0]
        .parameters
        .insert("ppqn".into(), ParameterValue::Int(30));
    let machine = patch
        .modules
        .iter_mut()
        .find(|module| module.instance_name == "tm_main")
        .unwrap();
    machine.parameters.insert(
        "scale".into(),
        ParameterValue::Scale(oxurack::Scale::chromatic(0)),
    );
    machine
        .parameters
        .insert("note_min".into(), ParameterValue::Int(61));
    machine
        .parameters
        .insert("note_max".into(), ParameterValue::Int(61));
    save_patch_to_file(&patch, &input).unwrap();

    let mut subject = rack_from(&input);
    let mut control = rack_from(&input);
    let prefix_subject = advance_and_drain(&mut subject, 2);
    let prefix_control = advance_and_drain(&mut control, 2);
    assert_eq!(prefix_subject, prefix_control);
    let before = subject.snapshot_patch().unwrap();
    let before_scope: Vec<_> = subject.scope().unwrap().records().copied().collect();
    let before_control = control.snapshot_patch().unwrap();
    let invalid = oxurack::Scale::major(0);
    assert!(
        subject
            .set_parameter("tm_main", "scale", ParameterValue::Scale(invalid))
            .is_err()
    );
    assert_eq!(
        subject.parameter("tm_main", "scale").unwrap(),
        before
            .modules
            .iter()
            .find(|module| module.instance_name == "tm_main")
            .unwrap()
            .parameters["scale"]
    );
    assert_eq!(subject.snapshot_patch().unwrap(), before);
    assert_eq!(subject.snapshot_patch().unwrap(), before_control);
    assert_eq!(subject.sample_time(), control.sample_time());
    assert_eq!(
        subject.drain_midi().count(),
        0,
        "rejected edit queues no MIDI"
    );
    assert_eq!(
        subject
            .scope()
            .unwrap()
            .records()
            .copied()
            .collect::<Vec<_>>(),
        before_scope
    );
    assert_eq!(
        subject
            .scope()
            .unwrap()
            .records()
            .copied()
            .collect::<Vec<_>>(),
        control
            .scope()
            .unwrap()
            .records()
            .copied()
            .collect::<Vec<_>>()
    );

    // Both facades continue from identical seeded state after the rejected
    // update. This compares the complete MIDI stream, not just the parameter.
    let continuation_subject = advance_and_drain(&mut subject, 12);
    let continuation_control = advance_and_drain(&mut control, 12);
    assert!(
        !continuation_subject.is_empty(),
        "continuing MIDI window must contain an actual message before comparison"
    );
    assert_eq!(continuation_subject, continuation_control);
    assert_eq!(subject.sample_time(), control.sample_time());

    // At range61..=61, C major under root0 would be empty. A complete Scale
    // candidate with embedded root1 is valid and promotes that root atomically.
    let root_one_major = oxurack::Scale::major(1);
    for rack in [&mut subject, &mut control] {
        rack.set_parameter(
            "tm_main",
            "scale",
            ParameterValue::Scale(root_one_major.clone()),
        )
        .unwrap();
        assert_eq!(
            rack.parameter("tm_main", "root").unwrap(),
            ParameterValue::Int(1)
        );
        assert_eq!(
            rack.parameter("tm_main", "scale").unwrap(),
            ParameterValue::Scale(root_one_major.clone())
        );
    }
    let valid_subject = advance_and_drain(&mut subject, 24);
    let valid_control = advance_and_drain(&mut control, 24);
    assert_eq!(valid_subject, valid_control);
    assert!(
        valid_subject.iter().any(|(_, message)| {
            message[0] & 0xF0 == 0x90 && message[1] == 61 && message[2] > 0
        })
    );
    assert!(subject.scope().unwrap().records().any(|record| matches!(
        record,
        oxurack::ScopeRecord::Signal {
            value: Value::Raw(61),
            ..
        }
    )));

    subject.stop();
    control.stop();
    subject.unload_patch().unwrap();
    control.unload_patch().unwrap();
    let _ = subject.drain_midi().count();
    let _ = control.drain_midi().count();
    let _ = std::fs::remove_file(input);
}

#[test]
fn public_load_rejection_preserves_stopped_rack_and_manual_migrations_are_canonical() {
    fn patch_path(label: &str) -> std::path::PathBuf {
        env::temp_dir().join(format!(
            "oxurack_tm_correction02_{label}_{}_{}.ron",
            std::process::id(),
            TEMP_PATCH_COUNTER.fetch_add(1, Ordering::Relaxed),
        ))
    }

    fn make_patch() -> Patch {
        let mut patch = deserialize_patch(&std::fs::read_to_string(MIDI_FIXTURE).unwrap()).unwrap();
        patch.master_seed = 0x4b1d_0042;
        patch.bpm = 1000.0;
        let clock = patch
            .modules
            .iter_mut()
            .find(|module| module.instance_name == "clock_main")
            .unwrap();
        clock
            .parameters
            .insert("bpm".into(), ParameterValue::Float(1000.0));
        clock
            .parameters
            .insert("ppqn".into(), ParameterValue::Int(30));
        let tm = patch
            .modules
            .iter_mut()
            .find(|module| module.instance_name == "tm_main")
            .unwrap();
        tm.display_name = "Preserved machine name".into();
        tm.description = "Preserved module metadata".into();
        tm.tags = vec!["migration".into()];
        patch.rack = Some(RackConfig {
            display_name: "Correction02 rack".into(),
            description: "metadata preservation".into(),
            notes: vec!["seeded replay".into()],
            note_journal: None,
            tags: vec!["offline".into()],
        });
        patch
    }

    fn midi_rack() -> Oxurack {
        let mut rack = Oxurack::new();
        rack.install::<ClockModule>();
        rack.install::<TuringMachineModule>();
        rack.install::<oxurack::MidiOutModule>();
        rack
    }

    fn advance_and_drain(rack: &mut Oxurack, count: u64) -> Vec<(u64, [u8; 3])> {
        let mut events = Vec::new();
        for _ in 0..count {
            assert_eq!(rack.advance_samples(1).unwrap(), 1);
            events.extend(
                rack.drain_midi()
                    .map(|event| (event.sample, event.message.to_bytes())),
            );
        }
        events
    }

    let source = patch_path("source");
    let initial = make_patch();
    save_patch_to_file(&initial, &source).unwrap();
    let mut subject = midi_rack();
    let mut control = midi_rack();
    subject.load_patch(&source).unwrap();
    control.load_patch(&source).unwrap();
    let selectors = [
        ScopeSelector::new("tm_main", "register_bits"),
        ScopeSelector::new("tm_main", "gate"),
    ];
    for rack in [&mut subject, &mut control] {
        rack.configure_scope(&selectors, 4096).unwrap();
        rack.set_driver_mode(SimulationDriver::Manual).start();
    }
    let prefix_subject = advance_and_drain(&mut subject, 8);
    let prefix_control = advance_and_drain(&mut control, 8);
    assert_eq!(prefix_subject, prefix_control);
    assert_eq!(subject.drain_midi().count(), 0);
    assert_eq!(control.drain_midi().count(), 0);
    subject.stop();
    control.stop();
    assert_eq!(subject.drain_midi().count(), 0);
    assert_eq!(control.drain_midi().count(), 0);

    let before_patch = subject.snapshot_patch().unwrap();
    let before_info = subject.patch_info().unwrap();
    let before_time = subject.sample_time();
    let before_scope: Vec<_> = subject.scope().unwrap().records().cloned().collect();
    let mut cursor = subject.observe(ObservationStart::Now).unwrap();

    type InvalidLoadCase = (&'static str, &'static str, Box<dyn Fn(&mut Patch)>);
    let cases: [InvalidLoadCase; 6] = [
        (
            "missing_marker",
            "engine_version",
            Box::new(|patch| {
                patch
                    .modules
                    .iter_mut()
                    .find(|module| module.instance_name == "tm_main")
                    .unwrap()
                    .parameters
                    .remove("engine_version");
            }),
        ),
        (
            "unknown_marker",
            "engine_version",
            Box::new(|patch| {
                patch
                    .modules
                    .iter_mut()
                    .find(|module| module.instance_name == "tm_main")
                    .unwrap()
                    .parameters
                    .insert(
                        "engine_version".into(),
                        ParameterValue::String("mk3".into()),
                    );
            }),
        ),
        (
            "wrong_marker_type",
            "engine_version",
            Box::new(|patch| {
                patch
                    .modules
                    .iter_mut()
                    .find(|module| module.instance_name == "tm_main")
                    .unwrap()
                    .parameters
                    .insert("engine_version".into(), ParameterValue::Bool(true));
            }),
        ),
        (
            "both_q_and_p",
            "write_probability",
            Box::new(|patch| {
                patch
                    .modules
                    .iter_mut()
                    .find(|module| module.instance_name == "tm_main")
                    .unwrap()
                    .parameters
                    .insert("write_probability".into(), ParameterValue::Float(0.25));
            }),
        ),
        (
            "physical_length_10",
            "length",
            Box::new(|patch| {
                patch
                    .modules
                    .iter_mut()
                    .find(|module| module.instance_name == "tm_main")
                    .unwrap()
                    .parameters
                    .insert("length".into(), ParameterValue::Int(10));
            }),
        ),
        (
            "inconsistent_length",
            "length_position",
            Box::new(|patch| {
                let params = &mut patch
                    .modules
                    .iter_mut()
                    .find(|module| module.instance_name == "tm_main")
                    .unwrap()
                    .parameters;
                params.insert("length".into(), ParameterValue::Int(12));
                params.insert("length_position".into(), ParameterValue::Int(7));
            }),
        ),
    ];
    for (label, expected_param, corrupt) in cases {
        let mut invalid = initial.clone();
        corrupt(&mut invalid);
        let path = patch_path(label);
        save_patch_to_file(&invalid, &path).unwrap();
        let error = subject.load_patch(&path).unwrap_err();
        assert!(
            matches!(
                error,
                CoreError::InvalidParameterValue { ref param, .. } if param == expected_param
            ),
            "{label}: {error:?}"
        );
        assert_eq!(subject.snapshot_patch().unwrap(), before_patch, "{label}");
        assert_eq!(subject.patch_info().unwrap(), before_info, "{label}");
        assert_eq!(subject.sample_time(), before_time, "{label}");
        assert_eq!(
            subject
                .scope()
                .unwrap()
                .records()
                .cloned()
                .collect::<Vec<_>>(),
            before_scope,
            "{label}"
        );
        assert_eq!(subject.drain_midi().count(), 0, "{label}");
        let page = subject
            .read_observations(&mut cursor, NonZeroUsize::new(32).unwrap())
            .unwrap();
        assert!(page.gap.is_none(), "{label}");
        assert!(page.records.is_empty(), "{label}");
        let _ = std::fs::remove_file(path);
    }

    subject.start();
    control.start();
    let subject_trace = advance_and_drain(&mut subject, 1000);
    let control_trace = advance_and_drain(&mut control, 1000);
    assert!(
        !subject_trace.is_empty(),
        "public replay window must contain MIDI"
    );
    assert_eq!(subject_trace, control_trace);
    assert_eq!(subject.sample_time(), control.sample_time());
    let subject_scope: Vec<_> = subject.scope().unwrap().records().cloned().collect();
    let control_scope: Vec<_> = control.scope().unwrap().records().cloned().collect();
    assert!(
        !subject_scope.is_empty(),
        "public replay window must capture Scope"
    );
    assert_eq!(subject_scope, control_scope);

    // Each case is a manual migration of old fields before using the real
    // public loader. Old selector position wins over its conflicting length.
    for (label, old_length, old_position, new_length, new_position) in [
        ("old7_conflict", 8_i64, 7_i64, 12_i64, 6_i64),
        ("old8", 16, 8, 16, 7),
        ("old6_to8", 10, 6, 8, 5),
        ("old6_to12", 10, 6, 12, 6),
    ] {
        let mut legacy = make_patch();
        let tm = legacy
            .modules
            .iter_mut()
            .find(|module| module.instance_name == "tm_main")
            .unwrap();
        let params = &mut tm.parameters;
        params.remove("write_mode");
        params.remove("inversion_probability");
        params.remove("engine_version");
        params.insert("write_probability".into(), ParameterValue::Float(0.25));
        params.insert("length".into(), ParameterValue::Int(old_length));
        params.insert("length_position".into(), ParameterValue::Int(old_position));
        assert_eq!(params["length"], ParameterValue::Int(old_length));
        assert_eq!(params["length_position"], ParameterValue::Int(old_position));
        // These are the old selector values; apply the documented manual
        // position-priority/explicit-choice conversion before public loading.
        params.insert("length".into(), ParameterValue::Int(new_length));
        params.insert("length_position".into(), ParameterValue::Int(new_position));
        params.insert("inversion_probability".into(), ParameterValue::Float(0.375));
        params.remove("write_probability");
        params.insert("write_mode".into(), ParameterValue::String("normal".into()));
        params.insert(
            "engine_version".into(),
            ParameterValue::String("mk2-v1".into()),
        );

        let path = patch_path(label);
        save_patch_to_file(&legacy, &path).unwrap();
        let mut rack = midi_rack();
        rack.load_patch(&path).unwrap();
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(0.375)
        );
        assert_eq!(
            rack.parameter("tm_main", "write_mode").unwrap(),
            ParameterValue::String("normal".into())
        );
        assert_eq!(
            rack.parameter("tm_main", "engine_version").unwrap(),
            ParameterValue::String("mk2-v1".into())
        );
        assert_eq!(
            rack.parameter("tm_main", "length").unwrap(),
            ParameterValue::Int(new_length)
        );
        assert_eq!(
            rack.parameter("tm_main", "length_position").unwrap(),
            ParameterValue::Int(new_position)
        );
        let snapshot = rack.snapshot_patch().unwrap();
        let saved_tm = snapshot
            .modules
            .iter()
            .find(|module| module.instance_name == "tm_main")
            .unwrap();
        assert_eq!(
            saved_tm.parameters["inversion_probability"],
            ParameterValue::Float(0.375)
        );
        assert!(!saved_tm.parameters.contains_key("write_probability"));
        assert_eq!(
            saved_tm.parameters["engine_version"],
            ParameterValue::String("mk2-v1".into())
        );
        assert_eq!(saved_tm.display_name, "Preserved machine name");
        assert_eq!(saved_tm.description, "Preserved module metadata");
        assert_eq!(saved_tm.tags, vec!["migration"]);
        assert_eq!(snapshot.master_seed, 0x4b1d_0042);
        assert_eq!(snapshot.rack, legacy.rack);
        assert_eq!(rack.patch_info().unwrap().unwrap().master_seed, 0x4b1d_0042);
        let _ = std::fs::remove_file(path);
    }

    let mut old_unmigrated = make_patch();
    let tm = old_unmigrated
        .modules
        .iter_mut()
        .find(|module| module.instance_name == "tm_main")
        .unwrap();
    tm.parameters
        .insert("length".into(), ParameterValue::Int(10));
    let rejected_path = patch_path("old_unmigrated");
    save_patch_to_file(&old_unmigrated, &rejected_path).unwrap();
    let mut rack = midi_rack();
    let error = rack.load_patch(&rejected_path).unwrap_err();
    assert!(matches!(error, CoreError::InvalidParameterValue { param, .. } if param == "length"));
    let _ = std::fs::remove_file(rejected_path);
    let _ = std::fs::remove_file(source);
}

#[test]
fn canonical_rack_seed42_raw_and_midi_trace_matches_literal_oracle() {
    let mut patch = deserialize_patch(&std::fs::read_to_string(MIDI_FIXTURE).unwrap()).unwrap();
    patch.modules[0]
        .parameters
        .insert("bpm".into(), ParameterValue::Float(1000.0));
    patch.modules[0]
        .parameters
        .insert("ppqn".into(), ParameterValue::Int(30));
    let tm = patch
        .modules
        .iter_mut()
        .find(|module| module.instance_name == "tm_main")
        .unwrap();
    tm.parameters
        .insert("inversion_probability".into(), ParameterValue::Float(0.125));
    tm.parameters
        .insert("length".into(), ParameterValue::Int(8));
    tm.parameters.insert(
        "scale".into(),
        ParameterValue::Scale(oxurack::Scale::new(
            vec![0, 2, 4, 7, 9],
            0,
            Some("Primary Five".into()),
        )),
    );
    tm.parameters.insert("root".into(), ParameterValue::Int(0));
    tm.parameters
        .insert("note_min".into(), ParameterValue::Int(48));
    tm.parameters
        .insert("note_max".into(), ParameterValue::Int(72));

    // Independent bytewise FNV calculation from the versioned seed contract.
    let mut fnv = 14_695_981_039_346_656_037_u64;
    for byte in b"oxurack.module-seed.v1\0"
        .iter()
        .copied()
        .chain(42_u64.to_le_bytes())
        .chain(7_u64.to_le_bytes())
        .chain(b"tm_main".iter().copied())
    {
        fnv = (fnv ^ u64::from(byte)).wrapping_mul(1_099_511_628_211);
    }
    assert_eq!(fnv, 0xd297_774f_e583_e193);
    let mut independent = TuringMachine::with_seed(fnv);
    independent.set_inversion_probability(0.125);
    independent.set_length(8);
    independent.set_scale(Scale::new(vec![0, 2, 4, 7, 9], "Primary Five"));
    independent.set_root(0);
    independent.set_note_range(48..=72);
    assert_eq!(independent.register_bits(), 0xa41c);

    let path = env::temp_dir().join(format!(
        "oxurack_tm_main_oracle_{}_{}.ron",
        std::process::id(),
        TEMP_PATCH_COUNTER.fetch_add(1, Ordering::Relaxed),
    ));
    save_patch_to_file(&patch, &path).unwrap();
    let mut rack = Oxurack::new();
    rack.install::<ClockModule>();
    rack.install::<TuringMachineModule>();
    rack.install::<oxurack::MidiOutModule>();
    rack.load_patch(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    rack.configure_scope(
        &[
            "register_bits",
            "dac_byte",
            "gate",
            "step",
            "noise_cc",
            "note",
            "velocity",
        ]
        .map(|port| ScopeSelector::new("tm_main", port)),
        256,
    )
    .unwrap();
    rack.set_driver_mode(SimulationDriver::Manual).start();

    let literals = [
        (0x4838, 56, false, 101, 52, 56),
        (0x9070, 112, false, 1, 60, 112),
        (0x20e0, 224, false, 117, 69, 96),
        (0x41c1, 193, true, 54, 67, 65),
        (0x8383, 131, true, 11, 60, 3),
        (0x0707, 7, true, 62, 48, 7),
        (0x0e0e, 14, false, 108, 48, 14),
        (0x1c1c, 28, false, 1, 50, 28),
    ];
    let mut observed_midi = Vec::new();
    for _sample in 0..16_u64 {
        rack.advance_samples(1).unwrap();
        let events: Vec<_> = rack.drain_midi().collect();
        for event in events {
            observed_midi.push((event.sample, event.message.to_bytes()));
            rack.record_scope_midi(event, oxurack::MidiDelivery::Generated);
        }
    }
    let signals: Vec<_> = rack
        .scope()
        .unwrap()
        .records()
        .filter_map(|record| match record {
            oxurack::ScopeRecord::Signal {
                sample,
                selection,
                value,
            } => Some((*sample, *selection, *value)),
            _ => None,
        })
        .collect();
    for (sample, (word, dac, gate, noise, note, velocity)) in (1..16_u64).step_by(2).zip(literals) {
        let expected = [
            Value::Raw(word),
            Value::Raw(dac),
            Value::Gate(gate),
            Value::Gate(true),
            Value::Raw(noise),
            Value::Raw(note),
            Value::Raw(velocity),
        ];
        for (selection, value) in expected.into_iter().enumerate() {
            assert!(
                signals.contains(&(sample, selection, value)),
                "sample {sample} selection {selection}: {signals:?}"
            );
        }
    }
    assert_eq!(
        observed_midi,
        vec![
            (7, [0x90, 67, 65]),
            (9, [0x80, 67, 0]),
            (9, [0x90, 60, 3]),
            (11, [0x80, 60, 0]),
            (11, [0x90, 48, 7]),
            (13, [0x80, 48, 0]),
        ],
    );
    rack.stop();
    rack.unload_patch().unwrap();
}
