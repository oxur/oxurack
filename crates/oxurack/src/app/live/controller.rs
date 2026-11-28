use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError};

use midir::{MidiInput, MidiInputConnection, MidiInputPort};
use oxurack::{CoreCommand, Oxurack, ParameterValue};

use super::config::{ChoiceValue, Conversion, Mapping, UserConfig};

pub(super) const QUEUE_CAPACITY: usize = 256;
pub(super) fn frontend_limit(controller_pending: bool, action_budget: usize) -> usize {
    if controller_pending {
        action_budget / 2
    } else {
        action_budget
    }
}
pub(super) fn remaining_actions(frontend_actions: usize, action_budget: usize) -> usize {
    action_budget.saturating_sub(frontend_actions)
}
pub(super) fn saturating_inc(counter: &std::sync::atomic::AtomicU64) {
    let _ = counter.try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
        Some(value.saturating_add(1))
    });
}

pub(super) fn advance_epoch(epoch: &std::sync::atomic::AtomicU64) -> Result<u64, u64> {
    epoch.try_update(Ordering::AcqRel, Ordering::Acquire, |value| {
        value.checked_add(1)
    })
}

#[derive(Debug, Clone, Copy)]
pub(super) struct CcEvent {
    pub channel: u8,
    pub cc: u8,
    pub value: u8,
    pub epoch: u64,
}

pub(super) struct Ingress {
    pub receiver: Receiver<CcEvent>,
    pub overflow: std::sync::Arc<AtomicBool>,
    pub pending: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub epoch: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub accepted: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub applied: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub ignored: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub rejected: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub retired: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub last_error: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    producer: Producer,
    route: Option<String>,
    connection: Option<MidiInputConnection<()>>,
}

const LAST_CC_VALID: u32 = 1 << 24;

#[derive(Clone)]
pub(super) struct Producer {
    sender: SyncSender<CcEvent>,
    selectors: std::sync::Arc<HashSet<(u8, u8)>>,
    active: std::sync::Arc<AtomicBool>,
    last_cc: std::sync::Arc<AtomicU32>,
    pending: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    epoch: std::sync::Arc<std::sync::atomic::AtomicU64>,
    accepted: std::sync::Arc<std::sync::atomic::AtomicU64>,
    ignored: std::sync::Arc<std::sync::atomic::AtomicU64>,
    overflow: std::sync::Arc<AtomicBool>,
}

impl Producer {
    pub fn receive_bytes(&self, bytes: &[u8]) {
        if !self.active.load(Ordering::Acquire) {
            return;
        }
        let Some((channel, cc, value)) = decode(bytes) else {
            saturating_inc(&self.ignored);
            return;
        };
        self.last_cc.store(
            LAST_CC_VALID | (u32::from(channel) << 16) | (u32::from(cc) << 8) | u32::from(value),
            Ordering::Release,
        );
        if !self.selectors.contains(&(channel, cc)) {
            saturating_inc(&self.ignored);
            return;
        }
        let event = CcEvent {
            channel,
            cc,
            value,
            epoch: self.epoch.load(Ordering::Acquire),
        };
        self.pending.fetch_add(1, Ordering::AcqRel);
        match self.sender.try_send(event) {
            Ok(()) => saturating_inc(&self.accepted),
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                self.pending.fetch_sub(1, Ordering::AcqRel);
                self.overflow.store(true, Ordering::Release);
            }
        }
    }

    fn last_received(&self) -> Option<(u8, u8, u8)> {
        let packed = self.last_cc.load(Ordering::Acquire);
        (packed & LAST_CC_VALID != 0).then_some((
            ((packed >> 16) & 0xff) as u8,
            ((packed >> 8) & 0xff) as u8,
            (packed & 0xff) as u8,
        ))
    }
}

pub(super) fn input_names(
    input: &MidiInput,
) -> Result<(Vec<MidiInputPort>, Vec<String>), Box<dyn std::error::Error>> {
    let ports = input.ports();
    let names = ports
        .iter()
        .map(|port| input.port_name(port))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((ports, names))
}

fn decode(bytes: &[u8]) -> Option<(u8, u8, u8)> {
    if bytes.len() != 3 || !(0xB0..=0xBF).contains(&bytes[0]) || bytes[1] > 127 || bytes[2] > 127 {
        return None;
    }
    Some(((bytes[0] & 0x0f) + 1, bytes[1], bytes[2]))
}

pub(super) fn preflight(
    rack: &Oxurack,
    config: &UserConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    for mapping in &config.mappings {
        let actual = rack.parameter(&mapping.module, &mapping.parameter)?;
        let valid = match (&mapping.value, actual) {
            (Conversion::Float { .. }, ParameterValue::Float(_)) => true,
            (Conversion::Int { .. }, ParameterValue::Int(_)) => true,
            (Conversion::Bool { .. }, ParameterValue::Bool(_)) => true,
            (Conversion::Choice { values }, ParameterValue::Bool(_)) => {
                values.iter().all(|v| matches!(v, ChoiceValue::Bool(_)))
            }
            (Conversion::Choice { values }, ParameterValue::Int(_)) => {
                values.iter().all(|v| matches!(v, ChoiceValue::Int(_)))
            }
            (Conversion::Choice { values }, ParameterValue::Float(_)) => {
                values.iter().all(|v| matches!(v, ChoiceValue::Float(_)))
            }
            (Conversion::Choice { values }, ParameterValue::String(_)) => {
                values.iter().all(|v| matches!(v, ChoiceValue::String(_)))
            }
            _ => false,
        };
        if !valid {
            return Err(format!(
                "mapping {}:{} type does not match {}.{}",
                mapping.channel, mapping.cc, mapping.module, mapping.parameter
            )
            .into());
        }
    }
    Ok(())
}

pub(super) fn connect(
    name: &str,
    index: Option<usize>,
    mappings: &[Mapping],
) -> Result<Ingress, Box<dyn std::error::Error>> {
    let input = MidiInput::new("oxurack rack-live controller")?;
    let (ports, names) = input_names(&input)?;
    let selected_index = if let Some(index) = index {
        if index >= ports.len() {
            return Err(format!("controller input index {index} is unavailable").into());
        }
        index
    } else {
        let found: Vec<_> = names
            .iter()
            .enumerate()
            .filter(|(_, candidate)| candidate.as_str() == name)
            .map(|(i, _)| i)
            .collect();
        if found.len() != 1 {
            return Err(format!(
                "controller input name {name:?} must match exactly one port (matched {})",
                found.len()
            )
            .into());
        }
        found[0]
    };
    let selected = &ports[selected_index];
    let (sender, receiver) = std::sync::mpsc::sync_channel(QUEUE_CAPACITY);
    let overflow = std::sync::Arc::new(AtomicBool::new(false));
    let pending = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let epoch = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1));
    let accepted = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let ignored = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let active = std::sync::Arc::new(AtomicBool::new(true));
    let last_cc = std::sync::Arc::new(AtomicU32::new(0));
    let producer = Producer {
        sender: sender.clone(),
        selectors: std::sync::Arc::new(
            mappings
                .iter()
                .map(|mapping| (mapping.channel, mapping.cc))
                .collect(),
        ),
        active,
        last_cc,
        pending: pending.clone(),
        epoch: epoch.clone(),
        accepted: accepted.clone(),
        ignored: ignored.clone(),
        overflow: overflow.clone(),
    };
    let callback_producer = producer.clone();
    let connection = input.connect(
        selected,
        "oxurack rack-live controller",
        move |_stamp, bytes, _| {
            callback_producer.receive_bytes(bytes);
        },
        (),
    )?;
    Ok(Ingress {
        receiver,
        overflow,
        pending,
        epoch,
        accepted,
        applied: Default::default(),
        ignored,
        rejected: Default::default(),
        retired: Default::default(),
        last_error: Default::default(),
        producer,
        connection: Some(connection),
        route: Some(format!("{selected_index}|{}", names[selected_index])),
    })
}

#[cfg(debug_assertions)]
pub(super) fn fixture(mappings: &[Mapping]) -> Ingress {
    let (sender, receiver) = std::sync::mpsc::sync_channel(QUEUE_CAPACITY);
    let pending = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let epoch = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1));
    let accepted = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let ignored = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let overflow = std::sync::Arc::new(AtomicBool::new(false));
    let producer = Producer {
        sender: sender.clone(),
        selectors: std::sync::Arc::new(
            mappings
                .iter()
                .map(|mapping| (mapping.channel, mapping.cc))
                .collect(),
        ),
        active: std::sync::Arc::new(AtomicBool::new(true)),
        last_cc: std::sync::Arc::new(AtomicU32::new(0)),
        pending: pending.clone(),
        epoch: epoch.clone(),
        accepted: accepted.clone(),
        ignored: ignored.clone(),
        overflow: overflow.clone(),
    };
    Ingress {
        receiver,
        producer,
        overflow,
        pending,
        epoch,
        accepted,
        applied: Default::default(),
        ignored,
        rejected: Default::default(),
        retired: Default::default(),
        last_error: Default::default(),
        connection: None,
        route: Some("debug fixture".into()),
    }
}

impl Ingress {
    #[cfg(debug_assertions)]
    pub fn receive_bytes_for_test(&self, bytes: &[u8]) {
        self.producer.receive_bytes(bytes);
    }
    pub fn close_and_retire(&mut self) -> usize {
        self.producer.active.store(false, Ordering::Release);
        if let Some(connection) = self.connection.take() {
            let _ = connection.close();
        }
        let mut retired = 0;
        while self.receiver.try_recv().is_ok() {
            retired += 1;
        }
        self.pending.store(0, Ordering::Release);
        let _ = self
            .retired
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                Some(value.saturating_add(retired as u64))
            });
        retired
    }

    pub fn status(&self) -> String {
        let error = self
            .last_error
            .lock()
            .ok()
            .and_then(|value| value.clone())
            .unwrap_or_else(|| "none".into());
        let last_cc = self
            .producer
            .last_received()
            .map(|(channel, cc, value)| format!("(channel={channel},cc={cc},value={value})"))
            .unwrap_or_else(|| "none".into());
        format!(
            "input={} epoch={} last_cc={} accepted={} applied={} ignored={} rejected={} retired={} overflow={} last_rejection={error}",
            self.route.as_deref().unwrap_or("unknown"),
            self.epoch.load(Ordering::Acquire),
            last_cc,
            self.accepted.load(Ordering::Relaxed),
            self.applied.load(Ordering::Relaxed),
            self.ignored.load(Ordering::Relaxed),
            self.rejected.load(Ordering::Relaxed),
            self.retired.load(Ordering::Relaxed),
            self.overflow.load(Ordering::Acquire)
        )
    }

    pub fn service_pending<F>(
        &mut self,
        rack: &mut Oxurack,
        config: &UserConfig,
        allowance: usize,
        mut admit: F,
    ) where
        F: FnMut() -> bool,
    {
        for _ in 0..allowance {
            if !admit() {
                break;
            }
            let event = match self.receiver.try_recv() {
                Ok(event) => event,
                Err(
                    std::sync::mpsc::TryRecvError::Empty
                    | std::sync::mpsc::TryRecvError::Disconnected,
                ) => break,
            };
            self.pending.fetch_sub(1, Ordering::AcqRel);
            if !admit() {
                saturating_inc(&self.retired);
                break;
            }
            if event.epoch != self.epoch.load(Ordering::Acquire) {
                saturating_inc(&self.retired);
                continue;
            }
            if let Some(mapping) = config
                .mappings
                .iter()
                .find(|mapping| mapping.channel == event.channel && mapping.cc == event.cc)
            {
                match apply(rack, mapping, event.value) {
                    Ok(()) => saturating_inc(&self.applied),
                    Err(error) => {
                        saturating_inc(&self.rejected);
                        if let Ok(mut last) = self.last_error.lock() {
                            *last = Some(error.to_string().chars().take(256).collect());
                        }
                    }
                }
            } else {
                saturating_inc(&self.ignored);
            }
        }
    }
}

impl Drop for Ingress {
    fn drop(&mut self) {
        self.close_and_retire();
    }
}

pub(super) fn apply(
    rack: &mut Oxurack,
    mapping: &Mapping,
    value: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    let current = rack.parameter(&mapping.module, &mapping.parameter)?;
    let next = convert(mapping, current, value)?;
    rack.execute_command(&CoreCommand::SetParameter {
        module: mapping.module.clone(),
        param: mapping.parameter.clone(),
        value: next,
    })?;
    Ok(())
}

fn convert(
    mapping: &Mapping,
    current: ParameterValue,
    value: u8,
) -> Result<ParameterValue, Box<dyn std::error::Error>> {
    Ok(match (&mapping.value, current) {
        (Conversion::Float { min, max }, ParameterValue::Float(_)) => {
            let mapped = match value {
                0 => *min,
                127 => *max,
                value => {
                    (*min as f64 + (*max as f64 - *min as f64) * f64::from(value) / 127.0) as f32
                }
            };
            ParameterValue::Float(mapped)
        }
        (Conversion::Int { min, max }, ParameterValue::Int(_)) => {
            let span = i128::from(*max) - i128::from(*min);
            ParameterValue::Int((i128::from(*min) + (span * i128::from(value) + 63) / 127) as i64)
        }
        (Conversion::Bool { threshold }, ParameterValue::Bool(_)) => {
            ParameterValue::Bool(value >= *threshold)
        }
        (Conversion::Choice { values }, ParameterValue::Bool(_))
            if values.iter().all(|v| matches!(v, ChoiceValue::Bool(_))) =>
        {
            match values[(usize::from(value) * values.len()) / 128] {
                ChoiceValue::Bool(v) => ParameterValue::Bool(v),
                _ => unreachable!(),
            }
        }
        (Conversion::Choice { values }, ParameterValue::Int(_))
            if values.iter().all(|v| matches!(v, ChoiceValue::Int(_))) =>
        {
            match values[(usize::from(value) * values.len()) / 128] {
                ChoiceValue::Int(v) => ParameterValue::Int(v),
                _ => unreachable!(),
            }
        }
        (Conversion::Choice { values }, ParameterValue::Float(_))
            if values.iter().all(|v| matches!(v, ChoiceValue::Float(_))) =>
        {
            match values[(usize::from(value) * values.len()) / 128] {
                ChoiceValue::Float(v) => ParameterValue::Float(v),
                _ => unreachable!(),
            }
        }
        (Conversion::Choice { values }, ParameterValue::String(_))
            if values.iter().all(|v| matches!(v, ChoiceValue::String(_))) =>
        {
            match &values[(usize::from(value) * values.len()) / 128] {
                ChoiceValue::String(v) => ParameterValue::String(v.clone()),
                _ => unreachable!(),
            }
        }
        _ => return Err("controller mapping type changed after preflight".into()),
    })
}

#[cfg(test)]
mod tests {
    use super::super::config::{ChoiceValue, Conversion};
    use super::*;
    use oxurack::{MidiDelivery, ObservationChange, ObservationStart, ScopeRecord, ScopeSelector};
    use oxurack_mod_clock::ClockModule;
    use oxurack_mod_lfo::LfoModule;
    use oxurack_mod_midiout::MidiOutModule;
    use oxurack_mod_turingmachine::TuringMachineModule;

    fn mapping(value: Conversion) -> Mapping {
        Mapping {
            channel: 1,
            cc: 0,
            module: "tm_main".into(),
            parameter: "inversion_probability".into(),
            value,
        }
    }

    fn rack_with_patch(patch: &std::path::Path) -> Oxurack {
        let mut rack = Oxurack::new();
        rack.try_install::<ClockModule>().unwrap();
        rack.try_install::<LfoModule>().unwrap();
        rack.try_install::<TuringMachineModule>().unwrap();
        rack.try_install::<MidiOutModule>().unwrap();
        rack.load_patch(patch).unwrap();
        rack.set_driver_mode(oxurack::SimulationDriver::Manual);
        rack
    }

    fn loaded_rack() -> Oxurack {
        let patch = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources/patches/turing-machine-midi.ron");
        rack_with_patch(&patch)
    }

    fn lfo_patch() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources/patches/turing-machine-lfo.ron")
    }

    fn configured_rack() -> Oxurack {
        let mut rack = rack_with_patch(&lfo_patch());
        rack.configure_scope(&[ScopeSelector::new("lfo_main", "bipolar_out")], 4096)
            .unwrap();
        rack
    }

    fn run_samples(rack: &mut Oxurack, count: usize) -> Vec<oxurack::MidiOutputEvent> {
        let mut midi = Vec::new();
        for _ in 0..count {
            assert_eq!(rack.advance_samples(1).unwrap(), 1);
            let sample_midi: Vec<_> = rack.drain_midi().collect();
            for event in &sample_midi {
                rack.record_scope_midi(*event, MidiDelivery::Generated);
            }
            midi.extend(sample_midi);
        }
        midi
    }

    fn trace_1000(rack: &mut Oxurack) -> (Vec<oxurack::MidiOutputEvent>, Vec<ScopeRecord>) {
        if rack.scope().is_none() {
            rack.configure_scope(&[ScopeSelector::new("lfo_main", "bipolar_out")], 4096)
                .unwrap();
        }
        rack.start();
        let midi = run_samples(rack, 1000);
        let scope = rack.scope().unwrap().records().copied().collect();
        rack.stop();
        (midi, scope)
    }

    #[test]
    fn cc_conversion_boundaries_and_full_integer_range_are_exact() {
        let float = mapping(Conversion::Float { min: 0.0, max: 1.0 });
        assert!(
            matches!(convert(&float, ParameterValue::Float(0.25), 0).unwrap(), ParameterValue::Float(v) if v == 0.0)
        );
        assert!(
            matches!(convert(&float, ParameterValue::Float(0.25), 127).unwrap(), ParameterValue::Float(v) if v == 1.0)
        );
        assert_eq!(
            convert(&float, ParameterValue::Float(0.25), 64).unwrap(),
            ParameterValue::Float((64.0 / 127.0) as f32)
        );
        let wide = mapping(Conversion::Float {
            min: -f32::MAX,
            max: f32::MAX,
        });
        for value in 0..=127 {
            let ParameterValue::Float(mapped) =
                convert(&wide, ParameterValue::Float(0.0), value).unwrap()
            else {
                unreachable!()
            };
            assert!(mapped.is_finite());
        }
        let common_int = mapping(Conversion::Int { min: 2, max: 16 });
        assert_eq!(
            convert(&common_int, ParameterValue::Int(2), 0).unwrap(),
            ParameterValue::Int(2)
        );
        assert_eq!(
            convert(&common_int, ParameterValue::Int(2), 64).unwrap(),
            ParameterValue::Int(9)
        );
        assert_eq!(
            convert(&common_int, ParameterValue::Int(2), 127).unwrap(),
            ParameterValue::Int(16)
        );
        let int = mapping(Conversion::Int {
            min: i64::MIN,
            max: i64::MAX,
        });
        assert_eq!(
            convert(&int, ParameterValue::Int(0), 0).unwrap(),
            ParameterValue::Int(i64::MIN)
        );
        assert_eq!(
            convert(&int, ParameterValue::Int(0), 127).unwrap(),
            ParameterValue::Int(i64::MAX)
        );
        let bool = mapping(Conversion::Bool { threshold: 64 });
        assert_eq!(
            convert(&bool, ParameterValue::Bool(false), 63).unwrap(),
            ParameterValue::Bool(false)
        );
        assert_eq!(
            convert(&bool, ParameterValue::Bool(false), 64).unwrap(),
            ParameterValue::Bool(true)
        );
    }

    #[test]
    fn choices_use_floor_partition_and_reject_type_mismatch() {
        let choice = mapping(Conversion::Choice {
            values: vec![
                ChoiceValue::String("a".into()),
                ChoiceValue::String("b".into()),
                ChoiceValue::String("c".into()),
            ],
        });
        for (value, expected) in [(42, "a"), (43, "b"), (85, "b"), (86, "c"), (127, "c")] {
            assert_eq!(
                convert(&choice, ParameterValue::String("a".into()), value).unwrap(),
                ParameterValue::String(expected.into())
            );
        }
        assert!(convert(&choice, ParameterValue::Int(1), 0).is_err());
    }

    #[test]
    fn decoder_accepts_only_three_byte_control_change_messages() {
        assert_eq!(decode(&[0xb0, 0, 0]), Some((1, 0, 0)));
        assert_eq!(decode(&[0xbf, 0, 64]), Some((16, 0, 64)));
        for bytes in [
            &[0xb0, 0][..],
            &[0xb0, 0, 0, 1][..],
            &[0x90, 60, 100][..],
            &[0xb0, 128, 0][..],
            &[0xf8][..],
        ] {
            assert!(decode(bytes).is_none());
        }
    }

    #[test]
    fn fixed_queue_latches_overflow_and_close_retires_queued_work() {
        let mut ingress = fixture(&[mapping(Conversion::Float { min: 0.0, max: 1.0 })]);
        for _ in 0..QUEUE_CAPACITY {
            ingress.receive_bytes_for_test(&[0xb0, 0, 64]);
        }
        assert_eq!(ingress.pending.load(Ordering::Acquire), QUEUE_CAPACITY);
        ingress.receive_bytes_for_test(&[0xb0, 0, 65]);
        assert!(ingress.overflow.load(Ordering::Acquire));
        assert_eq!(
            ingress.accepted.load(Ordering::Relaxed),
            QUEUE_CAPACITY as u64
        );
        assert_eq!(ingress.close_and_retire(), QUEUE_CAPACITY);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 0);
        assert_eq!(
            ingress.retired.load(Ordering::Relaxed),
            QUEUE_CAPACITY as u64
        );
        let closed = ingress.status();
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        assert_eq!(ingress.status(), closed);
    }

    #[test]
    fn raw_ingress_records_unmapped_cc_before_filter_without_queueing() {
        let map = mapping(Conversion::Float { min: 0.0, max: 1.0 });
        let mut ingress = fixture(std::slice::from_ref(&map));
        for index in 0..=QUEUE_CAPACITY {
            ingress.receive_bytes_for_test(&[0xb2, 74, (index % 128) as u8]);
        }
        assert_eq!(ingress.pending.load(Ordering::Acquire), 0);
        assert_eq!(ingress.accepted.load(Ordering::Relaxed), 0);
        assert_eq!(
            ingress.ignored.load(Ordering::Relaxed),
            (QUEUE_CAPACITY + 1) as u64
        );
        assert!(!ingress.overflow.load(Ordering::Acquire));
        assert!(
            ingress
                .status()
                .contains("last_cc=(channel=3,cc=74,value=0)")
        );
        for invalid in [
            &[0xb2, 74][..],
            &[0xb2, 74, 127, 0][..],
            &[0xb2, 128, 0][..],
            &[0x90, 60, 1][..],
            &[0xf8][..],
        ] {
            ingress.receive_bytes_for_test(invalid);
        }
        assert_eq!(
            ingress.ignored.load(Ordering::Relaxed),
            (QUEUE_CAPACITY + 6) as u64
        );
        assert!(
            ingress
                .status()
                .contains("last_cc=(channel=3,cc=74,value=0)")
        );
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 1);
        assert_eq!(ingress.accepted.load(Ordering::Relaxed), 1);
        assert_eq!(ingress.receiver.try_recv().unwrap().value, 127);
        ingress.pending.store(0, Ordering::Release);
        ingress.close_and_retire();
        let closed = ingress.status();
        ingress.receive_bytes_for_test(&[0xb0, 0, 1]);
        assert_eq!(ingress.status(), closed);
    }

    #[test]
    fn service_uses_same_fifo_and_admission_gate_before_each_event() {
        let map = mapping(Conversion::Float { min: 0.0, max: 1.0 });
        let config = UserConfig {
            mappings: vec![map.clone()],
            ..UserConfig::default()
        };
        let mut ingress = fixture(std::slice::from_ref(&map));
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        ingress.receive_bytes_for_test(&[0xb0, 0, 0]);
        let mut rack = loaded_rack();
        let mut gates = 0;
        ingress.service_pending(&mut rack, &config, 8, || {
            gates += 1;
            gates < 3
        });
        assert_eq!(gates, 3);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(1.0)
        );
        assert_eq!(ingress.pending.load(Ordering::Acquire), 1);
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 1);
        assert_eq!(ingress.accepted.load(Ordering::Relaxed), 2);
        assert_eq!(rack.sample_time().completed_samples(), 0);
        ingress.close_and_retire();
        assert_eq!(ingress.retired.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn service_respects_the_remaining_four_actions_and_keeps_fifo_tail() {
        let map = mapping(Conversion::Float { min: 0.0, max: 1.0 });
        let config = UserConfig {
            mappings: vec![map.clone()],
            ..UserConfig::default()
        };
        let mut ingress = fixture(std::slice::from_ref(&map));
        for value in 0..8 {
            ingress.receive_bytes_for_test(&[0xb0, 0, value * 16]);
        }
        let mut rack = loaded_rack();
        let front_limit = frontend_limit(true, 8);
        let remaining = remaining_actions(front_limit, 8);
        let mut gates = 0;
        ingress.service_pending(&mut rack, &config, remaining, || {
            gates += 1;
            true
        });
        assert_eq!(front_limit, 4);
        assert_eq!(remaining, 4);
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 4);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 4);
        assert_eq!(gates, 8);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(48.0 / 127.0)
        );
    }

    #[test]
    fn pending_controller_work_reserves_four_of_the_same_eight_actions() {
        assert_eq!(frontend_limit(false, 8), 8);
        assert_eq!(frontend_limit(true, 8), 4);
        assert_eq!(remaining_actions(4, 8), 4);
        assert_eq!(frontend_limit(true, 8) + remaining_actions(4, 8), 8);
        assert_eq!(remaining_actions(8, 8), 0);
    }

    #[test]
    fn epoch_advancement_is_checked_and_never_wraps() {
        let epoch = std::sync::atomic::AtomicU64::new(u64::MAX - 1);
        assert_eq!(advance_epoch(&epoch), Ok(u64::MAX - 1));
        assert_eq!(epoch.load(Ordering::Acquire), u64::MAX);
        assert!(advance_epoch(&epoch).is_err());
        assert_eq!(epoch.load(Ordering::Acquire), u64::MAX);
    }

    #[test]
    fn mapped_cc_fifo_emits_ordered_changes_and_saved_patch_replays_in_a_fresh_rack() {
        let probability = mapping(Conversion::Float { min: 0.0, max: 1.0 });
        let frequency = Mapping {
            channel: 1,
            cc: 16,
            module: "lfo_main".into(),
            parameter: "frequency_hz".into(),
            value: Conversion::Float { min: 0.1, max: 5.0 },
        };
        let config = UserConfig {
            mappings: vec![probability.clone(), frequency.clone()],
            ..UserConfig::default()
        };
        let mut rack = configured_rack();
        preflight(&rack, &config).unwrap();
        let mut direct_control = configured_rack();
        rack.start();
        direct_control.start();
        let mut mapped_midi = run_samples(&mut rack, 300);
        let mut direct_midi = run_samples(&mut direct_control, 300);
        assert_eq!(mapped_midi, direct_midi, "pre-edit 300-sample control");
        assert_eq!(rack.sample_time().completed_samples(), 300);
        assert_eq!(direct_control.sample_time().completed_samples(), 300);
        let mut cursor = rack.observe(ObservationStart::Now).unwrap();
        let before_time = rack.sample_time().completed_samples();
        let scope_before: Vec<_> = rack.scope().unwrap().records().copied().collect();
        let mut ingress = fixture(&config.mappings);
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        ingress.receive_bytes_for_test(&[0xb0, 16, 64]);
        ingress.service_pending(&mut rack, &config, 2, || true);
        assert_eq!(ingress.accepted.load(Ordering::Relaxed), 2);
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 2);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 0);
        assert_eq!(rack.sample_time().completed_samples(), before_time);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(1.0)
        );
        assert_eq!(
            rack.parameter("lfo_main", "frequency_hz").unwrap(),
            ParameterValue::Float((0.1f64 + 4.9f64 * 64.0 / 127.0) as f32)
        );
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            scope_before,
            "CC application does not create samples or Scope records"
        );
        let page = rack
            .read_observations(&mut cursor, std::num::NonZeroUsize::new(8).unwrap())
            .unwrap();
        let changes: Vec<_> = page
            .records
            .iter()
            .filter_map(|record| match &record.change {
                ObservationChange::Core(oxurack_core::OwnedChange::ParameterChanged {
                    module,
                    param,
                    previous,
                    new,
                    source: oxurack_core::ChangeSource::Command,
                }) => Some((
                    module.as_str(),
                    param.to_string(),
                    previous.clone(),
                    new.clone(),
                )),
                _ => None,
            })
            .collect();
        assert_eq!(
            changes,
            vec![
                (
                    "tm_main",
                    "inversion_probability".to_string(),
                    Some(ParameterValue::Float(0.25)),
                    ParameterValue::Float(1.0)
                ),
                (
                    "lfo_main",
                    "frequency_hz".to_string(),
                    Some(ParameterValue::Float(0.5)),
                    ParameterValue::Float((0.1f64 + 4.9f64 * 64.0 / 127.0) as f32)
                )
            ]
        );

        // Apply identical setters to the direct control at the same nonzero
        // completed-sample boundary as the queued CC pair.
        direct_control
            .execute_command(&CoreCommand::SetParameter {
                module: "tm_main".into(),
                param: "inversion_probability".into(),
                value: ParameterValue::Float(1.0),
            })
            .unwrap();
        direct_control
            .execute_command(&CoreCommand::SetParameter {
                module: "lfo_main".into(),
                param: "frequency_hz".into(),
                value: ParameterValue::Float((0.1f64 + 4.9f64 * 64.0 / 127.0) as f32),
            })
            .unwrap();
        mapped_midi.extend(run_samples(&mut rack, 700));
        direct_midi.extend(run_samples(&mut direct_control, 700));
        assert_eq!(mapped_midi, direct_midi);
        rack.stop();
        direct_control.stop();
        let mapped_midstream = (
            mapped_midi,
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
        );
        let direct_midstream = (
            direct_midi,
            direct_control
                .scope()
                .unwrap()
                .records()
                .copied()
                .collect::<Vec<_>>(),
        );
        assert_eq!(mapped_midstream, direct_midstream);

        let dir = std::env::temp_dir().join(format!("rack-live-cc-replay-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();
        let saved = dir.join("mapped.ron");
        rack.save_patch(&saved).unwrap();
        let mut replay = configured_rack();
        replay.load_patch(&saved).unwrap();
        assert_eq!(
            replay
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            ParameterValue::Float(1.0)
        );
        let mapped_frequency = (0.1f64 + 4.9f64 * 64.0 / 127.0) as f32;
        assert_eq!(
            replay.parameter("lfo_main", "frequency_hz").unwrap(),
            ParameterValue::Float(mapped_frequency)
        );
        let mut fresh_reference = configured_rack();
        fresh_reference
            .execute_command(&CoreCommand::SetParameter {
                module: "tm_main".into(),
                param: "inversion_probability".into(),
                value: ParameterValue::Float(1.0),
            })
            .unwrap();
        fresh_reference
            .execute_command(&CoreCommand::SetParameter {
                module: "lfo_main".into(),
                param: "frequency_hz".into(),
                value: ParameterValue::Float(mapped_frequency),
            })
            .unwrap();
        assert_eq!(
            fresh_reference
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            replay
                .parameter("tm_main", "inversion_probability")
                .unwrap()
        );
        assert_eq!(
            fresh_reference
                .parameter("lfo_main", "frequency_hz")
                .unwrap(),
            replay.parameter("lfo_main", "frequency_hz").unwrap()
        );
        let replay_trace = trace_1000(&mut replay);
        let reference_trace = trace_1000(&mut fresh_reference);
        assert_eq!(replay_trace, reference_trace);
        let signals: Vec<_> = replay_trace
            .1
            .iter()
            .filter_map(|record| match record {
                ScopeRecord::Signal { sample, value, .. } => Some((*sample, *value)),
                ScopeRecord::Midi { .. } => None,
                _ => None,
            })
            .collect();
        assert_eq!(
            signals.len(),
            1000,
            "complete Scope signal sample population"
        );
        assert!(signals.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(signals.windows(2).any(|pair| pair[0].1 != pair[1].1));
        assert!(!replay_trace.0.is_empty(), "saved patch emits MIDI");
        assert!(replay_trace.0.windows(2).any(|pair| pair[0] != pair[1]));

        let mut wrong_control = configured_rack();
        wrong_control
            .execute_command(&CoreCommand::SetParameter {
                module: "lfo_main".into(),
                param: "frequency_hz".into(),
                value: ParameterValue::Float(mapped_frequency),
            })
            .unwrap();
        assert_eq!(
            wrong_control.parameter("lfo_main", "frequency_hz").unwrap(),
            replay.parameter("lfo_main", "frequency_hz").unwrap(),
            "wrong control holds the other mapped parameter fixed"
        );
        assert_eq!(
            wrong_control
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            ParameterValue::Float(0.25)
        );
        let wrong_trace = trace_1000(&mut wrong_control);
        assert_ne!(
            replay_trace, wrong_trace,
            "wrong probability control diverges"
        );
        println!(
            "1000-sample CC replay: signals={} midi={} first-messages={:?}",
            signals.len(),
            replay_trace.0.len(),
            &replay_trace.0[..replay_trace.0.len().min(8)]
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn same_target_cc_fifo_preserves_both_changes_at_one_sample_boundary() {
        let first = mapping(Conversion::Float { min: 0.0, max: 1.0 });
        let second = Mapping {
            channel: 1,
            cc: 1,
            module: first.module.clone(),
            parameter: first.parameter.clone(),
            value: Conversion::Float { min: 0.0, max: 1.0 },
        };
        let config = UserConfig {
            mappings: vec![first.clone(), second],
            ..UserConfig::default()
        };
        let mut rack = configured_rack();
        preflight(&rack, &config).unwrap();
        rack.start();
        run_samples(&mut rack, 300);
        let boundary = rack.sample_time().completed_samples();
        let scope_before: Vec<_> = rack.scope().unwrap().records().copied().collect();
        let mut cursor = rack.observe(ObservationStart::Now).unwrap();
        let mut ingress = fixture(&config.mappings);
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        ingress.receive_bytes_for_test(&[0xb0, 1, 0]);
        ingress.service_pending(&mut rack, &config, 8, || true);

        assert_eq!(ingress.accepted.load(Ordering::Relaxed), 2);
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 2);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 0);
        assert_eq!(ingress.rejected.load(Ordering::Relaxed), 0);
        assert_eq!(ingress.retired.load(Ordering::Relaxed), 0);
        assert_eq!(rack.sample_time().completed_samples(), boundary);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(0.0)
        );
        assert!(
            rack.drain_midi().next().is_none(),
            "CC service emits no MIDI"
        );
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            scope_before,
            "CC service does not create Scope records"
        );

        let page = rack
            .read_observations(&mut cursor, std::num::NonZeroUsize::new(8).unwrap())
            .unwrap();
        let changes: Vec<_> = page
            .records
            .iter()
            .filter_map(|record| match &record.change {
                ObservationChange::Core(oxurack_core::OwnedChange::ParameterChanged {
                    module,
                    param,
                    previous,
                    new,
                    source: oxurack_core::ChangeSource::Command,
                }) => Some((
                    module.as_str(),
                    param.to_string(),
                    previous.clone(),
                    new.clone(),
                )),
                _ => None,
            })
            .collect();
        assert_eq!(
            changes,
            vec![
                (
                    "tm_main",
                    "inversion_probability".to_string(),
                    Some(ParameterValue::Float(0.25)),
                    ParameterValue::Float(1.0)
                ),
                (
                    "tm_main",
                    "inversion_probability".to_string(),
                    Some(ParameterValue::Float(1.0)),
                    ParameterValue::Float(0.0)
                )
            ]
        );
        rack.stop();
    }

    #[test]
    fn stale_missing_type_and_domain_cc_targets_never_publish_parameter_success() {
        let cases = [
            (
                "missing module",
                Mapping {
                    channel: 1,
                    cc: 0,
                    module: "missing_module".into(),
                    parameter: "frequency_hz".into(),
                    value: Conversion::Float { min: 0.0, max: 1.0 },
                },
                false,
            ),
            (
                "type changed",
                Mapping {
                    channel: 1,
                    cc: 0,
                    module: "clock_main".into(),
                    parameter: "ppqn".into(),
                    value: Conversion::Float { min: 0.0, max: 1.0 },
                },
                false,
            ),
            (
                "domain rejected",
                Mapping {
                    channel: 1,
                    cc: 0,
                    module: "lfo_main".into(),
                    parameter: "frequency_hz".into(),
                    value: Conversion::Float {
                        min: 0.0,
                        max: 200.0,
                    },
                },
                false,
            ),
            (
                "unloaded patch",
                mapping(Conversion::Float { min: 0.0, max: 1.0 }),
                true,
            ),
        ];
        for (name, mapping, unload) in cases {
            let config = UserConfig {
                mappings: vec![mapping.clone()],
                ..UserConfig::default()
            };
            let mut rack = rack_with_patch(&lfo_patch());
            if unload {
                rack.unload_patch().unwrap();
            }
            let before_sample = rack.sample_time().completed_samples();
            let mut cursor = rack.observe(oxurack::ObservationStart::Now).unwrap();
            let mut ingress = fixture(std::slice::from_ref(&mapping));
            ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
            ingress.service_pending(&mut rack, &config, 8, || true);
            assert_eq!(ingress.applied.load(Ordering::Relaxed), 0, "{name}");
            assert_eq!(ingress.rejected.load(Ordering::Relaxed), 1, "{name}");
            assert_eq!(
                rack.sample_time().completed_samples(),
                before_sample,
                "{name}"
            );
            let page = rack
                .read_observations(&mut cursor, std::num::NonZeroUsize::new(8).unwrap())
                .unwrap();
            assert!(
                !page.records.iter().any(|record| matches!(
                    &record.change,
                    ObservationChange::Core(oxurack_core::OwnedChange::ParameterChanged { .. })
                )),
                "{name}"
            );
        }
    }
}
