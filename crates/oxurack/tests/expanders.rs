use oxurack::{
    MidiDelivery, MidiOutModule, ObservationStart, Oxurack, ParameterValue, Patch, ScopeRecord,
    ScopeSelector, SimulationDriver, Value,
};
use oxurack_mod_clock::ClockModule;
use oxurack_mod_lfo::LfoModule;
use oxurack_mod_turingmachine::TuringMachineModule;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/patches/turing-machine-expanders.ron"
);
const ORIGINAL_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/patches/turing-machine-lfo.ron"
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
        .insert("volts_weight_1".into(), ParameterValue::Float(1.0));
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
        if cable.source == ("tm_main".into(), "note_valid".into())
            && cable.target == ("midi_main".into(), "note_valid".into())
        {
            cable.source.1 = "volts_note_valid".into();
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
        50_000,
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
fn failed_public_weight_edits_preserve_live_state_and_full_continuation() {
    let cases = [
        ("volts_weight_1", ParameterValue::Float(f32::NAN)),
        ("volts_weight_2", ParameterValue::Int(0)),
        ("volts_weight_3", ParameterValue::Float(-f32::EPSILON)),
        ("volts_weight_4", ParameterValue::Float(f32::INFINITY)),
        ("volts_weight_5", ParameterValue::Float(1.0 + f32::EPSILON)),
        ("volts_weight_5", ParameterValue::Float(f32::NEG_INFINITY)),
    ];
    for (parameter, invalid) in cases {
        let mut subject = rack();
        let mut control = rack();
        for candidate in [&mut subject, &mut control] {
            candidate
                .configure_scope(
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
                    50_000,
                )
                .unwrap();
            candidate
                .set_parameter(
                    "tm_main",
                    "write_mode",
                    ParameterValue::String("force_one".into()),
                )
                .unwrap();
            candidate.start();
        }
        let warm_subject = run(&mut subject, 400);
        let warm_control = run(&mut control, 400);
        assert_eq!(warm_subject, warm_control, "{parameter}: warmup MIDI");
        assert_eq!(warm_subject.first(), Some(&(376, [0x90, 60, 79])));
        assert_eq!(
            warm_subject.len(),
            1,
            "{parameter}: exact warmup MIDI count"
        );
        let snapshot = subject.snapshot_patch().unwrap();
        let patch_info = subject.patch_info().unwrap();
        let time = subject.sample_time();
        let before_records: Vec<_> = subject.scope().unwrap().records().cloned().collect();
        let before_overwritten = subject.scope().unwrap().overwritten();
        let configured: Vec<_> = (1..=5)
            .map(|index| {
                subject
                    .parameter("tm_main", &format!("volts_weight_{index}"))
                    .unwrap()
            })
            .collect();
        let mut cursor = subject.observe(ObservationStart::Now).unwrap();

        assert!(
            subject
                .set_parameter("tm_main", parameter, invalid)
                .is_err()
        );
        assert_eq!(subject.snapshot_patch().unwrap(), snapshot, "{parameter}");
        assert_eq!(subject.patch_info().unwrap(), patch_info, "{parameter}");
        assert_eq!(subject.sample_time(), time, "{parameter}");
        assert_eq!(
            (1..=5)
                .map(|index| subject
                    .parameter("tm_main", &format!("volts_weight_{index}"))
                    .unwrap())
                .collect::<Vec<_>>(),
            configured,
            "{parameter}: configured getter values"
        );
        assert_eq!(subject.drain_midi().count(), 0, "{parameter}: no ack MIDI");
        assert_eq!(
            subject
                .scope()
                .unwrap()
                .records()
                .cloned()
                .collect::<Vec<_>>(),
            before_records,
            "{parameter}: no Scope append"
        );
        assert_eq!(subject.scope().unwrap().overwritten(), before_overwritten);
        let page = subject
            .read_observations(&mut cursor, NonZeroUsize::new(64).unwrap())
            .unwrap();
        assert!(page.gap.is_none(), "{parameter}: no observer gap");
        assert!(page.records.is_empty(), "{parameter}: no observation ack");

        let continued_subject = run(&mut subject, 1000);
        let continued_control = run(&mut control, 1000);
        assert!(!continued_subject.is_empty(), "{parameter}: MIDI witness");
        assert_eq!(
            continued_subject.len(),
            16,
            "{parameter}: exact continuation MIDI count"
        );
        assert_eq!(
            continued_subject, continued_control,
            "{parameter}: all MIDI"
        );
        assert_eq!(subject.sample_time(), control.sample_time(), "{parameter}");
        let subject_records: Vec<_> = subject.scope().unwrap().records().cloned().collect();
        let control_records: Vec<_> = control.scope().unwrap().records().cloned().collect();
        assert_eq!(subject_records, control_records, "{parameter}: full Scope");
        assert_eq!(
            subject_records
                .iter()
                .filter(|r| matches!(r, ScopeRecord::Signal { .. }))
                .count(),
            11 * 1400,
            "{parameter}: full signal population"
        );
        assert_eq!(
            subject_records
                .iter()
                .filter(|r| matches!(r, ScopeRecord::Midi { .. }))
                .count(),
            17,
            "{parameter}: full generated MIDI population"
        );
        assert_eq!(
            subject_records.len(),
            15_417,
            "{parameter}: exact Scope population"
        );
        assert_eq!(subject.scope().unwrap().overwritten(), 0);
        assert_eq!(control.scope().unwrap().overwritten(), 0);
        subject.stop();
        control.stop();
        subject.unload_patch().unwrap();
        control.unload_patch().unwrap();
        subject.drain_midi().for_each(drop);
        control.drain_midi().for_each(drop);
    }
}

#[test]
fn saved_expander_patch_replays_in_a_fresh_process_against_original_patch() {
    const CHILD_ENV: &str = "OXURACK_EXPANDERS_CHILD_PATCH";
    const CHILD_MARKER: &str = "EXPANDER_CHILD_TRACE=";
    const WARMUP: usize = 400;
    const CONTINUATION: usize = 1000;
    const FRESH_SAMPLES: usize = 2000;

    if let Ok(saved_path) = std::env::var(CHILD_ENV) {
        let mut child = rack_from(Path::new(&saved_path));
        configure(&mut child);
        let (events, records) = capture(&mut child, FRESH_SAMPLES);
        println!("{CHILD_MARKER}{events:?}|{records:?}");
        child.unload_patch().unwrap();
        child.drain_midi().for_each(drop);
        return;
    }

    let mut subject = rack();
    configure(&mut subject);
    subject
        .set_parameter(
            "tm_main",
            "write_mode",
            ParameterValue::String("force_one".into()),
        )
        .unwrap();

    let initial = independent_original_patch();
    let initial_path = temp("independent-original-initial");
    oxurack_core::save_patch_to_file(&initial, &initial_path).unwrap();
    let mut positive = rack_from(&initial_path);
    let mut negative = rack_from(&initial_path);
    configure(&mut positive);
    configure(&mut negative);
    for candidate in [&mut subject, &mut positive, &mut negative] {
        candidate.start();
    }

    let warm_subject = run(&mut subject, WARMUP);
    let warm_positive = run(&mut positive, WARMUP);
    let warm_negative = run(&mut negative, WARMUP);
    assert_eq!(warm_subject, warm_positive);
    assert_eq!(warm_subject, warm_negative);
    assert_eq!(warm_subject, vec![(376, [0x90, 60, 79])]);
    assert_eq!(subject.sample_time().completed_samples(), 400);

    subject
        .set_parameter("tm_main", "volts_weight_1", ParameterValue::Float(0.0))
        .unwrap();
    positive
        .set_parameter("tm_main", "volts_weight_1", ParameterValue::Float(0.0))
        .unwrap();
    assert_eq!(
        subject.parameter("tm_main", "volts_weight_1").unwrap(),
        ParameterValue::Float(0.0)
    );
    assert_eq!(
        positive.parameter("tm_main", "volts_weight_1").unwrap(),
        ParameterValue::Float(0.0)
    );
    assert_eq!(
        negative.parameter("tm_main", "volts_weight_1").unwrap(),
        ParameterValue::Float(1.0)
    );

    let before_time = subject.sample_time();
    let before_scope: Vec<_> = subject.scope().unwrap().records().cloned().collect();
    let before_overwritten = subject.scope().unwrap().overwritten();
    let before_snapshot = subject.snapshot_patch().unwrap();
    let before_info = subject.patch_info().unwrap();
    assert_eq!(subject.drain_midi().count(), 0);
    let saved = temp("played-save-at-400");
    subject.save_patch(&saved).unwrap();
    assert_eq!(
        subject.sample_time(),
        before_time,
        "save does not advance time"
    );
    assert_eq!(subject.snapshot_patch().unwrap(), before_snapshot);
    assert_eq!(subject.patch_info().unwrap(), before_info);
    assert_eq!(
        subject
            .scope()
            .unwrap()
            .records()
            .cloned()
            .collect::<Vec<_>>(),
        before_scope,
        "save does not advance Scope"
    );
    assert_eq!(subject.scope().unwrap().overwritten(), before_overwritten);
    assert_eq!(
        subject.drain_midi().count(),
        0,
        "save has no MIDI acknowledgement"
    );

    let saved_patch = oxurack_core::load_patch_from_file(&saved).unwrap();
    let mut independent_intent = rack_from(&initial_path);
    independent_intent
        .set_parameter(
            "tm_main",
            "write_mode",
            ParameterValue::String("force_one".into()),
        )
        .unwrap();
    independent_intent
        .set_parameter("tm_main", "volts_weight_1", ParameterValue::Float(0.0))
        .unwrap();
    let mut expected = independent_intent.snapshot_patch().unwrap();
    assert_eq!(
        saved_patch, expected,
        "saved live configuration matches independent intent"
    );
    assert_eq!(saved_patch.master_seed, initial.master_seed);
    let saved_tm = saved_patch
        .modules
        .iter()
        .find(|module| module.instance_name == "tm_main")
        .unwrap();
    assert_eq!(
        saved_tm.parameters["engine_version"],
        ParameterValue::String("mk2-v1".into())
    );
    assert_eq!(
        saved_tm.parameters["write_mode"],
        ParameterValue::String("force_one".into())
    );
    for (index, weight) in [0.0, 0.5, 0.25, 0.75, 0.0].into_iter().enumerate() {
        assert_eq!(
            saved_tm.parameters[&format!("volts_weight_{}", index + 1)],
            ParameterValue::Float(weight)
        );
        assert_eq!(
            subject
                .parameter("tm_main", &format!("volts_weight_{}", index + 1))
                .unwrap(),
            ParameterValue::Float(weight)
        );
    }
    assert!(saved_patch.cables.iter().any(|cable| {
        cable.source == ("tm_main".into(), "volts_note".into())
            && cable.target == ("midi_main".into(), "note".into())
    }));
    assert!(saved_patch.cables.iter().any(|cable| {
        cable.source == ("tm_main".into(), "volts_note_valid".into())
            && cable.target == ("midi_main".into(), "note_valid".into())
    }));
    assert!(saved_patch.cables.iter().any(|cable| {
        cable.source == ("tm_main".into(), "pulse_2_4".into())
            && cable.target == ("midi_main".into(), "gate".into())
    }));

    let continued_subject = run(&mut subject, CONTINUATION);
    let continued_positive = run(&mut positive, CONTINUATION);
    let continued_negative = run(&mut negative, CONTINUATION);
    assert_eq!(continued_subject, continued_positive);
    assert_eq!(continued_subject.first(), Some(&(501, [0x80, 60, 0])));
    assert_eq!(continued_subject.get(1), Some(&(501, [0x90, 55, 31])));
    assert_eq!(continued_subject.len(), 16);
    assert!(continued_negative.contains(&(501, [0x90, 60, 31])));
    assert_ne!(continued_subject, continued_negative);

    let subject_records: Vec<_> = subject.scope().unwrap().records().cloned().collect();
    let positive_records: Vec<_> = positive.scope().unwrap().records().cloned().collect();
    let negative_records: Vec<_> = negative.scope().unwrap().records().cloned().collect();
    assert_eq!(subject_records, positive_records);
    assert_ne!(subject_records, negative_records);
    assert_eq!(
        subject_records
            .iter()
            .filter(|r| matches!(r, ScopeRecord::Signal { .. }))
            .count(),
        11 * 1400
    );
    assert_eq!(
        subject_records
            .iter()
            .filter(|r| matches!(r, ScopeRecord::Midi { .. }))
            .count(),
        17
    );
    assert_eq!(subject_records.len(), 15_417);
    assert_eq!(positive_records.len(), 15_417);
    assert_eq!(negative_records.len(), 15_417);
    assert_eq!(subject.scope().unwrap().overwritten(), 0);
    assert_eq!(positive.scope().unwrap().overwritten(), 0);
    assert_eq!(negative.scope().unwrap().overwritten(), 0);

    let mut fresh_saved = rack_from(&saved);
    configure(&mut fresh_saved);
    let (fresh_events, fresh_records) = capture(&mut fresh_saved, FRESH_SAMPLES);
    let expected_path = temp("independent-original-final-weight");
    expected
        .modules
        .iter_mut()
        .find(|module| module.instance_name == "tm_main")
        .unwrap()
        .parameters
        .insert("volts_weight_1".into(), ParameterValue::Float(0.0));
    oxurack_core::save_patch_to_file(&expected, &expected_path).unwrap();
    let mut reference = rack_from(&expected_path);
    configure(&mut reference);
    let (reference_events, reference_records) = capture(&mut reference, FRESH_SAMPLES);
    assert_eq!(fresh_events.len(), 25);
    assert_eq!(fresh_events, reference_events);
    assert_eq!(fresh_events.first(), Some(&(376, [0x90, 55, 79])));
    assert_eq!(fresh_records, reference_records);
    assert_eq!(
        fresh_records
            .iter()
            .filter(|r| matches!(r, ScopeRecord::Signal { .. }))
            .count(),
        22_000
    );
    assert_eq!(
        fresh_records
            .iter()
            .filter(|r| matches!(r, ScopeRecord::Midi { .. }))
            .count(),
        25
    );
    assert_eq!(fresh_records.len(), 22_025);
    assert_eq!(fresh_saved.scope().unwrap().overwritten(), 0);
    assert_eq!(reference.scope().unwrap().overwritten(), 0);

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
        format!("{fresh_events:?}|{fresh_records:?}"),
        "child loads actual saved bytes at sample zero and matches full 2000-sample reference"
    );

    for candidate in [
        &mut subject,
        &mut positive,
        &mut negative,
        &mut fresh_saved,
        &mut reference,
    ] {
        candidate.stop();
        candidate.unload_patch().unwrap();
        candidate.drain_midi().for_each(drop);
    }
    std::fs::remove_file(saved).unwrap();
    std::fs::remove_file(initial_path).unwrap();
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
