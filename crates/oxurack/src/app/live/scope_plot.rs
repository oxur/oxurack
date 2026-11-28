//! Frozen, bounded ASCII rendering for the private rack-live Scope command.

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

#[cfg(test)]
fn axis(capture: &ScopeCapture) -> Option<Axis> {
    axis_from(capture, 0)
}

fn axis_from(capture: &ScopeCapture, first_record: u64) -> Option<Axis> {
    // Capture records are retained from `overwritten`; the private boundary is
    // an absolute ordinal, so translate it into this bounded deque's index.
    let first_record =
        usize::try_from(first_record.saturating_sub(capture.overwritten())).unwrap_or(usize::MAX);
    let mut first = first_record;
    let mut last = None;
    let mut minimum = u64::MAX;
    let mut maximum = 0;
    let mut regressions = 0;
    for (count, record) in capture.records().enumerate().skip(first_record) {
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
    let scale = if type_name == "gate" {
        "fixed0..1"
    } else {
        "auto"
    };
    writeln!(
        out,
        "type={type_name} scale={scale} min={min_text} max={max_text} invalid={invalid_count}"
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

#[derive(Clone, Copy, Debug)]
enum MidiKind {
    NoteOn {
        key: Key,
        velocity: u8,
    },
    NoteOff {
        key: Key,
        velocity: u8,
    },
    Cleanup {
        delivery: u8,
        channel: u8,
        controller: u8,
        value: u8,
    },
    Other {
        delivery: u8,
        channel: u8,
        status: u8,
        data1: u8,
        data2: u8,
    },
    Invalid {
        delivery: u8,
        reason: &'static str,
    },
    UnsupportedDelivery,
}

fn classify_midi(delivery: MidiDelivery, status: u8, data1: u8, data2: u8) -> MidiKind {
    let delivery = match delivery {
        MidiDelivery::Generated => 0,
        MidiDelivery::Sent => 1,
        _ => return MidiKind::UnsupportedDelivery,
    };
    if !(0x80..0xf0).contains(&status) {
        return MidiKind::Invalid {
            delivery,
            reason: "status",
        };
    }
    if data1 > 0x7f {
        return MidiKind::Invalid {
            delivery,
            reason: "data1",
        };
    }
    if data2 > 0x7f {
        return MidiKind::Invalid {
            delivery,
            reason: "data2",
        };
    }
    let channel = status & 0x0f;
    let key = Key {
        delivery,
        channel,
        pitch: data1,
    };
    match status & 0xf0 {
        0x90 if data2 > 0 => MidiKind::NoteOn {
            key,
            velocity: data2,
        },
        0x80 | 0x90 => MidiKind::NoteOff {
            key,
            velocity: data2,
        },
        0xb0 if matches!(data1, 120 | 123) => MidiKind::Cleanup {
            delivery,
            channel,
            controller: data1,
            value: data2,
        },
        _ => MidiKind::Other {
            delivery,
            channel,
            status,
            data1,
            data2,
        },
    }
}

const KEY_COUNT: usize = 2 * 16 * 128;

#[derive(Clone, Copy, Debug, Default)]
struct KeyState {
    onset: Option<u64>,
    visible: bool,
}

fn key_index(key: Key) -> usize {
    usize::from(key.delivery) * 16 * 128 + usize::from(key.channel) * 128 + usize::from(key.pitch)
}

fn key_at(index: usize) -> Key {
    Key {
        delivery: (index / (16 * 128)) as u8,
        channel: ((index / 128) % 16) as u8,
        pitch: (index % 128) as u8,
    }
}

fn delivery_name(delivery: u8) -> &'static str {
    if delivery == 0 { "G" } else { "S" }
}

fn event_label(sample: u64, kind: MidiKind) -> String {
    match kind {
        MidiKind::NoteOn { key, velocity } => format!(
            "event {} sample={sample} ch{} NoteOn pitch={}({}) velocity={velocity}",
            delivery_name(key.delivery),
            key.channel + 1,
            key.pitch,
            note_name(key.pitch)
        ),
        MidiKind::NoteOff { key, velocity } => format!(
            "event {} sample={sample} ch{} NoteOff pitch={}({}) velocity={velocity}",
            delivery_name(key.delivery),
            key.channel + 1,
            key.pitch,
            note_name(key.pitch)
        ),
        MidiKind::Cleanup {
            delivery,
            channel,
            controller,
            value,
        } => {
            let name = if controller == 120 {
                "AllSoundOff"
            } else {
                "AllNotesOff"
            };
            format!(
                "event {} sample={sample} ch{} CC{controller} {name} value={value}",
                delivery_name(delivery),
                channel + 1
            )
        }
        MidiKind::Other {
            delivery,
            channel,
            status,
            data1,
            data2,
        } => format!(
            "event {} sample={sample} ch{} other status={status:02X} data1={data1} data2={data2}",
            delivery_name(delivery),
            channel + 1
        ),
        MidiKind::Invalid { delivery, reason } => format!(
            "event {} sample={sample} invalid {reason}",
            delivery_name(delivery)
        ),
        MidiKind::UnsupportedDelivery => {
            format!("event ? sample={sample} unsupported delivery")
        }
    }
}

fn draw_interval(marks: &mut [char; WIDTH], start: u64, end: u64, axis: Axis, marker: char) {
    let first = x(start, axis);
    let last = x(end, axis);
    for cell in marks.iter_mut().take(last).skip(first) {
        if *cell == ' ' {
            *cell = '-';
        }
    }
    marks[last] = marker;
}

fn note_lane(capture: &ScopeCapture, axis: Axis, key: Key, out: &mut impl Write) -> io::Result<()> {
    let mut marks = [' '; WIDTH];
    let mut active: Option<u64> = None;
    let mut retriggers = 0usize;
    let mut cropped = false;
    let mut open = false;
    for record in capture.records().skip(axis.first) {
        let ScopeRecord::Midi { event, delivery } = *record else {
            continue;
        };
        let [status, data1, data2] = event.message.to_bytes();
        match classify_midi(delivery, status, data1, data2) {
            MidiKind::NoteOn { key: found, .. } if found == key => {
                if let Some(on) = active.take()
                    && event.sample >= axis.start
                {
                    if on < axis.start {
                        cropped = true;
                        marks[x(on, axis)] = '<';
                    }
                    draw_interval(&mut marks, on, event.sample, axis, '!');
                    retriggers += 1;
                }
                active = Some(event.sample);
                if event.sample >= axis.start && marks[x(event.sample, axis)] != '!' {
                    marks[x(event.sample, axis)] = '[';
                }
            }
            MidiKind::NoteOff { key: found, .. } if found == key => {
                if let Some(on) = active.take() {
                    if event.sample >= axis.start {
                        if on < axis.start {
                            cropped = true;
                            marks[x(on, axis)] = '<';
                        }
                        draw_interval(
                            &mut marks,
                            on,
                            event.sample,
                            axis,
                            if x(on, axis) == x(event.sample, axis) {
                                '|'
                            } else {
                                ']'
                            },
                        );
                    }
                } else if event.sample >= axis.start {
                    marks[x(event.sample, axis)] = '?';
                }
            }
            MidiKind::Cleanup {
                delivery: found_delivery,
                channel,
                ..
            } if found_delivery == key.delivery && channel == key.channel => {
                if let Some(on) = active.take()
                    && event.sample >= axis.start
                {
                    if on < axis.start {
                        cropped = true;
                        marks[x(on, axis)] = '<';
                    }
                    draw_interval(&mut marks, on, event.sample, axis, 'c');
                }
            }
            _ => {}
        }
    }
    if let Some(on) = active {
        open = true;
        if on < axis.start {
            cropped = true;
            marks[x(on, axis)] = '<';
        }
        let start = x(on, axis);
        let end = x(axis.end, axis);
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
    writeln!(
        out,
        "r={retriggers} crop={} open={}",
        u8::from(cropped),
        u8::from(open)
    )?;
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
    write_view_impl(writer, patch, time, capture, None)
}

pub(super) fn write_live_view(
    writer: &mut impl Write,
    patch: &Path,
    time: SampleTime,
    capture: &ScopeCapture,
    first_record: u64,
) -> io::Result<()> {
    write_view_impl(writer, patch, time, capture, Some(first_record))
}

pub(super) fn write_unavailable_live_view(writer: &mut impl Write) -> io::Result<()> {
    let mut frame = Vec::new();
    writeln!(frame, "Scope unavailable; no sample axis")?;
    writeln!(
        frame,
        "limits: mixed FIFO may start mid-sample/note; resets may be undetected"
    )?;
    writeln!(
        frame,
        "overwritten counts records; clear/reselect drops prior history"
    )?;
    bounded_write(writer, frame, 80)
}

fn write_view_impl(
    writer: &mut impl Write,
    patch: &Path,
    time: SampleTime,
    capture: &ScopeCapture,
    context: Option<u64>,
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
    let first_record = context.unwrap_or(0);
    let Some(axis) = axis_from(capture, first_record) else {
        if context.is_some() && capture.records().next().is_some() {
            writeln!(frame, "empty view since known UI boundary; no sample axis")?;
        } else {
            writeln!(frame, "empty capture; no sample axis")?;
        }
        writeln!(
            frame,
            "limits: mixed FIFO may start mid-sample/note; resets may be undetected"
        )?;
        if context.is_some() {
            writeln!(
                frame,
                "overwritten counts records; clear/reselect drops prior history"
            )?;
        }
        return bounded_write(writer, frame, 80);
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
    let mut key_states = vec![KeyState::default(); KEY_COUNT];
    let mut recent = Vec::new();
    let mut midi_count = 0usize;
    let mut non_note = 0usize;
    let mut invalid_wire = 0usize;
    let mut unsupported_delivery = 0usize;
    let mut unsupported = 0usize;
    for record in capture.records().skip(axis.first) {
        if let ScopeRecord::Midi { event, delivery } = *record {
            midi_count += 1;
            let [status, data1, data2] = event.message.to_bytes();
            let kind = classify_midi(delivery, status, data1, data2);
            match kind {
                MidiKind::NoteOn { key, .. } => {
                    let state = &mut key_states[key_index(key)];
                    if event.sample >= axis.start {
                        state.visible = true;
                    }
                    state.onset = Some(event.sample);
                }
                MidiKind::NoteOff { key, .. } => {
                    let state = &mut key_states[key_index(key)];
                    if event.sample >= axis.start {
                        state.visible = true;
                    }
                    state.onset = None;
                }
                MidiKind::Cleanup {
                    delivery, channel, ..
                } => {
                    let base = usize::from(delivery) * 16 * 128 + usize::from(channel) * 128;
                    for state in &mut key_states[base..base + 128] {
                        if state.onset.take().is_some() && event.sample >= axis.start {
                            state.visible = true;
                        }
                    }
                    non_note += 1;
                }
                MidiKind::Other { .. } => non_note += 1,
                MidiKind::Invalid { .. } => invalid_wire += 1,
                MidiKind::UnsupportedDelivery => unsupported_delivery += 1,
            }
            if recent.len() == 6 {
                recent.remove(0);
            }
            recent.push(event_label(event.sample, kind));
        } else if !matches!(record, ScopeRecord::Signal { .. }) {
            unsupported += 1;
        }
    }
    let mut keys = Vec::new();
    for (index, state) in key_states.iter_mut().enumerate() {
        if state.onset.is_some() {
            state.visible = true;
        }
        if state.visible {
            keys.push(key_at(index));
        }
    }
    for key in keys.iter().take(MAX_NOTE_LANES) {
        note_lane(capture, axis, *key, &mut frame)?;
    }
    if keys.len() > MAX_NOTE_LANES {
        writeln!(frame, "omitted note lanes={}", keys.len() - MAX_NOTE_LANES)?;
    }
    for event in &recent {
        writeln!(frame, "{event}")?;
    }
    if midi_count > recent.len() {
        writeln!(frame, "omitted recent events={}", midi_count - recent.len())?;
    }
    writeln!(
        frame,
        "MIDI non-note={non_note} invalid={invalid_wire} unsupported_delivery={unsupported_delivery}"
    )?;
    writeln!(frame, "unsupported records={unsupported}")?;
    writeln!(
        frame,
        "Gate 0..1; others native; G=Generated S=Sent; S software accepted, not sound"
    )?;
    writeln!(
        frame,
        "[on ]off |=same-bin pair ?release >open !retrigger ccleanup <crop"
    )?;
    writeln!(
        frame,
        "crop=1 retained onset pre-view; open=1 no retained release; not audio"
    )?;
    writeln!(
        frame,
        "limits: mixed FIFO may start mid-sample/note; resets may be undetected"
    )?;
    writeln!(
        frame,
        "overwritten counts records; clear/reselect drops prior history"
    )?;
    bounded_write(writer, frame, 80)
}

fn bounded_write(writer: &mut impl Write, frame: Vec<u8>, max_lines: usize) -> io::Result<()> {
    let text = std::str::from_utf8(&frame)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Scope frame is not UTF-8"))?;
    let lines = text.lines().count();
    if lines > max_lines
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
            Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/patches/turing-machine-lfo.ron");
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

    fn raw_midi(rack: &mut Oxurack, sample: u64, bytes: [u8; 3]) {
        let mut message = MidiMessage::NoteOn {
            channel: 0,
            note: 60,
            velocity: 90,
        }
        .to_wire()
        .unwrap();
        message.status = bytes[0];
        message.data1 = bytes[1];
        message.data2 = bytes[2];
        rack.record_scope_midi(
            oxurack::MidiOutputEvent { sample, message },
            MidiDelivery::Generated,
        );
    }

    fn assert_event_line(frame: &str, expected: &str) {
        assert!(
            frame.lines().any(|line| line == expected),
            "missing exact event line {expected:?} in:\n{frame}"
        );
    }

    #[test]
    fn private_boundary_with_retained_records_reports_empty_view_not_empty_capture() {
        let mut rack = empty_capture();
        rack.configure_scope(&[], 4).unwrap();
        midi(
            &mut rack,
            10,
            MidiDelivery::Generated,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        let capture = rack.scope().unwrap();
        let mut frame = Vec::new();
        write_live_view(
            &mut frame,
            Path::new("patch"),
            rack.sample_time(),
            capture,
            2,
        )
        .unwrap();
        let frame = String::from_utf8(frame).unwrap();
        assert!(frame.contains("retained=1"), "{frame}");
        assert!(
            frame.contains("empty view since known UI boundary; no sample axis"),
            "{frame}"
        );
        assert!(!frame.contains("empty capture; no sample axis"), "{frame}");
        assert!(
            frame.ends_with("overwritten counts records; clear/reselect drops prior history\n")
        );
    }

    #[test]
    fn private_context_cutoff_drops_pre_boundary_midi_after_ring_overwrite() {
        let mut rack = empty_capture();
        rack.configure_scope(&[], 2).unwrap();
        midi(
            &mut rack,
            10,
            MidiDelivery::Generated,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            20,
            MidiDelivery::Generated,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            30,
            MidiDelivery::Generated,
            MidiMessage::NoteOn {
                channel: 0,
                note: 62,
                velocity: 90,
            },
        );
        let capture = rack.scope().unwrap();
        assert_eq!(capture.overwritten(), 1);
        let mut frame = Vec::new();
        write_live_view(
            &mut frame,
            Path::new("patch"),
            rack.sample_time(),
            capture,
            2,
        )
        .unwrap();
        let frame = String::from_utf8(frame).unwrap();
        assert!(frame.contains("axis=30..30"), "{frame}");
        assert!(
            frame.contains("event G sample=30 ch1 NoteOn pitch=62(D4)"),
            "{frame}"
        );
        assert!(!frame.contains("sample=10"), "{frame}");
        assert!(!frame.contains("sample=20"), "{frame}");
        assert!(
            frame.contains("note G ch1 D4\nr=0 crop=0 open=1"),
            "{frame}"
        );
    }

    #[test]
    fn private_context_cutoff_never_pairs_a_pre_boundary_on_with_post_boundary_off() {
        let mut rack = empty_capture();
        rack.configure_scope(&[], 4).unwrap();
        midi(
            &mut rack,
            10,
            MidiDelivery::Generated,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut rack,
            30,
            MidiDelivery::Generated,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        let capture = rack.scope().unwrap();
        let mut frame = Vec::new();
        write_live_view(
            &mut frame,
            Path::new("patch"),
            rack.sample_time(),
            capture,
            1,
        )
        .unwrap();
        let frame = String::from_utf8(frame).unwrap();
        assert!(frame.contains("axis=30..30"), "{frame}");
        assert!(!frame.contains("sample=10"), "{frame}");
        assert!(
            frame.contains("event G sample=30 ch1 NoteOff pitch=60(C4)"),
            "{frame}"
        );
        let lines: Vec<_> = frame.lines().collect();
        let lane = lines
            .iter()
            .position(|line| *line == "note G ch1 C4")
            .unwrap();
        assert_eq!(lines[lane + 1], "r=0 crop=0 open=0");
        assert_eq!(lines[lane + 2].chars().next(), Some('?'));
        assert!(!lines[lane + 2].contains(']'));
        assert!(!lines[lane + 2].contains('|'));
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
            Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/patches/turing-machine-lfo.ron");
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
        assert!(text.contains("type=bipolar scale=auto"));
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
        assert!(lines[clock + 1].contains("scale=fixed0..1"));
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
        assert_event_line(&text, "event G sample=90 ch1 CC123 AllNotesOff value=0");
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

        let mut labels = empty_capture();
        midi(
            &mut labels,
            10,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut labels,
            30,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut labels,
            40,
            G,
            MidiMessage::ControlChange {
                channel: 0,
                controller: 120,
                value: 0,
            },
        );
        midi(
            &mut labels,
            50,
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
            Path::new("decoded-events"),
            labels.sample_time(),
            labels.scope().unwrap(),
        )
        .unwrap();
        let labels = String::from_utf8(out).unwrap();
        assert_event_line(
            &labels,
            "event G sample=10 ch1 NoteOn pitch=60(C4) velocity=90",
        );
        assert_event_line(
            &labels,
            "event G sample=30 ch1 NoteOff pitch=60(C4) velocity=0",
        );
        assert_event_line(&labels, "event G sample=40 ch1 CC120 AllSoundOff value=0");
        assert_event_line(&labels, "event G sample=50 ch1 CC123 AllNotesOff value=0");
    }

    #[test]
    fn visible_note_keys_are_selected_after_window_intersection() {
        use MidiDelivery::Generated as G;

        let mut old = empty_capture();
        for pitch in 0..6 {
            midi(
                &mut old,
                u64::from(pitch) * 2,
                G,
                MidiMessage::NoteOn {
                    channel: 0,
                    note: pitch,
                    velocity: 80,
                },
            );
            midi(
                &mut old,
                u64::from(pitch) * 2 + 1,
                G,
                MidiMessage::NoteOff {
                    channel: 0,
                    note: pitch,
                    velocity: 0,
                },
            );
        }
        midi(
            &mut old,
            1800,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut old,
            1900,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut old,
            2000,
            G,
            MidiMessage::ControlChange {
                channel: 0,
                controller: 1,
                value: 0,
            },
        );
        let mut frame = Vec::new();
        write_view(
            &mut frame,
            Path::new("old-keys"),
            old.sample_time(),
            old.scope().unwrap(),
        )
        .unwrap();
        let frame = String::from_utf8(frame).unwrap();
        assert!(frame.contains("axis=977..2000"));
        assert!(frame.contains("note G ch1 C4"));
        assert!(!frame.contains("note G ch1 C-1"));
        assert!(!frame.contains("omitted note lanes="));

        let mut context = empty_capture();
        midi(
            &mut context,
            900,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        midi(
            &mut context,
            980,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 61,
                velocity: 0,
            },
        );
        midi(
            &mut context,
            2000,
            G,
            MidiMessage::ControlChange {
                channel: 0,
                controller: 1,
                value: 0,
            },
        );
        let mut frame = Vec::new();
        write_view(
            &mut frame,
            Path::new("retained-context"),
            context.sample_time(),
            context.scope().unwrap(),
        )
        .unwrap();
        let frame = String::from_utf8(frame).unwrap();
        assert!(
            frame.contains("note G ch1 C4"),
            "retained open onset vanished: {frame}"
        );
        assert!(
            frame.contains("note G ch1 C#4"),
            "visible unmatched release vanished: {frame}"
        );
        assert!(frame.contains("r=0 crop=1 open=1"));
        assert!(frame.contains("r=0 crop=0 open=0"));
    }

    #[test]
    fn crop_open_and_unmatched_states_survive_compressed_marker_collisions() {
        use MidiDelivery::Generated as G;

        let mut rack = empty_capture();
        midi(
            &mut rack,
            900,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 80,
            },
        );
        midi(
            &mut rack,
            900,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 63,
                velocity: 80,
            },
        );
        midi(
            &mut rack,
            977,
            G,
            MidiMessage::NoteOn {
                channel: 0,
                note: 61,
                velocity: 80,
            },
        );
        midi(
            &mut rack,
            980,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            980,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 61,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            980,
            G,
            MidiMessage::NoteOff {
                channel: 0,
                note: 62,
                velocity: 0,
            },
        );
        midi(
            &mut rack,
            2000,
            G,
            MidiMessage::ControlChange {
                channel: 0,
                controller: 1,
                value: 0,
            },
        );
        let capture = rack.scope().unwrap();
        let current_axis = axis(capture).unwrap();
        assert_eq!(current_axis.start, 977);
        let draw = |pitch| {
            let mut out = Vec::new();
            note_lane(
                capture,
                current_axis,
                Key {
                    delivery: 0,
                    channel: 0,
                    pitch,
                },
                &mut out,
            )
            .unwrap();
            String::from_utf8(out).unwrap()
        };
        let cropped_pair = draw(60);
        assert!(cropped_pair.contains("r=0 crop=1 open=0"));
        assert_eq!(cropped_pair.lines().nth(2).unwrap().as_bytes()[0], b'|');
        let short_pair = draw(61);
        assert!(short_pair.contains("r=0 crop=0 open=0"));
        assert_eq!(short_pair.lines().nth(2).unwrap().as_bytes()[0], b'|');
        let orphan = draw(62);
        assert!(orphan.contains("r=0 crop=0 open=0"));
        assert_eq!(orphan.lines().nth(2).unwrap().as_bytes()[0], b'?');
        let cropped_open = draw(63);
        assert!(cropped_open.contains("r=0 crop=1 open=1"));
        assert_eq!(cropped_open.lines().nth(2).unwrap().as_bytes()[0], b'<');
        assert_eq!(cropped_open.lines().nth(2).unwrap().as_bytes()[63], b'>');
    }

    #[test]
    fn invalid_wire_bytes_are_diagnostic_and_never_change_valid_note_state() {
        let mut rack = empty_capture();
        midi(
            &mut rack,
            10,
            MidiDelivery::Generated,
            MidiMessage::NoteOn {
                channel: 0,
                note: 60,
                velocity: 90,
            },
        );
        raw_midi(&mut rack, 20, [0x90, 60, 200]);
        raw_midi(&mut rack, 21, [0x90, 200, 90]);
        raw_midi(&mut rack, 22, [0xf8, 60, 90]);
        midi(
            &mut rack,
            30,
            MidiDelivery::Generated,
            MidiMessage::NoteOff {
                channel: 0,
                note: 60,
                velocity: 0,
            },
        );
        raw_midi(&mut rack, 1023, [0xb0, 1, 0]);
        let mut frame = Vec::new();
        write_view(
            &mut frame,
            Path::new("invalid-wire"),
            rack.sample_time(),
            rack.scope().unwrap(),
        )
        .unwrap();
        let frame = String::from_utf8(frame).unwrap();
        assert!(frame.contains("MIDI non-note=1 invalid=3"));
        assert_event_line(&frame, "event G sample=20 invalid data2");
        assert_event_line(&frame, "event G sample=21 invalid data1");
        assert_event_line(&frame, "event G sample=22 invalid status");
        assert_event_line(
            &frame,
            "event G sample=30 ch1 NoteOff pitch=60(C4) velocity=0",
        );
        assert!(frame.contains("note G ch1 C4"));
        assert!(!frame.contains("note G ch1 G#15"));
        assert!(frame.contains("r=0 crop=0 open=0"));
        let lane = frame.lines().collect::<Vec<_>>();
        let at = lane
            .iter()
            .position(|line| *line == "note G ch1 C4")
            .unwrap();
        assert_eq!(
            lane[at + 2].as_bytes()[x(10, axis(rack.scope().unwrap()).unwrap())],
            b'['
        );
        assert_eq!(
            lane[at + 2].as_bytes()[x(30, axis(rack.scope().unwrap()).unwrap())],
            b']'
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
