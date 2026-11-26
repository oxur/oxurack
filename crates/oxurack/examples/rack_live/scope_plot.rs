//! Frozen, bounded ASCII rendering for the private rack-live Scope command.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::Path;

use oxurack::{MidiDelivery, ScopeCapture, ScopeRecord, Value};
use oxurack_core::SampleTime;

const WIDTH: usize = 64;
const HEIGHT: usize = 7;
const MAX_SCALARS: usize = 4;
const MAX_NOTE_LANES: usize = 6;

#[derive(Clone, Copy, Debug, Default)]
struct Cell {
    min: f64,
    max: f64,
    count: u16,
    invalid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    delivery: u8,
    channel: u8,
    pitch: u8,
}

#[derive(Clone, Copy, Debug)]
struct Axis {
    start: u64,
    end: u64,
    first: usize,
    regressions: usize,
    excluded: usize,
}

fn sample(record: &ScopeRecord) -> Option<u64> {
    match record {
        ScopeRecord::Signal { sample, .. } => Some(*sample),
        ScopeRecord::Midi { event, .. } => Some(event.sample),
        _ => None,
    }
}

fn axis(capture: &ScopeCapture) -> Option<Axis> {
    let mut first = 0;
    let mut last = None;
    let mut minimum = u64::MAX;
    let mut maximum = 0;
    let mut regressions = 0;
    for (count, record) in capture.records().enumerate() {
        if let Some(value) = sample(record) {
            if last.is_some_and(|previous| value < previous) {
                first = count;
                regressions += 1;
                minimum = u64::MAX;
                maximum = 0;
            }
            minimum = minimum.min(value);
            maximum = maximum.max(value);
            last = Some(value);
        }
    }
    (last.is_some()).then(|| Axis {
        start: minimum.max(maximum.saturating_sub(1023)),
        end: maximum,
        first,
        regressions,
        excluded: first,
    })
}

fn x(sample: u64, axis: Axis) -> usize {
    let span = u128::from(axis.end) - u128::from(axis.start) + 1;
    let offset = u128::from(sample.saturating_sub(axis.start));
    ((offset * WIDTH as u128 / span).min((WIDTH - 1) as u128)) as usize
}

fn finite(value: Value) -> Option<(f64, &'static str)> {
    match value {
        Value::Float(v) if v.is_finite() => Some((f64::from(v), "float")),
        Value::Bipolar(v) if v.is_finite() => Some((f64::from(v), "bipolar")),
        Value::Gate(v) => Some((if v { 1.0 } else { 0.0 }, "gate")),
        Value::Raw(v) => Some((f64::from(v), "raw")),
        _ => None,
    }
}

fn expected(axis: Axis, bin: usize) -> u16 {
    let mut n = 0;
    let mut s = axis.start;
    loop {
        if x(s, axis) == bin {
            n += 1;
        }
        if s == axis.end {
            break;
        }
        s += 1;
    }
    n
}

fn coverage_marker(cell: Cell, wanted: u16) -> char {
    if cell.invalid {
        '!'
    } else if cell.count < wanted {
        '?'
    } else {
        ' '
    }
}

fn safe_label(text: &str, cap: usize) -> String {
    let mut out = String::new();
    let mut cut = false;
    for ch in text.chars() {
        let encoded = if ch.is_ascii_graphic() || ch == ' ' {
            ch.to_string()
        } else {
            format!("\\u{{{:X}}}", u32::from(ch))
        };
        if out.len() + encoded.len() > cap {
            cut = true;
            break;
        }
        out.push_str(&encoded);
    }
    if cut && cap > 0 {
        if out.len() == cap {
            out.pop();
        }
        out.push('~');
    }
    out
}

fn point(value: f64, min: f64, max: f64) -> usize {
    if min == max {
        return HEIGHT / 2;
    }
    let position = (max - value) / (max - min) * (HEIGHT - 1) as f64;
    position.round().clamp(0.0, (HEIGHT - 1) as f64) as usize
}

fn paint(cells: &[Cell; WIDTH], min: f64, max: f64) -> [[char; WIDTH]; HEIGHT] {
    let mut rows = [[' '; WIDTH]; HEIGHT];
    for (column, cell) in cells.iter().enumerate() {
        if cell.count == 0 || !min.is_finite() || !max.is_finite() {
            continue;
        }
        let low = point(cell.max, min, max);
        let high = point(cell.min, min, max);
        for row in rows.iter_mut().take(high + 1).skip(low) {
            row[column] = '*';
        }
    }
    rows
}

fn lane(
    capture: &ScopeCapture,
    axis: Axis,
    selector: usize,
    label: &str,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut cells = [Cell::default(); WIDTH];
    let mut type_name = "unknown";
    let mut global_min = f64::INFINITY;
    let mut global_max = f64::NEG_INFINITY;
    let mut invalid_count = 0usize;
    for record in capture.records().skip(axis.first) {
        if let ScopeRecord::Signal {
            sample,
            selection,
            value,
        } = *record
        {
            if selection != selector || sample < axis.start || sample > axis.end {
                continue;
            }
            let cell = &mut cells[x(sample, axis)];
            match finite(value) {
                Some((number, kind)) => {
                    if type_name == "unknown" {
                        type_name = kind;
                    }
                    if type_name != kind {
                        cell.invalid = true;
                        invalid_count += 1;
                        continue;
                    }
                    if cell.count == 0 {
                        cell.min = number;
                        cell.max = number;
                    } else {
                        cell.min = cell.min.min(number);
                        cell.max = cell.max.max(number);
                    }
                    cell.count += 1;
                    global_min = global_min.min(number);
                    global_max = global_max.max(number);
                }
                None => {
                    cell.invalid = true;
                    invalid_count += 1;
                }
            }
        }
    }
    let (scale_min, scale_max) = if type_name == "gate" {
        (0.0, 1.0)
    } else {
        (global_min, global_max)
    };
    let min_text = if global_min.is_finite() {
        format!("{global_min:.4e}")
    } else {
        "none".into()
    };
    let max_text = if global_max.is_finite() {
        format!("{global_max:.4e}")
    } else {
        "none".into()
    };
    writeln!(out, "{label}")?;
    writeln!(
        out,
        "type={type_name} min={min_text} max={max_text} invalid={invalid_count}"
    )?;
    let rows = paint(&cells, scale_min, scale_max);
    for line in rows {
        writeln!(out, "{}", line.iter().collect::<String>())?;
    }
    let mut coverage = [' '; WIDTH];
    for (i, cell) in cells.iter().enumerate() {
        let want = expected(axis, i);
        coverage[i] = coverage_marker(*cell, want);
    }
    writeln!(out, "{}", coverage.iter().collect::<String>())
}

fn midi_key(delivery: MidiDelivery, status: u8, pitch: u8) -> Option<Key> {
    let delivery = match delivery {
        MidiDelivery::Generated => 0,
        MidiDelivery::Sent => 1,
        _ => return None,
    };
    Some(Key {
        delivery,
        channel: status & 0x0f,
        pitch,
    })
}

fn note_lane(capture: &ScopeCapture, axis: Axis, key: Key, out: &mut impl Write) -> io::Result<()> {
    let mut marks = [' '; WIDTH];
    let mut active: Option<(u64, bool)> = None;
    let mut retriggers = 0usize;
    for record in capture.records().skip(axis.first) {
        let ScopeRecord::Midi { event, delivery } = *record else {
            continue;
        };
        let [status, data1, data2] = event.message.to_bytes();
        let family = status & 0xf0;
        if family == 0xb0
            && matches!(data1, 120 | 123)
            && (status & 0x0f) == key.channel
            && midi_key(delivery, 0x90 | key.channel, key.pitch) == Some(key)
        {
            match active.take() {
                Some((on, left_cropped)) if event.sample >= axis.start => {
                    let start = x(on, axis);
                    let end = x(event.sample, axis);
                    if left_cropped {
                        marks[start] = '<';
                    }
                    for mark in marks.iter_mut().take(end).skip(start) {
                        if *mark == ' ' {
                            *mark = '-';
                        }
                    }
                    marks[end] = 'c';
                }
                _ => {}
            }
            continue;
        }
        if !matches!(family, 0x80 | 0x90)
            || data1 != key.pitch
            || (status & 0x0f) != key.channel
            || midi_key(delivery, status, data1) != Some(key)
        {
            continue;
        }
        let is_on = family == 0x90 && data2 > 0;
        let col = x(event.sample, axis);
        if is_on {
            let mut retriggered = false;
            match active.take() {
                Some((on, left_cropped)) if event.sample >= axis.start => {
                    let start = x(on, axis);
                    if left_cropped {
                        marks[start] = '<';
                    }
                    for mark in marks.iter_mut().take(col).skip(start) {
                        if *mark == ' ' {
                            *mark = '-';
                        }
                    }
                    marks[col] = '!';
                    retriggers += 1;
                    retriggered = true;
                }
                _ => {}
            }
            active = Some((event.sample, event.sample < axis.start));
            if event.sample >= axis.start && !retriggered {
                marks[col] = '[';
            }
        } else if let Some((on, left_cropped)) = active.take() {
            if event.sample >= axis.start {
                let start = x(on, axis);
                if left_cropped {
                    marks[start] = '<';
                }
                for mark in marks.iter_mut().take(col).skip(start) {
                    if *mark == ' ' {
                        *mark = '-';
                    }
                }
                marks[col] = if start == col { '|' } else { ']' };
            }
        } else if event.sample >= axis.start {
            marks[col] = '?';
        }
    }
    if let Some((on, left_cropped)) = active {
        let end = x(axis.end, axis);
        let start = x(on, axis);
        if left_cropped {
            marks[start] = '<';
        }
        for mark in marks.iter_mut().take(end + 1).skip(start) {
            if *mark == ' ' {
                *mark = '-';
            }
        }
        marks[end] = '>';
    }
    let delivery = if key.delivery == 0 { "G" } else { "S" };
    writeln!(
        out,
        "note {delivery} ch{} {}",
        key.channel + 1,
        note_name(key.pitch)
    )?;
    writeln!(out, "r={retriggers}")?;
    writeln!(out, "{}", marks.iter().collect::<String>())
}

fn note_name(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(note % 12)],
        i16::from(note / 12) - 1
    )
}

pub(super) fn write_view(
    writer: &mut impl Write,
    patch: &Path,
    time: SampleTime,
    capture: &ScopeCapture,
) -> io::Result<()> {
    let mut frame = Vec::new();
    writeln!(
        frame,
        "Scope {}",
        safe_label(&patch.display().to_string(), 58)
    )?;
    writeln!(frame, "completed_samples={}", time.completed_samples())?;
    writeln!(
        frame,
        "capacity={} retained={}",
        capture.capacity(),
        capture.records().count()
    )?;
    writeln!(frame, "overwritten_records={}", capture.overwritten())?;
    let Some(axis) = axis(capture) else {
        writeln!(frame, "empty capture; no sample axis")?;
        writeln!(
            frame,
            "limits: mixed FIFO may start mid-sample/note; resets may be undetected"
        )?;
        return bounded_write(writer, frame);
    };
    writeln!(frame, "axis={}..{} window<=1024", axis.start, axis.end)?;
    writeln!(
        frame,
        "regressions={} excluded_records={}",
        axis.regressions, axis.excluded
    )?;
    let selectors = capture.selectors();
    for (i, selector) in selectors.iter().take(MAX_SCALARS).enumerate() {
        let label = safe_label(&format!("{i} {}.{}", selector.module, selector.port), 38);
        lane(capture, axis, i, &label, &mut frame)?;
    }
    if selectors.len() > MAX_SCALARS {
        writeln!(
            frame,
            "omitted scalar selectors={}",
            selectors.len() - MAX_SCALARS
        )?;
    }
    let mut keys = BTreeSet::new();
    let mut recent = Vec::new();
    let mut midi_count = 0usize;
    let mut non_note = 0usize;
    let mut invalid_wire = 0usize;
    let mut unsupported = 0usize;
    for record in capture.records().skip(axis.first) {
        if let ScopeRecord::Midi { event, delivery } = *record {
            midi_count += 1;
            let [status, data1, data2] = event.message.to_bytes();
            let family = status & 0xf0;
            if !(0x80..0xf0).contains(&status) || data1 > 0x7f || data2 > 0x7f {
                invalid_wire += 1;
            } else if family != 0x80 && family != 0x90 {
                non_note += 1;
            }
            if let (true, Some(key)) = (
                matches!(family, 0x80 | 0x90),
                midi_key(delivery, status, data1),
            ) {
                keys.insert(key);
            }
            if recent.len() == 6 {
                recent.remove(0);
            }
            recent.push(format!(
                "{}@{} {:02X} {:02X} {:02X}",
                if matches!(delivery, MidiDelivery::Generated) {
                    "G"
                } else {
                    "S"
                },
                event.sample,
                status,
                data1,
                data2
            ));
        } else if !matches!(record, ScopeRecord::Signal { .. }) {
            unsupported += 1;
        }
    }
    for key in keys.iter().take(MAX_NOTE_LANES) {
        note_lane(capture, axis, *key, &mut frame)?;
    }
    if keys.len() > MAX_NOTE_LANES {
        writeln!(frame, "omitted note lanes={}", keys.len() - MAX_NOTE_LANES)?;
    }
    for event in &recent {
        writeln!(frame, "event {}", event)?;
    }
    if midi_count > recent.len() {
        writeln!(frame, "omitted recent events={}", midi_count - recent.len())?;
    }
    writeln!(frame, "MIDI non-note={non_note} invalid={invalid_wire}")?;
    writeln!(frame, "unsupported records={unsupported}")?;
    writeln!(
        frame,
        "Gate 0..1; others native; * extrema; G=Generated S=Sent"
    )?;
    writeln!(
        frame,
        "[on ]off |=same-bin pair ?release >open !retrigger ccleanup <crop"
    )?;
    writeln!(
        frame,
        "G=Generated S=Sent; software accepted, not hardware/sound; < crop keeps onset"
    )?;
    writeln!(
        frame,
        "limits: mixed FIFO may start mid-sample/note; resets may be undetected"
    )?;
    writeln!(
        frame,
        "overwritten counts records; clear/reselect drops prior history"
    )?;
    bounded_write(writer, frame)
}

fn bounded_write(writer: &mut impl Write, frame: Vec<u8>) -> io::Result<()> {
    let text = std::str::from_utf8(&frame)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Scope frame is not UTF-8"))?;
    let lines = text.lines().count();
    if lines > 80
        || frame.len() > 12_000
        || text.lines().any(|line| line.len() > 80 || !line.is_ascii())
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Scope frame exceeds its ASCII geometry",
        ));
    }
    writer.write_all(&frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxurack::{Oxurack, ParameterValue, ScopeSelector, SimulationDriver};
    use oxurack_core::MidiMessage;

    fn empty_capture() -> Oxurack {
        let mut rack = Oxurack::new();
        rack.try_install::<oxurack_mod_clock::ClockModule>()
            .unwrap();
        rack.try_install::<oxurack_mod_lfo::LfoModule>().unwrap();
        rack.try_install::<oxurack_mod_turingmachine::TuringMachineModule>()
            .unwrap();
        rack.try_install::<oxurack_mod_midiout::MidiOutModule>()
            .unwrap();
        let patch =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/patches/turing-machine-lfo.ron");
        rack.load_patch(&patch).unwrap();
        rack.configure_scope(&[], 128).unwrap();
        rack
    }

    fn midi(rack: &mut Oxurack, sample: u64, delivery: MidiDelivery, message: MidiMessage) {
        rack.record_scope_midi(
            oxurack::MidiOutputEvent {
                sample,
                message: message.to_wire().unwrap(),
            },
            delivery,
        );
    }

    #[test]
    fn shared_axis_maps_samples_and_keeps_same_bin_extrema() {
        let a = Axis {
            start: 0,
            end: 1023,
            first: 0,
            regressions: 0,
            excluded: 0,
        };
        assert_eq!(
            [0, 15, 16, 511, 512, 1023].map(|v| x(v, a)),
            [0, 0, 1, 31, 32, 63]
        );
        let huge = Axis {
            start: u64::MAX - 1023,
            end: u64::MAX,
            first: 0,
            regressions: 0,
            excluded: 0,
        };
        assert_eq!(x(u64::MAX, huge), 63);
        assert_eq!(expected(a, 0), 16);
        assert_eq!(expected(a, 1), 16);
    }

    #[test]
    fn pulse_extrema_native_units_and_invalid_coverage_are_literal() {
        let axis = Axis {
            start: 0,
            end: 1023,
            first: 0,
            regressions: 0,
            excluded: 0,
        };
        let mut gates = [Cell::default(); WIDTH];
        for sample in 0..1024_u64 {
            let value = if sample == 17 { 1.0 } else { 0.0 };
            let cell = &mut gates[x(sample, axis)];
            if cell.count == 0 {
                cell.min = value;
                cell.max = value;
            } else {
                cell.min = cell.min.min(value);
                cell.max = cell.max.max(value);
            }
            cell.count += 1;
        }
        let gate_rows = paint(&gates, 0.0, 1.0);
        assert_eq!(gates[1].min, 0.0);
        assert_eq!(gates[1].max, 1.0);
        assert_eq!(gate_rows[0][1], '*');
        assert_eq!(gate_rows[6][1], '*');
        let mut floats = [Cell::default(); WIDTH];
        for value in [-3.0_f64, 5.0] {
            let cell = &mut floats[1];
            if cell.count == 0 {
                cell.min = value;
                cell.max = value;
            } else {
                cell.min = cell.min.min(value);
                cell.max = cell.max.max(value);
            }
            cell.count += 1;
        }
        assert_eq!((floats[1].min, floats[1].max), (-3.0, 5.0));
        assert_eq!(finite(Value::Raw(60)).unwrap().0, 60.0);
        assert_eq!(finite(Value::Raw(67)).unwrap().0, 67.0);
        assert!(finite(Value::Float(f32::NAN)).is_none());
        assert!(finite(Value::Float(f32::INFINITY)).is_none());
        assert!(finite(Value::Midi(MidiMessage::Clock)).is_none());
        assert_eq!(
            point(
                -f64::from(f32::MAX),
                -f64::from(f32::MAX),
                f64::from(f32::MAX)
            ),
            HEIGHT - 1
        );
        assert_eq!(
            point(
                f64::from(f32::MAX),
                -f64::from(f32::MAX),
                f64::from(f32::MAX)
            ),
            0
        );
        let mut partial = Cell {
            min: 1.0,
            max: 1.0,
            count: 15,
            invalid: false,
        };
        assert!(partial.count < expected(axis, 1));
        assert_eq!(coverage_marker(partial, expected(axis, 1)), '?');
        partial.invalid = true;
        assert!(partial.invalid);
        assert_eq!(coverage_marker(partial, expected(axis, 1)), '!');
    }

    #[test]
    fn live_frame_is_ascii_bounded_and_surfaces_retention_uncertainty() {
        let mut rack = Oxurack::new();
        rack.try_install::<oxurack_mod_clock::ClockModule>()
            .unwrap();
        rack.try_install::<oxurack_mod_lfo::LfoModule>().unwrap();
        rack.try_install::<oxurack_mod_turingmachine::TuringMachineModule>()
            .unwrap();
        rack.try_install::<oxurack_mod_midiout::MidiOutModule>()
            .unwrap();
        let patch =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/patches/turing-machine-lfo.ron");
        rack.load_patch(&patch).unwrap();
        rack.set_driver_mode(SimulationDriver::Manual);
        rack.configure_scope(&[ScopeSelector::new("lfo_main", "bipolar_out")], 4096)
            .unwrap();
        rack.set_parameter("lfo_main", "frequency_hz", ParameterValue::Float(1.0))
            .unwrap();
        rack.start();
        for _ in 0..1024 {
            rack.advance_samples(1).unwrap();
            let _ = rack.drain_midi().count();
        }
        rack.stop();
        let capture = rack.scope().unwrap();
        let landmarks = capture
            .records()
            .filter_map(|record| match record {
                ScopeRecord::Signal {
                    sample,
                    value: Value::Bipolar(value),
                    ..
                } => Some((*sample, *value)),
                _ => None,
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        for (at, expected) in [(0, 0.0), (250, 1.0), (500, 0.0), (750, -1.0), (1000, 0.0)] {
            let actual = landmarks
                .get(&at)
                .unwrap_or_else(|| panic!("missing LFO sample {at}: {landmarks:?}"));
            assert!(
                (actual - expected).abs() < 0.02,
                "sample {at}: expected {expected}, got {actual}"
            );
        }
        let mut out = Vec::new();
        write_view(&mut out, Path::new("patch"), rack.sample_time(), capture).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.is_ascii());
        assert!(text.lines().all(|line| line.len() <= 80));
        assert!(text.contains("limits: mixed FIFO"));
    }

    #[test]
    fn partial_retained_sample_marks_the_specific_lane_and_bin() {
        let mut rack = empty_capture();
        rack.set_driver_mode(SimulationDriver::Manual);
        rack.configure_scope(
            &[
                ScopeSelector::new("lfo_main", "bipolar_out"),
                ScopeSelector::new("clock_main", "pulse"),
            ],
            4,
        )
        .unwrap();
        rack.start();
        rack.advance_samples(1).unwrap();
        rack.record_scope_midi(
            oxurack::MidiOutputEvent {
                sample: 0,
                message: MidiMessage::ControlChange {
                    channel: 0,
                    controller: 1,
                    value: 0,
                }
                .to_wire()
                .unwrap(),
            },
            MidiDelivery::Generated,
        );
        rack.advance_samples(1).unwrap();
        rack.stop();

        let capture = rack.scope().unwrap();
        assert_eq!(
            capture.records().count(),
            4,
            "the mixed FIFO should retain sample-zero selector 1, its MIDI record, and both sample-one signals"
        );
        let current_axis = axis(capture).unwrap();
        assert_eq!((current_axis.start, current_axis.end), (0, 1));
        let mut frame = Vec::new();
        write_view(
            &mut frame,
            Path::new("partial"),
            rack.sample_time(),
            capture,
        )
        .unwrap();
        let frame = String::from_utf8(frame).unwrap();
        let lines = frame.lines().collect::<Vec<_>>();
        let lfo = lines
            .iter()
            .position(|line| line.starts_with("0 lfo_main.bipolar_out"))
            .unwrap();
        let clock = lines
            .iter()
            .position(|line| line.starts_with("1 clock_main.pulse"))
            .unwrap();
        assert_eq!(lines[lfo + 9].as_bytes()[0], b'?');
        assert_eq!(lines[clock + 9].as_bytes()[0], b' ');
    }

    #[test]
    fn generated_and_sent_notes_pair_independently_with_incomplete_markers() {
        let mut rack = empty_capture();
        use MidiDelivery::{Generated as G, Sent as S};
        midi(
            &mut rack,
            10,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            10,
            S,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            30,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            30,
            S,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            40,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            50,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            55,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            60,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            70,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 64,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            75,
            G,
            MidiMessage::NoteOn {
                channel: 1,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            76,
            G,
            MidiMessage::NoteOn {
                channel: 1,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            80,
            G,
            MidiMessage::NoteOn {
                channel: 1,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            90,
            G,
            MidiMessage::ControlChange {
                channel: 0,
                controller: 123,
                value: 0,
            },
        );
        let mut out = Vec::new();
        write_view(
            &mut out,
            Path::new("synthetic"),
            rack.sample_time(),
            rack.scope().unwrap(),
        )
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("note G ch1 C4"));
        assert!(text.contains("note S ch1 C4"));
        assert!(text.contains("r=1"));
        assert!(text.contains("note G ch2 C4"));
        assert!(text.contains("!"));
        assert!(text.contains("?"));
        assert!(text.contains(">"));
        assert!(text.contains("ccleanup"));
        let current_axis = axis(rack.scope().unwrap()).unwrap();
        let mut generated = Vec::new();
        note_lane(
            rack.scope().unwrap(),
            current_axis,
            Key {
                delivery: 0,
                channel: 0,
                pitch: 60,
            },
            &mut generated,
        )
        .unwrap();
        let generated = String::from_utf8(generated).unwrap();
        let wave = generated.lines().nth(2).unwrap();
        assert_eq!(&wave[0..1], "[");
        assert_eq!(&wave[x(30, current_axis)..x(30, current_axis) + 1], "]");
        assert_eq!(wave.as_bytes()[x(50, current_axis)], b'!');
        let mut sent = Vec::new();
        note_lane(
            rack.scope().unwrap(),
            current_axis,
            Key {
                delivery: 1,
                channel: 0,
                pitch: 60,
            },
            &mut sent,
        )
        .unwrap();
        let sent = String::from_utf8(sent).unwrap();
        let sent_wave = sent.lines().nth(2).unwrap();
        let pair_end = x(30, current_axis) + 1;
        assert_eq!(
            &wave.as_bytes()[..pair_end],
            &sent_wave.as_bytes()[..pair_end],
            "the copied Generated and Sent 10..30 note intervals must pair independently"
        );
        let mut open = Vec::new();
        note_lane(
            rack.scope().unwrap(),
            current_axis,
            Key {
                delivery: 0,
                channel: 1,
                pitch: 60,
            },
            &mut open,
        )
        .unwrap();
        assert!(
            String::from_utf8(open)
                .unwrap()
                .lines()
                .nth(2)
                .unwrap()
                .contains('>')
        );
        let mut cleanup = Vec::new();
        note_lane(
            rack.scope().unwrap(),
            current_axis,
            Key {
                delivery: 0,
                channel: 0,
                pitch: 64,
            },
            &mut cleanup,
        )
        .unwrap();
        assert!(
            String::from_utf8(cleanup)
                .unwrap()
                .lines()
                .nth(2)
                .unwrap()
                .contains('c')
        );
    }

    #[test]
    fn crop_regression_empty_and_bounded_omissions_are_explicit() {
        let empty = empty_capture();
        let mut frame = Vec::new();
        write_view(
            &mut frame,
            Path::new("empty"),
            empty.sample_time(),
            empty.scope().unwrap(),
        )
        .unwrap();
        assert!(
            String::from_utf8(frame)
                .unwrap()
                .contains("empty capture; no sample axis")
        );

        let short = Axis {
            start: 0,
            end: 3,
            first: 0,
            regressions: 0,
            excluded: 0,
        };
        assert_eq!([0, 1, 2, 3].map(|s| x(s, short)), [0, 16, 32, 48]);
        for bin in 0..WIDTH {
            assert_eq!(
                expected(short, bin),
                u16::from([0, 16, 32, 48].contains(&bin))
            );
        }

        let mut compressed = empty_capture();
        midi(
            &mut compressed,
            10,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut compressed,
            11,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut compressed,
            1023,
            G,
            MidiMessage::ControlChange {
                channel: 0,
                controller: 1,
                value: 0,
            },
        );
        let compressed_axis = axis(compressed.scope().unwrap()).unwrap();
        assert_eq!(x(10, compressed_axis), x(11, compressed_axis));
        let mut same_bin = Vec::new();
        note_lane(
            compressed.scope().unwrap(),
            compressed_axis,
            Key {
                delivery: 0,
                channel: 0,
                pitch: 60,
            },
            &mut same_bin,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(same_bin)
                .unwrap()
                .lines()
                .nth(2)
                .unwrap()
                .as_bytes()[x(10, compressed_axis)],
            b'|'
        );

        use MidiDelivery::Generated as G;
        let mut crop = empty_capture();
        midi(
            &mut crop,
            900,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 80,
            },
        );
        midi(
            &mut crop,
            1100,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut crop,
            1200,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut crop,
            2000,
            G,
            MidiMessage::ControlChange {
                channel: 0,
                controller: 1,
                value: 10,
            },
        );
        let crop_axis = axis(crop.scope().unwrap()).unwrap();
        assert_eq!(crop_axis.start, 977);
        let mut note = Vec::new();
        note_lane(
            crop.scope().unwrap(),
            crop_axis,
            Key {
                delivery: 0,
                channel: 0,
                pitch: 60,
            },
            &mut note,
        )
        .unwrap();
        let note = String::from_utf8(note).unwrap();
        assert!(note.contains("r=0"), "{note}");
        assert_eq!(note.lines().nth(2).unwrap().as_bytes()[0], b'<');
        assert_eq!(note.lines().nth(2).unwrap().as_bytes()[13], b'?');

        let mut regressed = empty_capture();
        for sample in [100, 101, 0, 1] {
            midi(
                &mut regressed,
                sample,
                G,
                MidiMessage::ControlChange {
                    channel: 0,
                    controller: 1,
                    value: 0,
                },
            );
        }
        let regression_axis = axis(regressed.scope().unwrap()).unwrap();
        assert_eq!(
            (
                regression_axis.start,
                regression_axis.end,
                regression_axis.first,
                regression_axis.excluded
            ),
            (0, 1, 2, 2)
        );
        let mut regression_frame = Vec::new();
        write_view(
            &mut regression_frame,
            Path::new("regression"),
            regressed.sample_time(),
            regressed.scope().unwrap(),
        )
        .unwrap();
        let regression_frame = String::from_utf8(regression_frame).unwrap();
        assert!(regression_frame.contains("regressions=1 excluded_records=2"));
        assert!(regression_frame.contains("MIDI non-note=2"));

        let mut capped = empty_capture();
        capped
            .configure_scope(
                &[
                    ScopeSelector::new("lfo_main", "bipolar_out"),
                    ScopeSelector::new("clock_main", "pulse"),
                    ScopeSelector::new("tm_main", "note"),
                    ScopeSelector::new("tm_main", "note_valid"),
                    ScopeSelector::new("tm_main", "main_cv"),
                ],
                128,
            )
            .unwrap();
        for pitch in 60..67 {
            midi(
                &mut capped,
                10,
                G,
                MidiMessage::NoteOn {
                    channel: 0,
                    note: pitch,
                    velocity: 80,
                },
            );
        }
        for value in 0..8_u8 {
            midi(
                &mut capped,
                20 + u64::from(value),
                G,
                MidiMessage::ControlChange {
                    channel: 0,
                    controller: 1,
                    value: 0,
                },
            );
        }
        let mut capped_frame = Vec::new();
        write_view(
            &mut capped_frame,
            Path::new("capped"),
            capped.sample_time(),
            capped.scope().unwrap(),
        )
        .unwrap();
        let capped_frame = String::from_utf8(capped_frame).unwrap();
        assert!(capped_frame.contains("omitted note lanes=1"));
        assert!(capped_frame.contains("omitted scalar selectors=1"));
        assert!(capped_frame.contains("omitted recent events=9"));
        assert_eq!(capped_frame.lines().count(), 80);
        assert!(capped_frame.len() <= 12_000);
        assert!(
            capped_frame
                .lines()
                .all(|line| line.is_ascii() && line.len() <= 80)
        );
        assert!(safe_label("abcλ", 20).contains("\\u{3BB}"));
        assert!(safe_label("long label", 5).ends_with('~'));
    }

    #[test]
    fn writer_failure_propagates() {
        struct Fail;
        impl Write for Fail {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("closed"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let rack = empty_capture();
        let result = write_view(
            &mut Fail,
            Path::new("patch"),
            rack.sample_time(),
            rack.scope().unwrap(),
        );
        assert_eq!(result.unwrap_err().to_string(), "closed");
    }
}
