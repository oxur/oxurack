use std::sync::atomic::{AtomicBool, Ordering};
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
    sender: Option<SyncSender<CcEvent>>,
    route: Option<String>,
    connection: Option<MidiInputConnection<()>>,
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

fn decode(bytes: &[u8], epoch: u64) -> Option<CcEvent> {
    if bytes.len() != 3 || !(0xB0..=0xBF).contains(&bytes[0]) || bytes[1] > 127 || bytes[2] > 127 {
        return None;
    }
    Some(CcEvent {
        channel: (bytes[0] & 0x0f) + 1,
        cc: bytes[1],
        value: bytes[2],
        epoch,
    })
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
    let callback_overflow = overflow.clone();
    let pending = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let callback_pending = pending.clone();
    let epoch = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1));
    let callback_epoch = epoch.clone();
    let accepted = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let callback_accepted = accepted.clone();
    let ignored = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let callback_ignored = ignored.clone();
    let debug_sender = sender.clone();
    let connection = input.connect(
        selected,
        "oxurack rack-live controller",
        move |_stamp, bytes, _| {
            let Some(event) = decode(bytes, callback_epoch.load(Ordering::Acquire)) else {
                saturating_inc(&callback_ignored);
                return;
            };
            callback_pending.fetch_add(1, Ordering::AcqRel);
            match sender.try_send(event) {
                Ok(()) => {
                    saturating_inc(&callback_accepted);
                }
                Err(TrySendError::Full(_)) => {
                    callback_pending.fetch_sub(1, Ordering::AcqRel);
                    callback_overflow.store(true, Ordering::Release);
                }
                Err(TrySendError::Disconnected(_)) => {
                    callback_pending.fetch_sub(1, Ordering::AcqRel);
                    callback_overflow.store(true, Ordering::Release);
                }
            }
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
        connection: Some(connection),
        sender: Some(debug_sender),
        route: Some(format!("{selected_index}|{}", names[selected_index])),
    })
}

#[cfg(debug_assertions)]
pub(super) fn fixture() -> Ingress {
    let (sender, receiver) = std::sync::mpsc::sync_channel(QUEUE_CAPACITY);
    Ingress {
        receiver,
        overflow: Default::default(),
        pending: Default::default(),
        epoch: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1)),
        accepted: Default::default(),
        applied: Default::default(),
        ignored: Default::default(),
        rejected: Default::default(),
        retired: Default::default(),
        last_error: Default::default(),
        connection: None,
        sender: Some(sender),
        route: Some("debug fixture".into()),
    }
}

impl Ingress {
    #[cfg(debug_assertions)]
    pub fn inject(&self, channel: u8, cc: u8, value: u8) {
        self.pending.fetch_add(1, Ordering::AcqRel);
        let event = CcEvent {
            channel,
            cc,
            value,
            epoch: self.epoch.load(Ordering::Acquire),
        };
        match self.sender.as_ref().map(|sender| sender.try_send(event)) {
            Some(Ok(())) => saturating_inc(&self.accepted),
            _ => {
                self.pending.fetch_sub(1, Ordering::AcqRel);
                self.overflow.store(true, Ordering::Release);
            }
        }
    }
    pub fn close_and_retire(&mut self) -> usize {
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
        format!(
            "input={} accepted={} applied={} ignored={} rejected={} retired={} overflow={} last_rejection={error}",
            self.route.as_deref().unwrap_or("unknown"),
            self.accepted.load(Ordering::Relaxed),
            self.applied.load(Ordering::Relaxed),
            self.ignored.load(Ordering::Relaxed),
            self.rejected.load(Ordering::Relaxed),
            self.retired.load(Ordering::Relaxed),
            self.overflow.load(Ordering::Acquire)
        )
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
            ParameterValue::Float((min + (max - min) * f64::from(value) / 127.0) as f32)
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

    fn mapping(value: Conversion) -> Mapping {
        Mapping {
            channel: 1,
            cc: 0,
            module: "tm_main".into(),
            parameter: "p".into(),
            value,
        }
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
            ParameterValue::Float(64.0 / 127.0)
        );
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
        assert_eq!(
            decode(&[0xb0, 0, 0], 7).map(|event| (
                event.channel,
                event.cc,
                event.value,
                event.epoch
            )),
            Some((1, 0, 0, 7))
        );
        assert_eq!(
            decode(&[0xbf, 0, 64], 9).map(|event| (event.channel, event.cc, event.value)),
            Some((16, 0, 64))
        );
        for bytes in [
            &[0xb0, 0][..],
            &[0xb0, 0, 0, 1][..],
            &[0x90, 60, 100][..],
            &[0xb0, 128, 0][..],
            &[0xf8][..],
        ] {
            assert!(decode(bytes, 1).is_none());
        }
    }

    #[test]
    fn fixed_queue_latches_overflow_and_close_retires_queued_work() {
        let mut ingress = fixture();
        for _ in 0..QUEUE_CAPACITY {
            ingress.inject(1, 0, 64);
        }
        assert_eq!(ingress.pending.load(Ordering::Acquire), QUEUE_CAPACITY);
        ingress.inject(1, 0, 65);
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
    }

    #[test]
    fn pending_controller_work_reserves_four_of_the_same_eight_actions() {
        assert_eq!(frontend_limit(false, 8), 8);
        assert_eq!(frontend_limit(true, 8), 4);
        assert_eq!(remaining_actions(4, 8), 4);
        assert_eq!(frontend_limit(true, 8) + remaining_actions(4, 8), 8);
        assert_eq!(remaining_actions(8, 8), 0);
    }
}
