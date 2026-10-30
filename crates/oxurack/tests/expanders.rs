use oxurack::{
    MidiDelivery, MidiOutModule, Oxurack, ParameterValue, Patch, ScopeRecord, ScopeSelector,
    SimulationDriver, Value,
};
use oxurack_mod_clock::ClockModule;
use oxurack_mod_lfo::LfoModule;
use oxurack_mod_turingmachine::TuringMachineModule;
use std::path::{Path, PathBuf};
use std::process::Command;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/patches/turing-machine-expanders.ron"
);
const ORIGINAL_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/patches/turing-machine-lfo.ron"
);

fn rack() -> Oxurack {
    rack_from(Path::new(FIXTURE))
}

fn rack_from(path: &Path) -> Oxurack {
    let mut rack = Oxurack::new();
    rack.install::<ClockModule>();
    rack.install::<LfoModule>();
    rack.install::<TuringMachineModule>();
    rack.install::<MidiOutModule>();
    rack.set_driver_mode(SimulationDriver::Manual);
    rack.load_patch(path).unwrap();
    rack
}

fn capture(rack: &mut Oxurack, samples: usize) -> (Vec<(u64, [u8; 3])>, Vec<ScopeRecord>) {
    rack.start();
    let events = run(rack, samples);
    rack.stop();
    let records = rack.scope().unwrap().records().copied().collect();
    (events, records)
}

fn independent_original_patch() -> Patch {
    let text = std::fs::read_to_string(ORIGINAL_FIXTURE).unwrap();
    let mut patch = oxurack_core::deserialize_patch(&text).unwrap();
    let tm = patch
        .modules
        .iter_mut()
        .find(|module| module.instance_name == "tm_main")
        .unwrap();
    tm.parameters.insert(
        "write_mode".into(),
        ParameterValue::String("force_one".into()),
    );
    tm.parameters
        .insert("volts_weight_1".into(), ParameterValue::Float(0.0));
    tm.parameters
        .insert("volts_weight_2".into(), ParameterValue::Float(0.5));
    tm.parameters
        .insert("volts_weight_3".into(), ParameterValue::Float(0.25));
    tm.parameters
        .insert("volts_weight_4".into(), ParameterValue::Float(0.75));
    tm.parameters
        .insert("volts_weight_5".into(), ParameterValue::Float(0.0));
    for cable in &mut patch.cables {
        if cable.source == ("tm_main".into(), "note".into())
            && cable.target == ("midi_main".into(), "note".into())
        {
            cable.source.1 = "volts_note".into();
        }
        if cable.source == ("tm_main".into(), "gate".into())
            && cable.target == ("midi_main".into(), "gate".into())
        {
            cable.source.1 = "pulse_2_4".into();
        }
    }
    patch
}

fn temp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "oxurack-expanders-{}-{name}.ron",
        std::process::id()
    ))
}

fn run(rack: &mut Oxurack, samples: usize) -> Vec<(u64, [u8; 3])> {
    let mut events = Vec::new();
    for _ in 0..samples {
        assert_eq!(rack.advance_samples(1).unwrap(), 1);
        let drained: Vec<_> = rack.drain_midi().collect();
        for event in drained {
            events.push((event.sample, event.message.to_bytes()));
            rack.record_scope_midi(event, MidiDelivery::Generated);
        }
    }
    events
}

fn signal(rack: &Oxurack, sample: u64, selection: usize) -> Value {
    rack.scope()
        .unwrap()
        .records()
        .find_map(|record| match record {
            ScopeRecord::Signal {
                sample: actual,
                selection: index,
                value,
            } if *actual == sample && *index == selection => Some(*value),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing Scope signal at sample {sample}, selection {selection}"))
}

fn configure(rack: &mut Oxurack) {
    rack.configure_scope(
        &[
            "register_bits",
            "dac_byte",
            "note",
            "note_valid",
            "velocity",
            "velocity_valid",
            "pulse_2_4",
            "pulse_stage_7",
            "volts",
            "volts_note",
            "volts_note_valid",
        ]
        .map(|port| ScopeSelector::new("tm_main", port)),
        20_000,
    )
    .unwrap();
}

#[test]
fn public_fixture_has_literal_pulses_volts_midi_and_saved_weights() {
    let mut rack = rack();
    configure(&mut rack);
    assert_eq!(
        rack.parameter("tm_main", "volts_weight_1").unwrap(),
        ParameterValue::Float(1.0)
    );
    assert_eq!(
        rack.parameter("tm_main", "volts_weight_2").unwrap(),
        ParameterValue::Float(0.5)
    );
    assert_eq!(
        rack.parameter("tm_main", "volts_weight_3").unwrap(),
        ParameterValue::Float(0.25)
    );
    assert_eq!(
        rack.parameter("tm_main", "volts_weight_4").unwrap(),
        ParameterValue::Float(0.75)
    );
    assert_eq!(
        rack.parameter("tm_main", "volts_weight_5").unwrap(),
        ParameterValue::Float(0.0)
    );
    rack.set_parameter(
        "tm_main",
        "write_mode",
        ParameterValue::String("force_one".into()),
    )
    .unwrap();
    rack.start();
    let events = run(&mut rack, 600);
    assert_eq!(
        events,
        vec![
            (376, [0x90, 60, 79]),
            (501, [0x80, 60, 0]),
            (501, [0x90, 60, 31]),
        ],
        "the actual 2&4 gate and Volts-derived note route must match the literal MIDI oracle",
    );
    let literals = [
        (1, 0x4839_u16, 0.35_f32, Some(55_u8)),
        (126, 0x9073, 0.30, Some(55)),
        (251, 0x20e7, 0.35, Some(55)),
        (376, 0x41cf, 0.50, Some(60)),
        (501, 0x839f, 0.50, Some(60)),
    ];
    for (sample, word, raw, note) in literals {
        let expected_volts = match sample {
            1 => 0x3eb33333,
            126 => 0x3e99999a,
            251 => 0x3eb33333,
            376 | 501 => 0x3f000000,
            _ => unreachable!(),
        };
        assert_eq!(signal(&rack, sample, 0), Value::Raw(word));
        assert_eq!(signal(&rack, sample, 8), Value::Float(raw));
        assert_eq!(
            signal(&rack, sample, 8),
            Value::Float(f32::from_bits(expected_volts))
        );
        assert_eq!(
            signal(&rack, sample, 9),
            Value::Raw(u16::from(note.unwrap()))
        );
        assert_eq!(signal(&rack, sample, 10), Value::Gate(true));
    }
    for (sample, expected) in [
        (1, false),
        (126, false),
        (251, false),
        (376, true),
        (501, true),
    ] {
        assert_eq!(signal(&rack, sample, 6), Value::Gate(expected));
    }
    // At sample 251 bit 6 is high although the actual 2&4 conjunction is low.
    assert_eq!(signal(&rack, 251, 7), Value::Gate(true));
    assert_eq!(signal(&rack, 251, 6), Value::Gate(false));

    rack.stop();
    rack.drain_midi().for_each(drop);
    let saved = temp("saved");
    rack.save_patch(&saved).unwrap();
    let snapshot = oxurack_core::load_patch_from_file(&saved).unwrap();
    let tm = snapshot
        .modules
        .iter()
        .find(|module| module.instance_name == "tm_main")
        .unwrap();
    for (name, expected) in [
        ("volts_weight_1", 1.0),
        ("volts_weight_2", 0.5),
        ("volts_weight_3", 0.25),
        ("volts_weight_4", 0.75),
        ("volts_weight_5", 0.0),
    ] {
        assert_eq!(
            tm.parameters.get(name),
            Some(&ParameterValue::Float(expected))
        );
    }
    rack.unload_patch().unwrap();
    rack.drain_midi().for_each(drop);
    std::fs::remove_file(saved).unwrap();
}

#[test]
fn live_weight_edit_preserves_main_outputs_and_invalid_edits_are_atomic() {
    let mut subject = rack();
    let mut control = rack();
    configure(&mut subject);
    configure(&mut control);
    for candidate in [&mut subject, &mut control] {
        candidate
            .set_parameter(
                "tm_main",
                "write_mode",
                ParameterValue::String("force_one".into()),
            )
            .unwrap();
        candidate.start();
    }
    let _ = run(&mut subject, 400);
    let _ = run(&mut control, 400);
    let before = subject.snapshot_patch().unwrap();
    assert!(
        subject
            .set_parameter("tm_main", "volts_weight_1", ParameterValue::Float(f32::NAN))
            .is_err()
    );
    assert_eq!(subject.snapshot_patch().unwrap(), before);
    assert_eq!(subject.sample_time(), control.sample_time());
    subject
        .set_parameter("tm_main", "volts_weight_1", ParameterValue::Float(0.0))
        .unwrap();
    assert_eq!(
        subject.parameter("tm_main", "volts_weight_1").unwrap(),
        ParameterValue::Float(0.0)
    );
    let subject_events = run(&mut subject, 200);
    let control_events = run(&mut control, 200);
    assert_eq!(
        subject_events,
        vec![(501, [0x80, 60, 0]), (501, [0x90, 55, 31])]
    );
    assert_eq!(
        control_events,
        vec![(501, [0x80, 60, 0]), (501, [0x90, 60, 31])]
    );
    assert_eq!(signal(&subject, 501, 0), signal(&control, 501, 0));
    assert_eq!(signal(&subject, 501, 1), signal(&control, 501, 1));
    assert_eq!(signal(&subject, 501, 4), signal(&control, 501, 4));
    assert_eq!(signal(&subject, 501, 8), Value::Float(0.3));
    assert_eq!(signal(&subject, 501, 9), Value::Raw(55));
    subject.stop();
    control.stop();
    subject.drain_midi().for_each(drop);
    control.drain_midi().for_each(drop);
    subject.unload_patch().unwrap();
    control.unload_patch().unwrap();
    subject.drain_midi().for_each(drop);
    control.drain_midi().for_each(drop);
}

#[test]
fn public_rewire_uses_stage_seven_and_module_removal_releases_voice() {
    let mut subject = rack();
    let mut control = rack();
    configure(&mut subject);
    configure(&mut control);
    for candidate in [&mut subject, &mut control] {
        candidate
            .set_parameter(
                "tm_main",
                "write_mode",
                ParameterValue::String("force_one".into()),
            )
            .unwrap();
        candidate.start();
    }
    assert!(run(&mut subject, 200).is_empty());
    assert!(run(&mut control, 200).is_empty());
    subject
        .unpatch(("tm_main", "pulse_2_4"), ("midi_main", "gate"), 0)
        .unwrap();
    subject
        .patch(("tm_main", "pulse_stage_7"), ("midi_main", "gate"), None)
        .unwrap();
    let subject_events = run(&mut subject, 177);
    let control_events = run(&mut control, 177);
    assert_eq!(subject_events.first(), Some(&(251, [0x90, 55, 103])));
    assert!(control_events.first().is_some_and(|event| event.0 == 376));
    assert_eq!(signal(&subject, 251, 7), Value::Gate(true));
    assert_eq!(signal(&subject, 251, 6), Value::Gate(false));
    assert!(
        subject_events.iter().any(|(sample, message)| *sample == 251
            && message[0] & 0xf0 == 0x90
            && message[1] == 55)
    );
    assert!(
        control_events.iter().any(|(sample, message)| *sample == 376
            && message[0] & 0xf0 == 0x90
            && message[1] == 60)
    );

    subject.stop();
    control.stop();
    assert!(subject.drain_midi().next().is_none());
    assert!(control.drain_midi().next().is_none());
    subject.remove_module("midi_main").unwrap();
    assert_eq!(
        subject
            .drain_midi()
            .map(|event| (event.sample, event.message.to_bytes()))
            .collect::<Vec<_>>(),
        vec![
            (377, [0x80, 60, 0]),
            (377, [0xb0, 123, 0]),
            (377, [0xb0, 120, 0])
        ],
    );
    control.unload_patch().unwrap();
    control.drain_midi().for_each(drop);
    subject.unload_patch().unwrap();
    subject.drain_midi().for_each(drop);
}

#[test]
fn saved_expander_patch_replays_in_a_fresh_process_against_original_patch() {
    const CHILD_ENV: &str = "OXURACK_EXPANDERS_CHILD_PATCH";
    const CHILD_MARKER: &str = "EXPANDER_CHILD_TRACE=";
    const SAMPLES: usize = 1_000;
    let mut subject = rack();
    configure(&mut subject);

    if let Ok(saved_path) = std::env::var(CHILD_ENV) {
        let mut child = rack_from(Path::new(&saved_path));
        configure(&mut child);
        let (events, records) = capture(&mut child, SAMPLES);
        println!("{CHILD_MARKER}{events:?}|{records:?}");
        child.unload_patch().unwrap();
        child.drain_midi().for_each(drop);
        return;
    }

    subject
        .set_parameter(
            "tm_main",
            "write_mode",
            ParameterValue::String("force_one".into()),
        )
        .unwrap();
    subject
        .set_parameter("tm_main", "volts_weight_1", ParameterValue::Float(0.0))
        .unwrap();
    let saved = temp("fresh-process");
    subject.save_patch(&saved).unwrap();
    let (saved_events, saved_records) = capture(&mut subject, SAMPLES);

    // Build the expected content from the shipped original LFO Patch and its
    // two explicit cable edits, independently of the saved expander fixture.
    let original = independent_original_patch();
    let expected_path = temp("independent-original");
    oxurack_core::save_patch_to_file(&original, &expected_path).unwrap();
    let mut expected = rack_from(&expected_path);
    configure(&mut expected);
    let (expected_events, expected_records) = capture(&mut expected, SAMPLES);
    assert_eq!(saved_events, expected_events);
    assert_eq!(saved_records, expected_records);
    assert!(
        saved_records.len() > 1_000,
        "Scope includes signals and MIDI witnesses"
    );

    let output = Command::new(std::env::current_exe().unwrap())
        .arg("--exact")
        .arg("saved_expander_patch_replays_in_a_fresh_process_against_original_patch")
        .arg("--nocapture")
        .env(CHILD_ENV, &saved)
        .output()
        .expect("fresh test process starts");
    assert!(
        output.status.success(),
        "child failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let child_line = stdout
        .lines()
        .find(|line| line.starts_with(CHILD_MARKER))
        .unwrap_or_else(|| panic!("missing child trace in {stdout}"));
    assert_eq!(
        &child_line[CHILD_MARKER.len()..],
        format!("{expected_events:?}|{expected_records:?}"),
        "fresh process must replay the complete independent Patch trace and Scope population",
    );

    subject.unload_patch().unwrap();
    expected.unload_patch().unwrap();
    subject.drain_midi().for_each(drop);
    expected.drain_midi().for_each(drop);
    std::fs::remove_file(saved).unwrap();
    std::fs::remove_file(expected_path).unwrap();
}

#[test]
fn old_lfo_patch_defaults_and_persists_all_five_volts_weights() {
    let mut legacy = rack_from(Path::new(ORIGINAL_FIXTURE));
    assert_eq!(
        legacy.parameter("tm_main", "volts_weight_1").unwrap(),
        ParameterValue::Float(1.0)
    );
    assert_eq!(
        legacy.parameter("tm_main", "volts_weight_5").unwrap(),
        ParameterValue::Float(1.0)
    );
    let saved = temp("legacy-defaults");
    legacy.save_patch(&saved).unwrap();
    let snapshot = oxurack_core::load_patch_from_file(&saved).unwrap();
    let tm = snapshot
        .modules
        .iter()
        .find(|module| module.instance_name == "tm_main")
        .unwrap();
    for index in 1..=5 {
        assert_eq!(
            tm.parameters.get(&format!("volts_weight_{index}")),
            Some(&ParameterValue::Float(1.0))
        );
    }
    legacy.unload_patch().unwrap();
    legacy.drain_midi().for_each(drop);
    std::fs::remove_file(saved).unwrap();
}
