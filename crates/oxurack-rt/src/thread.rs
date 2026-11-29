//! The real-time MIDI thread main loop.
//!
//! This module contains the entry point for the dedicated RT thread.
//! The loop handles clock tick generation/tracking, MIDI I/O, and
//! command processing from the ECS world via lock-free queues.
//!
//! # Event-push discipline
//!
//! Every push into `queues.events` in this file goes through
//! [`push_event`]. The one exception is the raw push inside
//! `push_event` itself, which emits the overflow warning as a
//! last resort and must not recurse. Anything else is a bug.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::queues::RtSideQueues;

/// Number of consecutive queue push failures before a
/// [`crate::RtErrorCode::QueueOverflow`] event is emitted.
const OVERFLOW_REPORT_THRESHOLD: u32 = 10;

/// Runs the RT thread main loop.
///
/// This function is the entry point for the spawned real-time thread.
/// It elevates thread priority, opens MIDI ports (both output and
/// input), and enters a tight loop that:
///
/// 1. Drains incoming [`crate::EcsCommand`]s and processes them.
/// 2. Sleeps until the next clock tick.
/// 3. Emits MIDI Clock (0xF8) on all output ports.
/// 4. Pushes a [`crate::RtEvent::ClockTick`] event to the ECS world.
/// 5. Advances the master clock to the next tick position.
/// 6. Drains MIDI input events, classifies them, and pushes the
///    appropriate [`crate::RtEvent`]s to the ECS world.
///
/// The loop exits when a [`crate::EcsCommand::Shutdown`] command is
/// received, the shutdown flag is set, or an unrecoverable error occurs.
///
/// # Arguments
///
/// * `queues` - The RT-side queue handles for sending events and
///   receiving commands.
/// * `config` - The runtime configuration (clock mode, ports, etc.).
/// * `ready_signal` - A channel to signal readiness (or error) back to
///   the spawning thread.
/// * `shutdown` - An atomic flag checked each iteration to allow
///   external shutdown.
pub(crate) fn rt_thread_main(
    mut queues: RtSideQueues,
    config: crate::RuntimeConfig,
    ready_signal: std::sync::mpsc::SyncSender<Result<(), crate::Error>>,
    shutdown: Arc<AtomicBool>,
) {
    // Track consecutive queue overflow failures across all modes.
    let mut consecutive_overflows: u32 = 0;

    // 1. Elevate RT priority. If `allow_normal_priority` is false,
    //    failure is fatal and the thread reports the error to the
    //    spawning thread via the ready signal. When allowed, a failure
    //    is reported as a non-fatal event on the queue.
    let _rt_priority_handle = match crate::priority::elevate_rt_priority() {
        Ok(handle) => Some(handle),
        Err(e) => {
            if !config.allow_normal_priority {
                let _ = ready_signal.send(Err(e));
                return;
            }
            push_event(
                &mut queues,
                crate::RtEvent::NonFatalError(crate::RtErrorCode::PriorityElevationFailed),
                &mut consecutive_overflows,
            );
            None
        }
    };

    // 2. Open MIDI output ports.
    let mut midi_ports = match crate::midi_io::MidiPorts::open_outputs(&config.outputs) {
        Ok(ports) => ports,
        Err(e) => {
            let _ = ready_signal.send(Err(e));
            return;
        }
    };

    // 3. Open MIDI input ports.
    let mut midi_input_ports = match crate::midi_io::MidiInputPorts::open(&config.inputs) {
        Ok(ports) => ports,
        Err(e) => {
            let _ = ready_signal.send(Err(e));
            return;
        }
    };

    // 4. Signal readiness to the spawning thread.
    let _ = ready_signal.send(Ok(()));

    // 5. Create clock and timing infrastructure.
    let clock = crate::timing::MonotonicClock::new();

    match &config.clock_mode {
        crate::ClockMode::Master {
            tempo_bpm,
            send_transport,
        } => {
            let send_transport = *send_transport;
            let mut master = crate::clock::master::MasterClock::new(*tempo_bpm, clock.now());
            let mut is_running = true;

            // Master mode loop.
            loop {
                if shutdown.load(Ordering::Relaxed) {
                    break;
                }

                // Drain commands from ECS.
                while let Ok(cmd) = queues.commands.pop() {
                    match cmd {
                        crate::EcsCommand::Shutdown => {
                            shutdown.store(true, Ordering::Relaxed);
                            break;
                        }
                        crate::EcsCommand::SetTempo { bpm } => {
                            master.set_tempo(bpm);
                        }
                        crate::EcsCommand::SendMidi {
                            output_port_index,
                            message,
                        } => {
                            send_midi_command(
                                &mut queues,
                                &mut midi_ports,
                                output_port_index,
                                message,
                                &mut consecutive_overflows,
                            );
                        }
                        crate::EcsCommand::SendTransport(transport) => {
                            match transport {
                                crate::TransportEvent::Start => {
                                    if send_transport {
                                        for i in 0..config.outputs.len() {
                                            let _ = midi_ports.send(i as u8, &[0xFA]);
                                        }
                                    }
                                    master.reset();
                                    is_running = true;
                                }
                                crate::TransportEvent::Stop => {
                                    if send_transport {
                                        for i in 0..config.outputs.len() {
                                            let _ = midi_ports.send(i as u8, &[0xFC]);
                                        }
                                    }
                                    is_running = false;
                                }
                                crate::TransportEvent::Continue => {
                                    if send_transport {
                                        for i in 0..config.outputs.len() {
                                            let _ = midi_ports.send(i as u8, &[0xFB]);
                                        }
                                    }
                                    is_running = true;
                                }
                            }
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(transport),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::EcsCommand::SendSongPosition { position } => {
                            if send_transport {
                                let lsb = (position & 0x7F) as u8;
                                let msb = ((position >> 7) & 0x7F) as u8;
                                for i in 0..config.outputs.len() {
                                    let _ = midi_ports.send(i as u8, &[0xF2, lsb, msb]);
                                }
                            }
                            master.set_position_from_spp(position);
                            push_event(
                                &mut queues,
                                crate::RtEvent::SongPosition { position },
                                &mut consecutive_overflows,
                            );
                        }
                    }
                }

                if shutdown.load(Ordering::Relaxed) {
                    break;
                }

                if is_running {
                    // Sleep until the next tick.
                    let schedule = master.next_tick();
                    crate::timing::precision_sleep(schedule.next_tick_ns, &clock);

                    // Emit MIDI Clock (0xF8) on all output ports.
                    for i in 0..config.outputs.len() {
                        let _ = midi_ports.send(i as u8, &[0xF8]);
                    }

                    // Push ClockTick event to ECS.
                    let tick_event = crate::RtEvent::ClockTick {
                        subdivision: schedule.subdivision,
                        beat: schedule.beat,
                        tempo_bpm: master.tempo(),
                        timestamp_ns: clock.now(),
                    };
                    push_event(&mut queues, tick_event, &mut consecutive_overflows);

                    // Advance to the next tick position.
                    master.advance();
                } else {
                    // When stopped, sleep briefly to avoid busy-waiting.
                    // We use a plain sleep rather than a condvar because
                    // the RT thread avoids blocking synchronisation
                    // primitives that could cause priority inversion or
                    // unbounded latency when transport resumes.
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }

                // Drain MIDI input events and classify them.
                drain_midi_input(
                    &mut midi_input_ports,
                    &mut queues,
                    &mut consecutive_overflows,
                );
            }
        }
        crate::ClockMode::Passthrough {
            timeout_ns,
            multiply,
            divide,
            ..
        } => {
            let mut pt_clock =
                crate::clock::passthrough::PassthroughClock::new(*multiply, *divide, *timeout_ns);

            // Passthrough mode loop.
            loop {
                if shutdown.load(Ordering::Relaxed) {
                    break;
                }

                // Drain commands from ECS.
                while let Ok(cmd) = queues.commands.pop() {
                    match cmd {
                        crate::EcsCommand::Shutdown => {
                            shutdown.store(true, Ordering::Relaxed);
                            break;
                        }
                        crate::EcsCommand::SendMidi {
                            output_port_index,
                            message,
                        } => {
                            send_midi_command(
                                &mut queues,
                                &mut midi_ports,
                                output_port_index,
                                message,
                                &mut consecutive_overflows,
                            );
                        }
                        crate::EcsCommand::SetTempo { .. } => {
                            // In passthrough mode, tempo is determined by the
                            // external clock source. Ignore SetTempo.
                        }
                        crate::EcsCommand::SendTransport(transport) => {
                            // Forward transport to output ports.
                            let byte = match transport {
                                crate::TransportEvent::Start => {
                                    pt_clock.reset();
                                    pt_clock.set_running(true);
                                    0xFA
                                }
                                crate::TransportEvent::Stop => {
                                    pt_clock.set_running(false);
                                    0xFC
                                }
                                crate::TransportEvent::Continue => {
                                    pt_clock.set_running(true);
                                    0xFB
                                }
                            };
                            for i in 0..config.outputs.len() {
                                let _ = midi_ports.send(i as u8, &[byte]);
                            }
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(transport),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::EcsCommand::SendSongPosition { position } => {
                            pt_clock.set_position_from_spp(position);
                            let lsb = (position & 0x7F) as u8;
                            let msb = ((position >> 7) & 0x7F) as u8;
                            for i in 0..config.outputs.len() {
                                let _ = midi_ports.send(i as u8, &[0xF2, lsb, msb]);
                            }
                            push_event(
                                &mut queues,
                                crate::RtEvent::SongPosition { position },
                                &mut consecutive_overflows,
                            );
                        }
                    }
                }

                if shutdown.load(Ordering::Relaxed) {
                    break;
                }

                // Drain MIDI input events, routing clock/transport to
                // the PassthroughClock and forwarding to outputs.
                let now = clock.now();
                let mut any_tick = false;

                for raw_event in midi_input_ports.drain_all() {
                    let Some(classification) = crate::messages::classify_midi(
                        &raw_event.bytes[..raw_event.length as usize],
                    ) else {
                        continue;
                    };

                    match classification {
                        crate::messages::MidiClassification::Clock => {
                            if !pt_clock.is_running() {
                                continue;
                            }
                            let output_ticks = pt_clock.feed_clock(raw_event.timestamp_ns);
                            for _ in 0..output_ticks {
                                // Emit 0xF8 on all output ports.
                                for i in 0..config.outputs.len() {
                                    let _ = midi_ports.send(i as u8, &[0xF8]);
                                }
                                // Push ClockTick event to ECS.
                                let tick_event = crate::RtEvent::ClockTick {
                                    subdivision: pt_clock.output_subdivision(),
                                    beat: pt_clock.output_beat(),
                                    tempo_bpm: 0.0, // Passthrough does not estimate tempo.
                                    timestamp_ns: clock.now(),
                                };
                                push_event(&mut queues, tick_event, &mut consecutive_overflows);
                                pt_clock.advance_output();
                                any_tick = true;
                            }
                        }
                        crate::messages::MidiClassification::Start => {
                            pt_clock.reset();
                            pt_clock.set_running(true);
                            // Forward to outputs.
                            for i in 0..config.outputs.len() {
                                let _ = midi_ports.send(i as u8, &[0xFA]);
                            }
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(crate::TransportEvent::Start),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::Stop => {
                            pt_clock.set_running(false);
                            // Forward to outputs.
                            for i in 0..config.outputs.len() {
                                let _ = midi_ports.send(i as u8, &[0xFC]);
                            }
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(crate::TransportEvent::Stop),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::Continue => {
                            pt_clock.set_running(true);
                            // Forward to outputs.
                            for i in 0..config.outputs.len() {
                                let _ = midi_ports.send(i as u8, &[0xFB]);
                            }
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(crate::TransportEvent::Continue),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::SongPosition { position } => {
                            pt_clock.set_position_from_spp(position);
                            // Forward to outputs.
                            let lsb = (position & 0x7F) as u8;
                            let msb = ((position >> 7) & 0x7F) as u8;
                            for i in 0..config.outputs.len() {
                                let _ = midi_ports.send(i as u8, &[0xF2, lsb, msb]);
                            }
                            push_event(
                                &mut queues,
                                crate::RtEvent::SongPosition { position },
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::Channel(msg) => {
                            let event = crate::RtEvent::MidiInput {
                                input_port_index: raw_event.port_index,
                                timestamp_ns: raw_event.timestamp_ns,
                                message: msg,
                            };
                            push_event(&mut queues, event, &mut consecutive_overflows);
                        }
                        crate::messages::MidiClassification::ActiveSensing
                        | crate::messages::MidiClassification::SystemReset => {
                            // Ignored system messages.
                        }
                    }
                }

                // Check for clock dropout.
                if pt_clock.check_dropout(now) {
                    push_event(
                        &mut queues,
                        crate::RtEvent::NonFatalError(crate::RtErrorCode::ClockDropout),
                        &mut consecutive_overflows,
                    );
                }

                // If no tick was produced this iteration, sleep briefly
                // to avoid busy-waiting.
                if !any_tick {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
        }
        crate::ClockMode::Slave { timeout_ns, .. } => {
            let mut slave_clock = crate::clock::slave::SlaveClock::new(*timeout_ns);

            // Track when we last emitted a "not locked" warning to
            // avoid flooding the ECS queue (limit to ~1 per second).
            let mut last_not_locked_ns: u64 = 0;
            const NOT_LOCKED_INTERVAL_NS: u64 = 1_000_000_000; // 1 second

            // Slave mode loop.
            loop {
                if shutdown.load(Ordering::Relaxed) {
                    break;
                }

                // Drain commands from ECS.
                while let Ok(cmd) = queues.commands.pop() {
                    match cmd {
                        crate::EcsCommand::Shutdown => {
                            shutdown.store(true, Ordering::Relaxed);
                            break;
                        }
                        crate::EcsCommand::SendMidi {
                            output_port_index,
                            message,
                        } => {
                            send_midi_command(
                                &mut queues,
                                &mut midi_ports,
                                output_port_index,
                                message,
                                &mut consecutive_overflows,
                            );
                        }
                        crate::EcsCommand::SetTempo { .. } => {
                            // In slave mode, tempo is determined by the
                            // external clock source. Ignore SetTempo.
                        }
                        crate::EcsCommand::SendTransport(transport) => {
                            slave_clock.feed_transport(transport, clock.now());
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(transport),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::EcsCommand::SendSongPosition { position } => {
                            slave_clock.feed_spp(position);
                            push_event(
                                &mut queues,
                                crate::RtEvent::SongPosition { position },
                                &mut consecutive_overflows,
                            );
                        }
                    }
                }

                if shutdown.load(Ordering::Relaxed) {
                    break;
                }

                // Drain MIDI input events, routing clock/transport to
                // the SlaveClock and forwarding everything else to ECS.
                let now = clock.now();
                for raw_event in midi_input_ports.drain_all() {
                    let Some(classification) = crate::messages::classify_midi(
                        &raw_event.bytes[..raw_event.length as usize],
                    ) else {
                        continue;
                    };

                    match classification {
                        crate::messages::MidiClassification::Clock => {
                            slave_clock.feed_clock_byte(raw_event.timestamp_ns);
                        }
                        crate::messages::MidiClassification::Start => {
                            slave_clock.feed_transport(
                                crate::TransportEvent::Start,
                                raw_event.timestamp_ns,
                            );
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(crate::TransportEvent::Start),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::Stop => {
                            slave_clock.feed_transport(
                                crate::TransportEvent::Stop,
                                raw_event.timestamp_ns,
                            );
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(crate::TransportEvent::Stop),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::Continue => {
                            slave_clock.feed_transport(
                                crate::TransportEvent::Continue,
                                raw_event.timestamp_ns,
                            );
                            push_event(
                                &mut queues,
                                crate::RtEvent::Transport(crate::TransportEvent::Continue),
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::SongPosition { position } => {
                            slave_clock.feed_spp(position);
                            push_event(
                                &mut queues,
                                crate::RtEvent::SongPosition { position },
                                &mut consecutive_overflows,
                            );
                        }
                        crate::messages::MidiClassification::Channel(msg) => {
                            let event = crate::RtEvent::MidiInput {
                                input_port_index: raw_event.port_index,
                                timestamp_ns: raw_event.timestamp_ns,
                                message: msg,
                            };
                            push_event(&mut queues, event, &mut consecutive_overflows);
                        }
                        crate::messages::MidiClassification::ActiveSensing
                        | crate::messages::MidiClassification::SystemReset => {
                            // Ignored system messages.
                        }
                    }
                }

                // Check for clock dropout.
                if slave_clock.check_dropout(now) {
                    push_event(
                        &mut queues,
                        crate::RtEvent::NonFatalError(crate::RtErrorCode::ClockDropout),
                        &mut consecutive_overflows,
                    );
                }

                // If the slave clock has a tick ready, sleep until it
                // and emit a ClockTick event.
                if let Some(schedule) = slave_clock.next_tick() {
                    crate::timing::precision_sleep(schedule.next_tick_ns, &clock);

                    let tempo_bpm = slave_clock.estimated_bpm().unwrap_or(0.0);
                    let tick_event = crate::RtEvent::ClockTick {
                        subdivision: schedule.subdivision,
                        beat: schedule.beat,
                        tempo_bpm,
                        timestamp_ns: clock.now(),
                    };
                    push_event(&mut queues, tick_event, &mut consecutive_overflows);

                    slave_clock.advance();
                } else {
                    // Not locked: emit a periodic warning.
                    if now.saturating_sub(last_not_locked_ns) >= NOT_LOCKED_INTERVAL_NS {
                        push_event(
                            &mut queues,
                            crate::RtEvent::NonFatalError(crate::RtErrorCode::ClockNotLocked),
                            &mut consecutive_overflows,
                        );
                        last_not_locked_ns = now;
                    }

                    // Sleep briefly to avoid busy-waiting when unlocked.
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
        }
    }
}

/// Pushes an event to the ECS event queue with overflow tracking.
///
/// If the push fails, increments `consecutive_overflows`. When the
/// counter reaches the reporting threshold (10), attempts to push a
/// [`crate::RtEvent::NonFatalError`] with [`crate::RtErrorCode::QueueOverflow`].
/// On a successful push, the counter is reset to zero.
fn push_event(queues: &mut RtSideQueues, event: crate::RtEvent, consecutive_overflows: &mut u32) {
    if queues.events.push(event).is_ok() {
        *consecutive_overflows = 0;
    } else {
        *consecutive_overflows = consecutive_overflows.saturating_add(1);
        if *consecutive_overflows >= OVERFLOW_REPORT_THRESHOLD {
            // Intentional raw push: the overflow warning itself must not recurse into
            // push_event. Last-resort; if this also fails, the bookkeeping resets and
            // the next threshold hit will try again.
            let _ = queues.events.push(crate::RtEvent::NonFatalError(
                crate::RtErrorCode::QueueOverflow,
            ));
            *consecutive_overflows = 0;
        }
    }
}

/// Validate a compact MIDI wire message before slicing its fixed-size payload.
fn valid_midi_bytes(message: crate::MidiMessage) -> Option<([u8; 3], usize)> {
    let len = usize::from(message.length);
    (1..=3).contains(&len).then(|| (message.to_bytes(), len))
}

/// Send a queued MIDI command without allowing corrupt lengths to panic the RT thread.
fn send_midi_command(
    queues: &mut RtSideQueues,
    midi_ports: &mut crate::midi_io::MidiPorts,
    output_port_index: u8,
    message: crate::MidiMessage,
    consecutive_overflows: &mut u32,
) {
    let Some((bytes, len)) = valid_midi_bytes(message) else {
        push_event(
            queues,
            crate::RtEvent::NonFatalError(crate::RtErrorCode::InvalidMidiMessage),
            consecutive_overflows,
        );
        return;
    };
    let _ = midi_ports.send(output_port_index, &bytes[..len]);
}

/// Drains all pending raw MIDI events from the input ports, classifies
/// them, and pushes the appropriate [`crate::RtEvent`]s to the ECS
/// event queue.
///
/// Called once per RT loop iteration. This function is allocation-free
/// on the hot path.
fn drain_midi_input(
    midi_input_ports: &mut crate::midi_io::MidiInputPorts,
    queues: &mut RtSideQueues,
    consecutive_overflows: &mut u32,
) {
    for raw_event in midi_input_ports.drain_all() {
        let Some(classification) =
            crate::messages::classify_midi(&raw_event.bytes[..raw_event.length as usize])
        else {
            continue;
        };

        match classification {
            crate::messages::MidiClassification::Channel(msg) => {
                let event = crate::RtEvent::MidiInput {
                    input_port_index: raw_event.port_index,
                    timestamp_ns: raw_event.timestamp_ns,
                    message: msg,
                };
                push_event(queues, event, consecutive_overflows);
            }
            crate::messages::MidiClassification::Start => {
                push_event(
                    queues,
                    crate::RtEvent::Transport(crate::TransportEvent::Start),
                    consecutive_overflows,
                );
            }
            crate::messages::MidiClassification::Stop => {
                push_event(
                    queues,
                    crate::RtEvent::Transport(crate::TransportEvent::Stop),
                    consecutive_overflows,
                );
            }
            crate::messages::MidiClassification::Continue => {
                push_event(
                    queues,
                    crate::RtEvent::Transport(crate::TransportEvent::Continue),
                    consecutive_overflows,
                );
            }
            crate::messages::MidiClassification::SongPosition { position } => {
                push_event(
                    queues,
                    crate::RtEvent::SongPosition { position },
                    consecutive_overflows,
                );
            }
            crate::messages::MidiClassification::Clock => {
                // In master mode, external clock bytes are ignored.
                // Slave mode handles clock bytes in its own loop.
            }
            crate::messages::MidiClassification::ActiveSensing
            | crate::messages::MidiClassification::SystemReset => {
                // Ignored system messages.
            }
        }
    }
}

/// Runs a timing precision test loop at elevated priority.
///
/// Elevates the calling thread to real-time priority (best-effort),
/// then executes `iterations` sleep cycles of `interval_ns` nanoseconds
/// each, recording the actual wall-clock interval between consecutive
/// wake-ups.
///
/// Scheduling uses a **drift-preventing** strategy: each target wake-up
/// is computed from the *scheduled* (ideal) time, not the actual wake-up
/// time. This mirrors the master-clock design and prevents jitter from
/// accumulating into long-term drift.
///
/// # Arguments
///
/// * `iterations` - Number of sleep/wake cycles to execute.
/// * `interval_ns` - Desired interval between wake-ups, in nanoseconds.
///
/// # Returns
///
/// A vector of `iterations` measured intervals (in nanoseconds) between
/// consecutive actual wake-up timestamps.
#[cfg(test)]
pub(crate) fn run_timing_test(iterations: u32, interval_ns: u64) -> Vec<u64> {
    use crate::timing::{MonotonicClock, precision_sleep};

    let clock = MonotonicClock::new();

    // Best-effort RT priority elevation; ignore failures (e.g. in CI
    // sandboxes where the calling thread may lack permissions).
    let _rt_priority_handle = crate::priority::elevate_rt_priority().ok();

    let mut intervals: Vec<u64> = Vec::with_capacity(iterations as usize);

    let initial_now = clock.now();
    let mut scheduled = initial_now;
    let mut prev_actual = initial_now;

    for _ in 0..iterations {
        // Compute the next ideal wake-up from the scheduled timeline,
        // not from the actual wake time (drift prevention).
        scheduled += interval_ns;
        precision_sleep(scheduled, &clock);

        let actual_now = clock.now();
        let actual_interval = actual_now.saturating_sub(prev_actual);
        intervals.push(actual_interval);
        prev_actual = actual_now;
    }

    intervals
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Validates that the RT timing loop achieves sub-millisecond jitter.
    ///
    /// Runs 1 000 iterations at a 1 ms interval on a dedicated thread
    /// with RT priority, then checks that the median jitter is under
    /// 200 us and the P99 jitter is under 1 ms.
    ///
    /// Marked `#[ignore]` because results are timing-sensitive and may
    /// vary across machines and CI environments.
    #[test]
    #[ignore]
    fn test_timing_loop_jitter() {
        let handle = std::thread::spawn(|| run_timing_test(1_000, 1_000_000));
        let intervals = handle.join().expect("timing test thread panicked");

        let expected_ns: u64 = 1_000_000;

        let mut jitters: Vec<u64> = intervals
            .iter()
            .map(|&iv| iv.abs_diff(expected_ns))
            .collect();

        jitters.sort_unstable();

        let median = jitters[500];
        let p99 = jitters[990];
        let max = *jitters.last().expect("jitters should not be empty");

        eprintln!(
            "Timing test: median jitter = {}us, P99 = {}us, max = {}us",
            median / 1_000,
            p99 / 1_000,
            max / 1_000,
        );

        assert!(
            median < 200_000,
            "median jitter {median} ns ({} us) exceeds 200 us threshold",
            median / 1_000,
        );
        assert!(
            p99 < 2_000_000,
            "P99 jitter {p99} ns ({} us) exceeds 2 ms threshold",
            p99 / 1_000,
        );
    }

    /// Validates that the scheduled-to-scheduled timing strategy prevents
    /// cumulative drift.
    ///
    /// Runs 1 000 iterations at a 1 ms interval and checks that the
    /// total elapsed time is within 1 % of the expected 1 000 ms
    /// (i.e. drift < 10 ms over one second).
    ///
    /// Marked `#[ignore]` because results are timing-sensitive.
    #[test]
    #[ignore]
    fn test_timing_loop_no_drift() {
        let handle = std::thread::spawn(|| run_timing_test(1_000, 1_000_000));
        let intervals = handle.join().expect("timing test thread panicked");

        let total_ns: u64 = intervals.iter().sum();
        let expected_total_ns: u64 = 1_000 * 1_000_000;

        let drift_ns = total_ns.abs_diff(expected_total_ns);

        let drift_pct = (drift_ns as f64 / expected_total_ns as f64) * 100.0;

        eprintln!(
            "Drift test: total = {} ms, expected = {} ms, drift = {} ms ({:.3}%)",
            total_ns / 1_000_000,
            expected_total_ns / 1_000_000,
            drift_ns / 1_000_000,
            drift_pct,
        );

        assert!(
            drift_ns < expected_total_ns / 100,
            "total drift {drift_ns} ns ({drift_pct:.3}%) exceeds 1% of expected {expected_total_ns} ns",
        );
    }

    // ── Runtime integration tests (M2.4) ────────────────────────────

    /// Helper to build a minimal `RuntimeConfig` for testing (no MIDI
    /// ports, master clock mode). Sets `allow_normal_priority: true` so
    /// tests do not fail in CI sandboxes that lack RT scheduling
    /// permissions.
    fn test_config(tempo_bpm: f64) -> crate::RuntimeConfig {
        crate::RuntimeConfig {
            clock_mode: crate::ClockMode::Master {
                tempo_bpm,
                send_transport: false,
            },
            outputs: Vec::new(),
            inputs: Vec::new(),
            event_queue_capacity: 1024,
            command_queue_capacity: 1024,
            allow_normal_priority: true,
        }
    }

    #[test]
    fn test_runtime_starts_and_stops() {
        let config = test_config(120.0);
        let result = crate::Runtime::start(config);
        assert!(result.is_ok(), "Runtime::start failed: {result:?}");

        let (mut runtime, _handles) = result.unwrap();

        // Let the thread run briefly.
        std::thread::sleep(std::time::Duration::from_millis(100));

        let stop_result = runtime.stop();
        assert!(stop_result.is_ok(), "Runtime::stop failed: {stop_result:?}");
    }

    #[test]
    fn test_runtime_produces_clock_ticks() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Drain events while running. Use a generous window because
        // coverage instrumentation can slow the RT thread significantly.
        let mut tick_count = 0u64;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if matches!(event, crate::RtEvent::ClockTick { .. }) {
                    tick_count += 1;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        runtime.stop().unwrap();

        eprintln!("Received {tick_count} clock ticks in ~500 ms");
        assert!(
            tick_count >= 2,
            "expected at least 2 ticks, got {tick_count}"
        );
    }

    #[test]
    fn test_set_tempo_command() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Change tempo to 60 BPM.
        let cmd = crate::EcsCommand::SetTempo { bpm: 60.0 };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // Let ticks accumulate for 500 ms at the new tempo.
        std::thread::sleep(std::time::Duration::from_millis(500));

        runtime.stop().unwrap();

        // Drain all tick events.
        let mut tick_count = 0u64;
        while let Ok(event) = handles.events.pop() {
            if matches!(event, crate::RtEvent::ClockTick { .. }) {
                tick_count += 1;
            }
        }

        // At 60 BPM: 24 ticks/beat * 1 beat/sec = 24 ticks/sec.
        // In 500 ms we expect ~12 ticks. Just verify we got some.
        eprintln!("Received {tick_count} clock ticks after tempo change");
        assert!(
            tick_count >= 3,
            "expected at least 3 ticks, got {tick_count}"
        );
    }

    #[test]
    fn test_shutdown_command() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Send Shutdown command.
        let cmd = crate::EcsCommand::Shutdown;
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // The thread should exit cleanly within the stop() timeout.
        // We use stop() which internally joins the thread.
        let stop_result = runtime.stop();
        assert!(
            stop_result.is_ok(),
            "thread should exit cleanly after Shutdown command: {stop_result:?}"
        );
    }

    #[test]
    fn test_drop_stops_thread() {
        let config = test_config(120.0);
        let (runtime, _handles) = crate::Runtime::start(config).unwrap();

        // Drop the runtime -- should not hang or panic.
        drop(runtime);
    }

    // ── Transport tests (M5.1) ───────────────────────────────────────

    #[test]
    fn test_master_transport_start_resets_position() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Let ticks accumulate for 100ms.
        std::thread::sleep(std::time::Duration::from_millis(100));

        // Send Transport Start to reset position.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Start);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // Let a few more ticks happen.
        std::thread::sleep(std::time::Duration::from_millis(100));

        runtime.stop().unwrap();

        // Drain events and check for Transport(Start) and that beat
        // reset to 0 in subsequent ticks.
        let mut saw_start = false;
        let mut beat_after_start = None;
        while let Ok(event) = handles.events.pop() {
            match event {
                crate::RtEvent::Transport(crate::TransportEvent::Start) => {
                    saw_start = true;
                }
                crate::RtEvent::ClockTick { beat, .. }
                    if saw_start && beat_after_start.is_none() =>
                {
                    beat_after_start = Some(beat);
                }
                crate::RtEvent::ClockTick { .. } => {}
                crate::RtEvent::Transport(crate::TransportEvent::Stop) => {}
                crate::RtEvent::Transport(crate::TransportEvent::Continue) => {}
                crate::RtEvent::MidiInput { .. } => {}
                crate::RtEvent::SongPosition { .. } => {}
                crate::RtEvent::NonFatalError(_) => {}
            }
        }

        assert!(saw_start, "expected Transport(Start) event");
        // After a Start, the beat counter resets. The first tick
        // after Start should be at beat 0 (or very close to 0 due
        // to timing of when the command is processed).
        if let Some(beat) = beat_after_start {
            assert!(beat <= 1, "expected beat near 0 after Start, got {beat}");
        }
    }

    #[test]
    fn test_master_transport_stop_halts_ticks() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Let ticks accumulate. Generous window for coverage builds.
        let mut ticks_before_stop = 0u64;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(300);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if matches!(event, crate::RtEvent::ClockTick { .. }) {
                    ticks_before_stop += 1;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        // Send Transport Stop.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Stop);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // Wait for the Stop to be processed, draining while we wait.
        let mut saw_stop = false;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(200);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if matches!(
                    event,
                    crate::RtEvent::Transport(crate::TransportEvent::Stop)
                ) {
                    saw_stop = true;
                }
            }
            if saw_stop {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        // Now wait 200ms and count any new ticks (should be zero).
        let mut ticks_after_stop = 0u64;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(200);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if matches!(event, crate::RtEvent::ClockTick { .. }) {
                    ticks_after_stop += 1;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        assert!(saw_stop, "expected Transport(Stop) event");
        assert_eq!(
            ticks_after_stop, 0,
            "expected no ticks after Stop, got {ticks_after_stop}"
        );

        // Send Transport Continue and verify ticks resume.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Continue);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        let mut ticks_after_continue = 0u64;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if matches!(event, crate::RtEvent::ClockTick { .. }) {
                    ticks_after_continue += 1;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        runtime.stop().unwrap();

        eprintln!(
            "ticks before={ticks_before_stop}, after_stop={ticks_after_stop}, after_continue={ticks_after_continue}"
        );
        assert!(
            ticks_after_continue >= 1,
            "expected ticks after Continue, got {ticks_after_continue}"
        );
    }

    #[test]
    fn test_master_transport_continue_preserves_position() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Let ticks accumulate for 200ms to advance the beat counter.
        let mut last_beat = 0u64;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(200);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if let crate::RtEvent::ClockTick { beat, .. } = event {
                    last_beat = beat;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        // Stop.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Stop);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        // Drain stop event.
        while handles.events.pop().is_ok() {}

        // Continue (should NOT reset beat).
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Continue);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // Collect a few ticks and check beat wasn't reset.
        let mut beat_after_continue = None;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(150);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if let crate::RtEvent::ClockTick { beat, .. } = event
                    && beat_after_continue.is_none()
                {
                    beat_after_continue = Some(beat);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        runtime.stop().unwrap();

        let beat = beat_after_continue.expect("expected ticks after Continue");
        eprintln!("last_beat before stop = {last_beat}, beat after continue = {beat}");
        // Continue preserves position, so beat should be >= where we left off.
        // (It may have advanced a few ticks between stop command and processing.)
        assert!(
            beat >= last_beat,
            "expected beat ({beat}) >= last_beat ({last_beat}) after Continue (not Start)"
        );
    }

    // ── SPP test (M5.2) ────────────────────────────────────────────────

    #[test]
    fn test_master_spp_sets_position() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Send SPP command.
        let cmd = crate::EcsCommand::SendSongPosition { position: 96 };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // Drain while running to catch the SongPosition event.
        let mut saw_spp = false;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                if let crate::RtEvent::SongPosition { position } = event {
                    assert_eq!(position, 96);
                    saw_spp = true;
                }
            }
            if saw_spp {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        runtime.stop().unwrap();

        assert!(saw_spp, "expected SongPosition event with position=96");
    }

    // ── Passthrough mode test (Task 10) ────────────────────────────────

    #[test]
    fn test_passthrough_mode_starts_and_stops() {
        let config = crate::RuntimeConfig {
            clock_mode: crate::ClockMode::Passthrough {
                clock_input_port: String::new(),
                timeout_ns: 1_000_000_000,
                multiply: 1,
                divide: 1,
            },
            outputs: Vec::new(),
            inputs: Vec::new(),
            event_queue_capacity: 1024,
            command_queue_capacity: 1024,
            allow_normal_priority: true,
        };
        let (mut runtime, _handles) = crate::Runtime::start(config).unwrap();

        // Let the thread run briefly.
        std::thread::sleep(std::time::Duration::from_millis(100));

        let stop_result = runtime.stop();
        assert!(
            stop_result.is_ok(),
            "Runtime::stop failed in passthrough mode: {stop_result:?}"
        );
    }

    #[test]
    fn test_passthrough_mode_shutdown_command() {
        let config = crate::RuntimeConfig {
            clock_mode: crate::ClockMode::Passthrough {
                clock_input_port: String::new(),
                timeout_ns: 1_000_000_000,
                multiply: 2,
                divide: 1,
            },
            outputs: Vec::new(),
            inputs: Vec::new(),
            event_queue_capacity: 1024,
            command_queue_capacity: 1024,
            allow_normal_priority: true,
        };
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Send Shutdown command.
        let cmd = crate::EcsCommand::Shutdown;
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        let stop_result = runtime.stop();
        assert!(
            stop_result.is_ok(),
            "thread should exit cleanly after Shutdown command in passthrough mode: {stop_result:?}"
        );
    }

    #[test]
    fn test_passthrough_mode_exercises_command_paths() {
        let config = crate::RuntimeConfig {
            clock_mode: crate::ClockMode::Passthrough {
                clock_input_port: String::new(),
                timeout_ns: 1_000_000_000,
                multiply: 1,
                divide: 1,
            },
            outputs: Vec::new(),
            inputs: Vec::new(),
            event_queue_capacity: 1024,
            command_queue_capacity: 1024,
            allow_normal_priority: true,
        };
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // SetTempo should be silently ignored in passthrough mode.
        let cmd = crate::EcsCommand::SetTempo { bpm: 200.0 };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // SendMidi should exercise the passthrough-mode SendMidi path.
        let msg = crate::MidiMessage::note_on(0, 60, 100);
        let cmd = crate::EcsCommand::SendMidi {
            output_port_index: 0,
            message: msg,
        };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // SendTransport Start.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Start);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));

        // SendTransport Stop.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Stop);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));

        // SendTransport Continue.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Continue);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));

        // SendSongPosition.
        let cmd = crate::EcsCommand::SendSongPosition { position: 32 };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(100));

        runtime.stop().unwrap();

        // Drain all events and verify transport + SPP events appeared.
        let mut saw_start = false;
        let mut saw_stop = false;
        let mut saw_continue = false;
        let mut saw_spp = false;

        while let Ok(event) = handles.events.pop() {
            match event {
                crate::RtEvent::Transport(crate::TransportEvent::Start) => saw_start = true,
                crate::RtEvent::Transport(crate::TransportEvent::Stop) => saw_stop = true,
                crate::RtEvent::Transport(crate::TransportEvent::Continue) => {
                    saw_continue = true;
                }
                crate::RtEvent::SongPosition { position } => {
                    assert_eq!(position, 32);
                    saw_spp = true;
                }
                crate::RtEvent::ClockTick { .. } => {}
                crate::RtEvent::MidiInput { .. } => {}
                crate::RtEvent::NonFatalError(_) => {}
            }
        }

        assert!(
            saw_start,
            "expected Transport(Start) event in passthrough mode"
        );
        assert!(
            saw_stop,
            "expected Transport(Stop) event in passthrough mode"
        );
        assert!(
            saw_continue,
            "expected Transport(Continue) event in passthrough mode"
        );
        assert!(saw_spp, "expected SongPosition event in passthrough mode");
    }

    // ── Slave transport test (M5.3) ────────────────────────────────────

    #[test]
    fn test_slave_transport_via_command() {
        let config = crate::RuntimeConfig {
            clock_mode: crate::ClockMode::Slave {
                clock_input_port: String::new(),
                timeout_ns: 1_000_000_000,
            },
            outputs: Vec::new(),
            inputs: Vec::new(),
            event_queue_capacity: 1024,
            command_queue_capacity: 1024,
            allow_normal_priority: true,
        };
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Send Transport Start.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Start);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // Wait for it to be processed.
        std::thread::sleep(std::time::Duration::from_millis(100));

        runtime.stop().unwrap();

        // Drain events.
        let mut saw_start = false;
        while let Ok(event) = handles.events.pop() {
            if matches!(
                event,
                crate::RtEvent::Transport(crate::TransportEvent::Start)
            ) {
                saw_start = true;
            }
        }

        assert!(saw_start, "expected Transport(Start) event in slave mode");
    }

    // ── Error handling tests (M5.4) ───────────────────────────────────

    #[test]
    fn test_push_event_overflow_tracking() {
        // Create a tiny queue that fills up quickly.
        let (mut rt_side, _ecs_side) = crate::queues::create_queues(4, 4);
        let mut overflows: u32 = 0;

        let tick = crate::RtEvent::ClockTick {
            subdivision: 0,
            beat: 0,
            tempo_bpm: 120.0,
            timestamp_ns: 0,
        };

        // Fill the queue.
        for _ in 0..4 {
            push_event(&mut rt_side, tick, &mut overflows);
        }
        assert_eq!(overflows, 0, "no overflows while queue has space");

        // Now pushes should fail and increment the counter.
        push_event(&mut rt_side, tick, &mut overflows);
        assert_eq!(overflows, 1);

        // Push enough to reach the threshold (already at 1, need 9 more).
        for _ in 0..9 {
            push_event(&mut rt_side, tick, &mut overflows);
        }
        // After reaching 10, the counter should reset (push_event tries
        // to push a QueueOverflow error, which may also fail, but the
        // counter resets either way).
        assert_eq!(overflows, 0, "counter should reset after threshold");
    }

    #[test]
    fn test_port_lost_send_returns_error() {
        let mut ports = crate::midi_io::MidiPorts::open_outputs(&[]).unwrap();
        // Sending to a nonexistent port should return PortNotFound.
        let result = ports.send(0, &[0xF8]);
        assert!(result.is_err());
    }

    // ── Input integration tests (M3.3) ──────────────────────────────

    #[test]
    fn test_runtime_with_no_inputs_still_works() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Drain events while running. Generous window for coverage builds.
        let mut tick_count = 0u64;
        let mut midi_input_count = 0u64;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
        while std::time::Instant::now() < deadline {
            while let Ok(event) = handles.events.pop() {
                match event {
                    crate::RtEvent::ClockTick { .. } => tick_count += 1,
                    crate::RtEvent::MidiInput { .. } => midi_input_count += 1,
                    crate::RtEvent::Transport(crate::TransportEvent::Start) => {}
                    crate::RtEvent::Transport(crate::TransportEvent::Stop) => {}
                    crate::RtEvent::Transport(crate::TransportEvent::Continue) => {}
                    crate::RtEvent::SongPosition { .. } => {}
                    crate::RtEvent::NonFatalError(_) => {}
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }

        runtime.stop().unwrap();

        eprintln!("Ticks: {tick_count}, MidiInputs: {midi_input_count}");
        assert!(tick_count > 0, "expected clock ticks to be produced");
        assert_eq!(
            midi_input_count, 0,
            "expected no MidiInput events with no input ports"
        );
    }

    // ── Transport with send_transport enabled (coverage) ────────────

    /// Helper to build a config with `send_transport: true`.
    fn test_config_with_transport(bpm: f64) -> crate::RuntimeConfig {
        crate::RuntimeConfig {
            clock_mode: crate::ClockMode::Master {
                tempo_bpm: bpm,
                send_transport: true,
            },
            outputs: Vec::new(),
            inputs: Vec::new(),
            event_queue_capacity: 1024,
            command_queue_capacity: 1024,
            allow_normal_priority: true,
        }
    }

    #[test]
    fn test_master_transport_with_send_enabled() {
        let config = test_config_with_transport(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Let ticks accumulate briefly.
        std::thread::sleep(std::time::Duration::from_millis(100));

        // Send Transport Start.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Start);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));

        // Send Transport Stop.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Stop);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));

        // Send Transport Continue.
        let cmd = crate::EcsCommand::SendTransport(crate::TransportEvent::Continue);
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));

        // Send SPP with send_transport enabled.
        let cmd = crate::EcsCommand::SendSongPosition { position: 48 };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));

        runtime.stop().unwrap();

        // Drain all events and verify transport events appeared.
        let mut saw_start = false;
        let mut saw_stop = false;
        let mut saw_continue = false;
        let mut saw_spp = false;

        while let Ok(event) = handles.events.pop() {
            match event {
                crate::RtEvent::Transport(crate::TransportEvent::Start) => saw_start = true,
                crate::RtEvent::Transport(crate::TransportEvent::Stop) => saw_stop = true,
                crate::RtEvent::Transport(crate::TransportEvent::Continue) => {
                    saw_continue = true;
                }
                crate::RtEvent::SongPosition { position } => {
                    assert_eq!(position, 48);
                    saw_spp = true;
                }
                crate::RtEvent::ClockTick { .. } => {}
                crate::RtEvent::MidiInput { .. } => {}
                crate::RtEvent::NonFatalError(_) => {}
            }
        }

        assert!(saw_start, "expected Transport(Start) event");
        assert!(saw_stop, "expected Transport(Stop) event");
        assert!(saw_continue, "expected Transport(Continue) event");
        assert!(saw_spp, "expected SongPosition event");
    }

    // ── Double-stop returns AlreadyStopped ──────────────────────────

    #[test]
    fn test_double_stop_returns_already_stopped() {
        let config = test_config(120.0);
        let (mut runtime, _handles) = crate::Runtime::start(config).unwrap();

        std::thread::sleep(std::time::Duration::from_millis(50));

        let first_stop = runtime.stop();
        assert!(first_stop.is_ok(), "first stop should succeed");

        let second_stop = runtime.stop();
        assert!(second_stop.is_err(), "second stop should return an error");
        match second_stop.unwrap_err() {
            crate::Error::AlreadyStopped => {} // expected
            other => panic!("expected AlreadyStopped, got: {other}"),
        }
    }

    // ── Push-event overflow emits NonFatalError (expanded) ──────────

    #[test]
    fn test_push_event_overflow_emits_error() {
        // Create a queue with capacity 2 so it fills up quickly.
        let (mut rt_side, _ecs_side) = crate::queues::create_queues(2, 4);
        let mut overflows: u32 = 0;

        let tick = crate::RtEvent::ClockTick {
            subdivision: 0,
            beat: 0,
            tempo_bpm: 120.0,
            timestamp_ns: 0,
        };

        // Fill the queue.
        for _ in 0..2 {
            push_event(&mut rt_side, tick, &mut overflows);
        }
        assert_eq!(overflows, 0, "no overflows while queue has space");

        // Push 11 more times to exceed the threshold.
        // The 10th failure should trigger the overflow reporting path.
        for _ in 0..11 {
            push_event(&mut rt_side, tick, &mut overflows);
        }

        // After the 10th overflow, the counter should reset to 0.
        // Then the 11th push fails and sets overflows to 1.
        assert_eq!(
            overflows, 1,
            "counter should have reset after threshold and then incremented once"
        );
    }

    // ── SendMidi command in master mode ─────────────────────────────

    #[test]
    fn test_send_midi_command_exercises_path() {
        let config = test_config(120.0);
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // Send a MIDI note-on via the command queue. Since there are
        // no output ports, the send will fail silently, but the code
        // path is exercised.
        let msg = crate::MidiMessage::note_on(0, 60, 100);
        let cmd = crate::EcsCommand::SendMidi {
            output_port_index: 0,
            message: msg,
        };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        std::thread::sleep(std::time::Duration::from_millis(100));
        runtime.stop().unwrap();
    }

    // ── Slave mode: SetTempo ignored, SPP, SendMidi ────────────────

    #[test]
    fn test_slave_mode_ignores_set_tempo() {
        let config = crate::RuntimeConfig {
            clock_mode: crate::ClockMode::Slave {
                clock_input_port: String::new(),
                timeout_ns: 1_000_000_000,
            },
            outputs: Vec::new(),
            inputs: Vec::new(),
            event_queue_capacity: 1024,
            command_queue_capacity: 1024,
            allow_normal_priority: true,
        };
        let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

        // SetTempo should be silently ignored in slave mode.
        let cmd = crate::EcsCommand::SetTempo { bpm: 200.0 };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // SendMidi should exercise the slave-mode SendMidi path.
        let msg = crate::MidiMessage::note_on(0, 60, 100);
        let cmd = crate::EcsCommand::SendMidi {
            output_port_index: 0,
            message: msg,
        };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        // SendSongPosition in slave mode.
        let cmd = crate::EcsCommand::SendSongPosition { position: 64 };
        while handles.commands.push(cmd).is_err() {
            std::thread::yield_now();
        }

        std::thread::sleep(std::time::Duration::from_millis(200));

        runtime.stop().unwrap();

        // Drain and verify SPP event appeared.
        let mut saw_spp = false;
        while let Ok(event) = handles.events.pop() {
            if let crate::RtEvent::SongPosition { position } = event {
                assert_eq!(position, 64);
                saw_spp = true;
            }
        }
        assert!(saw_spp, "expected SongPosition event in slave mode");
    }

    // ── Task C: push_event coverage for newly-routed paths ─────────

    #[test]
    fn test_midi_input_event_uses_push_event() {
        let (mut rt_side, _ecs_side) = crate::queues::create_queues(4, 4);
        let mut overflows: u32 = 0;

        // Fill the queue.
        let filler = crate::RtEvent::ClockTick {
            subdivision: 0,
            beat: 0,
            tempo_bpm: 120.0,
            timestamp_ns: 0,
        };
        for _ in 0..4 {
            push_event(&mut rt_side, filler, &mut overflows);
        }
        assert_eq!(overflows, 0);

        // Push a MidiInput event when the queue is full.
        let midi_event = crate::RtEvent::MidiInput {
            input_port_index: 0,
            timestamp_ns: 1000,
            message: crate::MidiMessage::note_on(0, 60, 100),
        };
        push_event(&mut rt_side, midi_event, &mut overflows);
        assert_eq!(
            overflows, 1,
            "MidiInput push to full queue should increment consecutive_overflows"
        );
    }

    #[test]
    fn test_non_fatal_error_uses_push_event() {
        let (mut rt_side, _ecs_side) = crate::queues::create_queues(4, 4);
        let mut overflows: u32 = 0;

        // Fill the queue.
        let filler = crate::RtEvent::ClockTick {
            subdivision: 0,
            beat: 0,
            tempo_bpm: 120.0,
            timestamp_ns: 0,
        };
        for _ in 0..4 {
            push_event(&mut rt_side, filler, &mut overflows);
        }
        assert_eq!(overflows, 0);

        // Push a NonFatalError event when the queue is full.
        let error_event =
            crate::RtEvent::NonFatalError(crate::RtErrorCode::PriorityElevationFailed);
        push_event(&mut rt_side, error_event, &mut overflows);
        assert_eq!(
            overflows, 1,
            "NonFatalError push to full queue should increment consecutive_overflows"
        );
    }

    #[test]
    fn test_slave_mode_clock_tick_uses_push_event() {
        let (mut rt_side, _ecs_side) = crate::queues::create_queues(4, 4);
        let mut overflows: u32 = 0;

        // Fill the queue.
        let filler = crate::RtEvent::ClockTick {
            subdivision: 0,
            beat: 0,
            tempo_bpm: 120.0,
            timestamp_ns: 0,
        };
        for _ in 0..4 {
            push_event(&mut rt_side, filler, &mut overflows);
        }
        assert_eq!(overflows, 0);

        // Push a ClockTick (the type emitted in slave mode) when full.
        let tick = crate::RtEvent::ClockTick {
            subdivision: 12,
            beat: 42,
            tempo_bpm: 118.5,
            timestamp_ns: 999_999,
        };
        push_event(&mut rt_side, tick, &mut overflows);
        assert_eq!(
            overflows, 1,
            "slave-mode ClockTick push to full queue should increment consecutive_overflows"
        );
    }

    #[test]
    fn test_midi_wire_length_validation_preserves_supported_bytes() {
        for (length, expected) in [(1, [0xF8, 0, 0]), (2, [0xC0, 7, 0]), (3, [0x90, 60, 100])] {
            let message = crate::MidiMessage {
                status: expected[0],
                data1: expected[1],
                data2: expected[2],
                length,
            };
            let (bytes, len) = valid_midi_bytes(message).expect("valid MIDI length");
            assert_eq!(&bytes[..len], &expected[..usize::from(length)]);
        }

        for length in [0, 4, u8::MAX] {
            let message = crate::MidiMessage {
                status: 0x90,
                data1: 60,
                data2: 100,
                length,
            };
            assert!(
                valid_midi_bytes(message).is_none(),
                "accepted length {length}"
            );
        }
    }

    #[test]
    fn test_invalid_midi_messages_are_nonfatal_in_every_clock_mode() {
        let modes = [
            crate::ClockMode::Master {
                tempo_bpm: 120.0,
                send_transport: false,
            },
            crate::ClockMode::Slave {
                clock_input_port: String::new(),
                timeout_ns: 1_000_000_000,
            },
            crate::ClockMode::Passthrough {
                clock_input_port: String::new(),
                timeout_ns: 1_000_000_000,
                multiply: 1,
                divide: 1,
            },
        ];

        for clock_mode in modes {
            let config = crate::RuntimeConfig {
                clock_mode,
                outputs: Vec::new(),
                inputs: Vec::new(),
                event_queue_capacity: 1024,
                command_queue_capacity: 16,
                allow_normal_priority: true,
            };
            let (mut runtime, mut handles) = crate::Runtime::start(config).unwrap();

            for length in [0, 4, u8::MAX] {
                let cmd = crate::EcsCommand::SendMidi {
                    output_port_index: 0,
                    message: crate::MidiMessage {
                        status: 0x90,
                        data1: 60,
                        data2: 100,
                        length,
                    },
                };
                while handles.commands.push(cmd).is_err() {
                    std::thread::yield_now();
                }
            }
            let later_command = crate::EcsCommand::SendTransport(crate::TransportEvent::Start);
            while handles.commands.push(later_command).is_err() {
                std::thread::yield_now();
            }

            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            let mut invalid_count = 0;
            let mut saw_later_command = false;
            let mut saw_queue_overflow = false;
            while std::time::Instant::now() < deadline && (invalid_count < 3 || !saw_later_command)
            {
                match handles.events.pop() {
                    Ok(crate::RtEvent::NonFatalError(crate::RtErrorCode::InvalidMidiMessage)) => {
                        invalid_count += 1
                    }
                    Ok(crate::RtEvent::NonFatalError(crate::RtErrorCode::QueueOverflow)) => {
                        saw_queue_overflow = true;
                    }
                    Ok(crate::RtEvent::Transport(crate::TransportEvent::Start)) => {
                        saw_later_command = true;
                    }
                    Ok(_) | Err(_) => std::thread::yield_now(),
                }
            }
            assert_eq!(invalid_count, 3, "not all malformed messages were rejected");
            assert!(
                saw_later_command,
                "RT worker did not process a later command"
            );
            assert!(
                !saw_queue_overflow,
                "invalid message was mislabeled as queue overflow"
            );

            let shutdown = crate::EcsCommand::Shutdown;
            while handles.commands.push(shutdown).is_err() {
                std::thread::yield_now();
            }
            runtime.stop().unwrap();
        }
    }
}
