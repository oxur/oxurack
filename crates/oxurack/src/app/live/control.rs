#[cfg(any(unix, test))]
use std::collections::{BTreeMap, VecDeque};
use std::error::Error;
use std::fmt;
use std::io::{self, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(any(test, not(unix)))]
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
#[cfg(any(unix, test))]
use std::thread;
use std::time::{Duration, Instant};

use oxurack::{
    CoreCommand, MidiDelivery, MidiOutputEvent, Module as OxurackModule, Oxurack, ParameterValue,
    PatchOrigin, PortDirection, ValueKind,
};

use super::super::workbench;
#[cfg(unix)]
use super::completion::{MAX_CABLES, MAX_MODULE_ITEMS, MAX_MODULES, MAX_NOTES, MAX_TOKEN_CHARS};
use super::input::Input;
use super::playback;
#[cfg(test)]
use super::protocol::RETAINED_OUTCOMES;
use super::protocol::ReplyStatus;
#[cfg(any(unix, test))]
use super::protocol::{
    CableRow, DataMessage, ExecutionDisposition, FrontendRequestId, MAX_REASON, ModuleRow, NoteRow,
    OutcomeCredits,
};
use super::protocol::{MAX_REPLY_TEXT, bounded_format, bounded_text};
#[cfg(unix)]
use super::supervisor::{ChildSupervisor, ParentEvent, UiTurnBudget};
use super::trace::TraceSink;

/// The rack's authoritative fixed sample cadence is 1 kHz.
const SAMPLE_PERIOD: Duration = Duration::from_millis(1);
/// Bound idle-input latency without spinning while the rack is paused.
#[cfg(any(test, not(unix)))]
const PAUSED_POLL: Duration = Duration::from_millis(20);
/// Bound command bursts so a queued terminal stream cannot starve due samples.
const COMMANDS_PER_TURN: usize = 8;
#[cfg(unix)]
const PROTECTED_ACK_LIMIT: Duration = Duration::from_secs(2);
#[cfg(unix)]
const RENDER_PROGRESS_LIMIT: Duration = Duration::from_millis(1500);

pub(super) struct SessionInit<'a> {
    pub(super) patch: Option<&'a Path>,
    pub(super) scope_preferences: Option<(Vec<oxurack::ScopeSelector>, usize)>,
}

#[cfg(unix)]
#[derive(Debug)]
struct RendererLiveness {
    highest_epoch: u64,
    last_receipt: Instant,
}

#[cfg(unix)]
impl RendererLiveness {
    fn new(started: Instant) -> Self {
        Self {
            highest_epoch: 0,
            last_receipt: started,
        }
    }

    fn observe(&mut self, epoch: u64, now: Instant) -> Result<bool, &'static str> {
        if epoch == 0 {
            return Err("renderer progress epoch must be positive");
        }
        if epoch <= self.highest_epoch {
            return Ok(false);
        }
        self.highest_epoch = epoch;
        self.last_receipt = now;
        Ok(true)
    }

    fn expired(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.last_receipt) >= RENDER_PROGRESS_LIMIT
    }
}

#[cfg(any(test, not(unix)))]
pub(super) fn run<S, W, E>(
    rack: &mut Oxurack,
    init: SessionInit<'_>,
    session: Option<&mut playback::Session<S>>,
    trace: &mut W,
    diagnostics: &mut E,
    receiver: &Receiver<Input>,
    cancellation: &AtomicBool,
) -> Result<(), Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
    E: Write,
{
    let SessionInit {
        patch,
        scope_preferences,
    } = init;
    let mut session = session;
    let mut deadline = Instant::now() + SAMPLE_PERIOD;
    let mut pending = None;
    let mut failure = LiveFailure::default();
    let mut view = SessionView::from_rack_with_preferences(rack, patch, scope_preferences);

    loop {
        let mut clock = Instant::now;
        match owner_turn_with_watch(
            rack,
            patch,
            &mut session,
            trace,
            diagnostics,
            receiver,
            cancellation,
            &mut pending,
            &mut view,
            &mut deadline,
            &mut clock,
        ) {
            Ok(OwnerTurn::Continue) => {}
            Ok(OwnerTurn::Exit) => break,
            Ok(OwnerTurn::Wait(timeout)) => match receiver.recv_timeout(timeout) {
                Ok(input) => pending = Some(input),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => pending = Some(Input::Disconnected),
            },
            Err(error) => {
                failure.push("owner turn", error);
                break;
            }
        }
    }

    finish_owner(
        rack,
        &mut session,
        trace,
        diagnostics,
        &mut view,
        &mut failure,
    );
    if failure.is_empty() {
        Ok(())
    } else {
        Err(Box::new(failure))
    }
}

struct BoundedReply {
    bytes: Vec<u8>,
}

pub(super) fn bounded_startup_message(output: Option<(usize, &str)>) -> String {
    match output {
        Some((index, name)) => bounded_format(
            format_args!(
                "oxurack: paused at sample 0; enter help for commands\noxurack: connected to MIDI output {index}|{name}"
            ),
            MAX_REPLY_TEXT,
        ),
        None => bounded_text(
            "oxurack: paused at sample 0; enter help for commands",
            MAX_REPLY_TEXT,
        ),
    }
}

#[derive(Debug)]
struct ReplyTooLarge;

impl fmt::Display for ReplyTooLarge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("command reply exceeds the 16384-byte presentation limit")
    }
}

impl Error for ReplyTooLarge {}

fn is_reply_too_large(error: &(dyn Error + 'static)) -> bool {
    error.downcast_ref::<ReplyTooLarge>().is_some()
        || error
            .downcast_ref::<io::Error>()
            .and_then(io::Error::get_ref)
            .is_some_and(|source| source.downcast_ref::<ReplyTooLarge>().is_some())
}

impl BoundedReply {
    fn new() -> Self {
        Self {
            bytes: Vec::with_capacity(MAX_REPLY_TEXT),
        }
    }

    fn into_text(self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}

impl Write for BoundedReply {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.bytes.len().saturating_add(bytes.len()) > MAX_REPLY_TEXT {
            self.bytes.clear();
            return Err(io::Error::new(io::ErrorKind::InvalidData, ReplyTooLarge));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Run the existing owner and command handlers behind a supervised editor.
/// The child only submits bounded input and renders retained parent outcomes;
/// the rack and native sender stay in this process.
#[cfg(unix)]
pub(super) fn run_supervised<S, W>(
    rack: &mut Oxurack,
    init: SessionInit<'_>,
    owner_io: (Option<&mut playback::Session<S>>, &mut W),
    startup_message: &str,
    cancellation: &AtomicBool,
    supervisor: &mut ChildSupervisor,
    controller: (
        Option<&mut super::controller::Ingress>,
        Option<&super::config::UserConfig>,
    ),
) -> Result<(), Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
{
    let SessionInit {
        patch,
        scope_preferences,
    } = init;
    let (session, trace) = owner_io;
    let (mut controller_ingress, controller_config) = controller;
    let mut session = session;
    let mut view = SessionView::from_rack_with_preferences(rack, patch, scope_preferences);
    let mut deadline = Instant::now() + SAMPLE_PERIOD;
    let mut credits = OutcomeCredits::default();
    let mut published = BTreeMap::<FrontendRequestId, Instant>::new();
    let mut renderer_liveness = RendererLiveness::new(Instant::now());
    let mut failure = LiveFailure::default();
    let mut stopping = false;
    let mut child_already_exited = false;
    let mut child_reported_fatal = false;
    let mut owner_cleaned = false;
    let mut stop_admission_sent = false;
    let mut stop_drain_deadline = None;
    let mut trace_forced = false;
    let mut forced_recovery = false;
    let mut watch_pending = false;
    let mut ordered_eof_pending = false;
    let mut controller_closed = false;
    let mut _controller_retired = 0usize;
    let mut pending_requests = VecDeque::new();
    #[cfg(debug_assertions)]
    let mut sample_fixture_fired = false;
    #[cfg(debug_assertions)]
    let sample_fixture_requested = std::env::var("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE")
        .ok()
        .as_deref()
        == Some("300");
    #[cfg(debug_assertions)]
    let mut cc_fixture_fired = false;
    #[cfg(debug_assertions)]
    let cc_fixture_requested = std::env::var("OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE")
        .ok()
        .as_deref()
        == Some("300");
    let mut completion_generation = 1u64;
    if let Err(error) = supervisor.send_data(&DataMessage::Notice {
        text: bounded_text(startup_message, MAX_REPLY_TEXT),
    }) {
        failure.push("startup notice", boxed(error.to_string()));
        stopping = true;
    }
    let initial_snapshot = completion_snapshot(rack, completion_generation);
    if let Err(error) = supervisor.send_data(&initial_snapshot) {
        failure.push("initial completion snapshot", boxed(error.to_string()));
        stopping = true;
    }

    loop {
        let mut ui_budget = UiTurnBudget::new();
        if let Err(error) = trace.service(Instant::now()) {
            failure.push("bounded trace service", error);
            stopping = true;
        }
        if !stopping {
            match supervisor.child_status() {
                Ok(Some(status)) => {
                    if !status.success() {
                        failure.push(
                            "editor child exit",
                            boxed(format!(
                                "child exited before graceful cleanup with {status}"
                            )),
                        );
                    } else {
                        failure.push(
                            "editor child exit",
                            boxed("editor child exited before graceful shutdown"),
                        );
                    }
                    child_already_exited = true;
                    stopping = true;
                }
                Ok(None) => {}
                Err(error) => {
                    failure.push("editor child status", boxed(error.to_string()));
                    stopping = true;
                }
            }
        }
        if !stopping && cancellation.load(Ordering::SeqCst) {
            stopping = true;
        }
        let events = if child_already_exited {
            Vec::new()
        } else {
            match supervisor.take_events_with_budget(
                if pending_requests.is_empty() {
                    super::controller::frontend_limit(
                        controller_ingress
                            .as_ref()
                            .is_some_and(|ingress| ingress.pending.load(Ordering::Acquire) > 0),
                        COMMANDS_PER_TURN,
                    )
                } else {
                    0
                },
                &mut ui_budget,
            ) {
                Ok(mut events) => {
                    events.extend(pending_requests.drain(..));
                    events
                }
                Err(error) => {
                    failure.push("editor IPC", boxed(error.to_string()));
                    stopping = true;
                    Vec::new()
                }
            }
        };
        let published_now = if child_already_exited {
            Vec::new()
        } else {
            supervisor.take_published_ids()
        };
        for id in published_now {
            match credits.mark_published(id) {
                Ok(()) => {
                    published.insert(id, Instant::now() + PROTECTED_ACK_LIMIT);
                }
                Err(error) => {
                    failure.push("protected outcome publication", boxed(error.to_string()));
                    stopping = true;
                }
            }
        }
        let mut requests = 0usize;
        for event in events {
            match event {
                ParentEvent::PaintAck(id) => match credits.acknowledge(id) {
                    Ok(true) => {
                        published.remove(&id);
                        if let Err(error) = supervisor
                            .send_control(super::protocol::ControlMessage::PaintAck { id })
                        {
                            failure.push("frontend credit ACK", boxed(error.to_string()));
                            stopping = true;
                        }
                    }
                    Ok(false) => {}
                    Err(error) => {
                        failure.push("frontend credit ACK protocol", boxed(error.to_string()));
                        stopping = true;
                    }
                },
                ParentEvent::RenderProgress(epoch) => {
                    if let Err(error) = renderer_liveness.observe(epoch, Instant::now()) {
                        failure.push("renderer progress protocol", boxed(error));
                        stopping = true;
                    }
                }
                ParentEvent::WatchAck if watch_pending => watch_pending = false,
                ParentEvent::WatchAck => {
                    failure.push(
                        "watch delivery protocol",
                        boxed("frontend acknowledged a watch page that was not pending"),
                    );
                    stopping = true;
                }
                ParentEvent::Cancel(reason) => {
                    let _ = reason;
                    stopping = true;
                }
                ParentEvent::FrontendEof => ordered_eof_pending = true,
                ParentEvent::Shutdown => stopping = true,
                ParentEvent::Fatal(reason) => {
                    failure.push("editor frontend", boxed(reason));
                    child_reported_fatal = true;
                    stopping = true;
                }
                ParentEvent::Request { id, line } => {
                    requests += 1;
                    let retires_controller_epoch = matches!(
                        line.split_whitespace().next(),
                        Some("load" | "restart" | "unload" | "remove")
                    );
                    fail_expired_service(
                        &renderer_liveness,
                        &published,
                        &mut failure,
                        &mut stopping,
                    );
                    if cancellation.load(Ordering::SeqCst) {
                        stopping = true;
                    }
                    if ui_budget.exhausted() && !stopping {
                        pending_requests.push_back(ParentEvent::Request { id, line });
                        continue;
                    }
                    if stopping {
                        account_cancelled_request(
                            ParentEvent::Request { id, line },
                            &mut credits,
                            supervisor,
                            &mut failure,
                        );
                        continue;
                    }
                    if let Some(ingress) = controller_ingress.as_deref() {
                        view.controller_status = Some(ingress.status());
                    }
                    if let Err(error) = credits.admit_expected(id) {
                        failure.push("frontend outcome credit/identity", boxed(error.to_string()));
                        stopping = true;
                        continue;
                    }
                    let (outcome, exit) = {
                        let mut reply = BoundedReply::new();
                        let was_running = rack.is_running();
                        let result = handle_input_with_watch_typed(
                            rack,
                            patch,
                            Input::Line(line),
                            &mut session,
                            trace,
                            &mut reply,
                            &mut view,
                        );
                        if let Ok(result) = result.as_ref()
                            && !was_running
                            && rack.is_running()
                            && matches!(result.action, InputAction::Started)
                        {
                            deadline = Instant::now() + SAMPLE_PERIOD;
                        }
                        match result {
                            Ok(result) => {
                                if result.status == ReplyStatus::Ok
                                    && retires_controller_epoch
                                    && let Some(ingress) = controller_ingress.as_deref()
                                    && super::controller::advance_epoch(&ingress.epoch).is_err()
                                {
                                    failure.push(
                                        "controller epoch exhaustion",
                                        boxed("lifecycle action committed but controller epoch cannot advance; stopping and retiring queued input"),
                                    );
                                    stopping = true;
                                }
                                let exit = matches!(result.action, InputAction::Exit);
                                if result.status == ReplyStatus::Ok {
                                    completion_generation = completion_generation.saturating_add(1);
                                    let snapshot = completion_snapshot(rack, completion_generation);
                                    if let Err(error) = supervisor.send_data(&snapshot) {
                                        failure.push(
                                            "completion snapshot refresh",
                                            boxed(error.to_string()),
                                        );
                                        stopping = true;
                                    }
                                }
                                (
                                    DataMessage::Protected {
                                        id,
                                        status: result.status,
                                        disposition: ExecutionDisposition::Completed,
                                        text: reply.into_text(),
                                        scope_fence: view.pending_scope_fence.take(),
                                    },
                                    exit,
                                )
                            }
                            Err(error) if is_reply_too_large(error.as_ref()) => {
                                let message = ReplyTooLarge.to_string();
                                failure.push("command presentation", boxed(message.clone()));
                                (
                                    DataMessage::Protected {
                                        id,
                                        status: ReplyStatus::Error,
                                        disposition: ExecutionDisposition::Completed,
                                        text: format!("oxurack: {message}; session stopped"),
                                        scope_fence: None,
                                    },
                                    true,
                                )
                            }
                            Err(error) => {
                                let text = bounded_format(
                                    format_args!("oxurack: command failed: {error}"),
                                    MAX_REPLY_TEXT,
                                );
                                failure.push("owner command", error);
                                (
                                    DataMessage::Protected {
                                        id,
                                        status: ReplyStatus::Error,
                                        disposition: ExecutionDisposition::Completed,
                                        text,
                                        scope_fence: None,
                                    },
                                    true,
                                )
                            }
                        }
                    };
                    if let Err(error) = credits.retain(outcome.clone()) {
                        failure.push("retain command outcome", boxed(error.to_string()));
                        stopping = true;
                    } else if let Err(error) = supervisor.send_data(&outcome) {
                        failure.push("publish command outcome", boxed(error.to_string()));
                        stopping = true;
                    }
                    stopping |= exit;
                    if !stopping {
                        service_control_events(
                            supervisor,
                            &mut credits,
                            &mut published,
                            &mut watch_pending,
                            &mut renderer_liveness,
                            &mut failure,
                            &mut stopping,
                            &mut child_reported_fatal,
                            &mut ui_budget,
                            &mut ordered_eof_pending,
                        );
                        fail_expired_service(
                            &renderer_liveness,
                            &published,
                            &mut failure,
                            &mut stopping,
                        );
                    }
                }
                ParentEvent::InputRejected { id, reason } => {
                    requests += 1;
                    fail_expired_service(
                        &renderer_liveness,
                        &published,
                        &mut failure,
                        &mut stopping,
                    );
                    if cancellation.load(Ordering::SeqCst) {
                        stopping = true;
                    }
                    if ui_budget.exhausted() && !stopping {
                        pending_requests.push_back(ParentEvent::InputRejected { id, reason });
                        continue;
                    }
                    if stopping {
                        account_cancelled_request(
                            ParentEvent::InputRejected { id, reason },
                            &mut credits,
                            supervisor,
                            &mut failure,
                        );
                        continue;
                    }
                    if let Err(error) = credits.admit_expected(id) {
                        failure.push("frontend outcome credit/identity", boxed(error.to_string()));
                        stopping = true;
                        continue;
                    }
                    let outcome = DataMessage::Protected {
                        id,
                        status: ReplyStatus::Rejected,
                        disposition: ExecutionDisposition::NotStarted,
                        text: format!("oxurack: {reason}"),
                        scope_fence: None,
                    };
                    if let Err(error) = credits.retain(outcome.clone()) {
                        failure.push("retain rejected input", boxed(error.to_string()));
                        stopping = true;
                    } else if let Err(error) = supervisor.send_data(&outcome) {
                        failure.push("publish rejected input", boxed(error.to_string()));
                        stopping = true;
                    }
                    if !stopping {
                        service_control_events(
                            supervisor,
                            &mut credits,
                            &mut published,
                            &mut watch_pending,
                            &mut renderer_liveness,
                            &mut failure,
                            &mut stopping,
                            &mut child_reported_fatal,
                            &mut ui_budget,
                            &mut ordered_eof_pending,
                        );
                        fail_expired_service(
                            &renderer_liveness,
                            &published,
                            &mut failure,
                            &mut stopping,
                        );
                    }
                }
            }
        }

        if ordered_eof_pending && pending_requests.is_empty() {
            stopping = true;
        }

        fail_expired_service(&renderer_liveness, &published, &mut failure, &mut stopping);
        if !stopping && cancellation.load(Ordering::SeqCst) {
            stopping = true;
        }
        account_stopped_tail(
            stopping,
            &mut pending_requests,
            &mut credits,
            supervisor,
            &mut failure,
        );
        if !stopping
            && pending_requests.is_empty()
            && !ui_budget.exhausted()
            && let Some(ingress) = controller_ingress.as_deref_mut()
        {
            let overflow = ingress.overflow.clone();
            if overflow.load(Ordering::Acquire) {
                failure.push(
                    "controller ingress overflow",
                    boxed("MIDI CC queue is full; session stopped"),
                );
                stopping = true;
            } else if let Some(config) = controller_config {
                let allowance = super::controller::remaining_actions(requests, COMMANDS_PER_TURN);
                ingress.service_pending(rack, config, allowance, || {
                    if !stopping {
                        service_control_events(
                            supervisor,
                            &mut credits,
                            &mut published,
                            &mut watch_pending,
                            &mut renderer_liveness,
                            &mut failure,
                            &mut stopping,
                            &mut child_reported_fatal,
                            &mut ui_budget,
                            &mut ordered_eof_pending,
                        );
                        fail_expired_service(
                            &renderer_liveness,
                            &published,
                            &mut failure,
                            &mut stopping,
                        );
                        if cancellation.load(Ordering::SeqCst) {
                            stopping = true;
                        }
                    }
                    if !stopping && overflow.load(Ordering::Acquire) {
                        failure.push(
                            "controller ingress overflow",
                            boxed("MIDI CC queue is full; session stopped"),
                        );
                        stopping = true;
                    }
                    !stopping
                        && !ordered_eof_pending
                        && pending_requests.is_empty()
                        && !ui_budget.exhausted()
                });
            }
        }
        if !stopping
            && pending_requests.is_empty()
            && !ui_budget.exhausted()
            && rack.is_running()
            && Instant::now() >= deadline
        {
            if let Err(error) = tick_once(rack, &mut session, trace) {
                failure.push("sample turn", error);
                stopping = true;
            }
            deadline = Instant::now() + SAMPLE_PERIOD;
            #[cfg(debug_assertions)]
            if !stopping
                && sample_fixture_requested
                && !sample_fixture_fired
                && rack.sample_time().completed_samples() == 300
            {
                sample_fixture_fired = true;
                let mut reply = BoundedReply::new();
                match handle_input_with_watch_typed(
                    rack,
                    patch,
                    Input::Line("set tm_main inversion_probability 0.5".to_owned()),
                    &mut session,
                    trace,
                    &mut reply,
                    &mut view,
                ) {
                    Ok(result) if result.status == ReplyStatus::Ok => {
                        let _ = reply.into_text();
                    }
                    Ok(_) => {
                        failure.push(
                            "sample-300 test fixture",
                            boxed("actual set handler rejected the fixture command"),
                        );
                        stopping = true;
                    }
                    Err(error) => {
                        failure.push("sample-300 test fixture", boxed(error.to_string()));
                        stopping = true;
                    }
                }
            }
            #[cfg(debug_assertions)]
            if !stopping
                && cc_fixture_requested
                && !cc_fixture_fired
                && rack.sample_time().completed_samples() == 300
            {
                cc_fixture_fired = true;
                let selector_present = controller_config.is_some_and(|config| {
                    config
                        .mappings
                        .iter()
                        .any(|mapping| mapping.channel == 1 && mapping.cc == 0)
                        && !config
                            .mappings
                            .iter()
                            .any(|mapping| mapping.channel == 3 && mapping.cc == 74)
                });
                if let Some(ingress) = controller_ingress.as_deref()
                    && selector_present
                {
                    ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
                    ingress.receive_bytes_for_test(&[0xb2, 74, 17]);
                } else {
                    failure.push(
                        "sample-300 CC fixture",
                        boxed("debug CC hook requires channel 1 CC 0 mapped and channel 3 CC 74 unmapped"),
                    );
                    stopping = true;
                }
            }
        }
        if !stopping && pending_requests.is_empty() && !ui_budget.exhausted() && !watch_pending {
            match take_watch_page(rack, &mut view) {
                Ok(Some(page)) => {
                    let message = DataMessage::WatchPage {
                        from: page.from,
                        through: page.through,
                        omitted: page.omitted,
                        text: page.text,
                    };
                    if let Err(error) = supervisor.send_data(&message) {
                        failure.push("publish watch page", boxed(error.to_string()));
                        stopping = true;
                    } else {
                        watch_pending = true;
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    failure.push("watch page", boxed(error.to_string()));
                    stopping = true;
                }
            }
        }
        if !stopping && pending_requests.is_empty() && !ui_budget.exhausted() {
            let now = Instant::now();
            match scope_capture_ordinal(rack) {
                Ok(capture_ordinal) if view.scope_live.refresh_needed(now, capture_ordinal) => {
                    let mut bytes = Vec::new();
                    let rendered = if let Some(capture) = rack.scope() {
                        super::scope_plot::write_live_view(
                            &mut bytes,
                            &view.display_path(),
                            rack.sample_time(),
                            capture,
                            view.scope_live.first_record(),
                        )
                    } else {
                        super::scope_plot::write_unavailable_live_view(&mut bytes)
                    };
                    match rendered.and_then(|()| {
                        String::from_utf8(bytes).map_err(|error| {
                            io::Error::new(io::ErrorKind::InvalidData, error.to_string())
                        })
                    }) {
                        Ok(body) => match view.scope_live.refresh_due(
                            now,
                            true,
                            true,
                            rack.sample_time().completed_samples(),
                            capture_ordinal,
                            body,
                        ) {
                            Ok(Some(update)) => {
                                if let Err(error) =
                                    supervisor.send_data(&DataMessage::ScopeUpdate { update })
                                {
                                    failure.push("publish live Scope", boxed(error.to_string()));
                                    stopping = true;
                                }
                            }
                            Ok(None) => {}
                            Err(error) => {
                                failure.push("live Scope state", boxed(format!("{error:?}")));
                                stopping = true;
                            }
                        },
                        Err(error) => {
                            failure.push("render live Scope", boxed(error.to_string()));
                            stopping = true;
                        }
                    }
                }
                Ok(_) => {}
                Err(error) => {
                    failure.push("live Scope capture ordinal", error);
                    stopping = true;
                }
            }
        }
        if stopping && !stop_admission_sent {
            if !controller_closed {
                if let Some(ingress) = controller_ingress.as_deref_mut() {
                    _controller_retired = ingress.close_and_retire();
                }
                controller_closed = true;
            }
            if let Err(error) =
                supervisor.send_control(super::protocol::ControlMessage::StopAdmission)
            {
                failure.push("stop frontend admission", boxed(error.to_string()));
            }
            stop_admission_sent = true;
        }
        if stopping && !owner_cleaned {
            finish_owner_core(rack, &mut session, trace, &mut failure);
            owner_cleaned = true;
            trace.begin_stop(Instant::now());
            stop_drain_deadline =
                Some(Instant::now() + super::trace::ProcessTrace::drain_deadline());
        }
        if stopping && owner_cleaned && !watch_pending {
            match take_watch_page(rack, &mut view) {
                Ok(Some(page)) => {
                    let message = DataMessage::WatchPage {
                        from: page.from,
                        through: page.through,
                        omitted: page.omitted,
                        text: page.text,
                    };
                    if let Err(error) = supervisor.send_data(&message) {
                        failure.push("publish final watch page", boxed(error.to_string()));
                        stopping = true;
                    } else {
                        watch_pending = true;
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    failure.push("final watch page", error);
                }
            }
        }
        if stopping
            && pending_requests.is_empty()
            && credits.len() == 0
            && !watch_pending
            && (trace.is_drained() || trace_forced)
        {
            break;
        }
        if stopping && !trace_forced && stop_drain_deadline.is_some_and(|end| Instant::now() >= end)
        {
            if !trace.is_drained() {
                if let Err(error) = trace.force_reap() {
                    failure.push("forced trace recovery", error);
                } else {
                    failure.push(
                        "forced trace recovery",
                        boxed("trace helper forced reap completed"),
                    );
                }
            }
            trace_forced = true;
        }
        if stopping
            && (credits.len() > 0 || watch_pending)
            && stop_drain_deadline.is_some_and(|end| Instant::now() >= end)
        {
            // Trace finalization is ordered before every forced editor cleanup,
            // including when UI debt and trace pressure expire in the same turn.
            if !trace_forced && !trace.is_drained() {
                if let Err(error) = trace.force_reap() {
                    failure.push("forced trace recovery", error);
                } else {
                    failure.push(
                        "forced trace recovery",
                        boxed("trace helper forced reap completed"),
                    );
                }
            }
            failure.push("protected outcome delivery", boxed(format!("{} retained protected outcomes ({} fully published) remained unacknowledged after the 1500ms shutdown drain", credits.len(), published.len())));
            if watch_pending {
                failure.push("watch delivery", boxed("one ordered watch page remained unacknowledged after the 1500ms shutdown drain"));
            }
            match supervisor.force_reap() {
                Ok(()) => {
                    forced_recovery = true;
                    failure.push("forced editor recovery", boxed(supervisor.reap_summary()));
                }
                Err(error) => failure.push("forced editor recovery", boxed(error.to_string())),
            }
            child_already_exited = true;
            break;
        }
        if requests == 0 {
            thread::sleep(Duration::from_millis(1));
        }
    }

    if !owner_cleaned {
        finish_owner_core(rack, &mut session, trace, &mut failure);
    }

    if !failure.is_empty() {
        let trace_status = trace.status();
        if !trace_status.is_empty() {
            failure.push("trace accounting", boxed(trace_status));
        }
    }

    if !failure.is_empty() && !child_reported_fatal && !child_already_exited && !forced_recovery {
        let reason = bounded_format(format_args!("{failure}"), MAX_REASON);
        if let Err(error) =
            supervisor.send_control(super::protocol::ControlMessage::Fatal { reason })
        {
            failure.push(
                "editor failure report",
                boxed(bounded_format(format_args!("{error}"), MAX_REASON)),
            );
        }
    }

    if forced_recovery {
        // force_reap already restored termios and removed the owned IPC paths.
    } else if child_already_exited {
        if let Err(error) = supervisor.force_reap() {
            failure.push(
                "editor child reap/terminal restore",
                boxed(error.to_string()),
            );
        }
    } else {
        match supervisor.graceful_shutdown() {
            Ok(true) => {
                if let Ok(Some(status)) = supervisor.child_status()
                    && !status.success()
                {
                    failure.push(
                        "editor child exit",
                        boxed(format!("editor exited unsuccessfully: {status}")),
                    );
                }
            }
            Ok(false) => failure.push(
                "editor child recovery",
                boxed(format!(
                    "editor did not exit before the graceful deadline; {}",
                    supervisor.reap_summary()
                )),
            ),
            Err(error) => {
                failure.push("editor child cleanup", boxed(error.to_string()));
                if let Err(reap_error) = supervisor.force_reap() {
                    failure.push("editor child recovery", boxed(reap_error.to_string()));
                } else if supervisor.forced_kill() {
                    failure.push("editor child recovery", boxed(supervisor.reap_summary()));
                }
            }
        }
    }
    if !failure.is_empty() {
        failure.push("editor child reap status", boxed(supervisor.reap_summary()));
    }
    if failure.is_empty() {
        Ok(())
    } else {
        Err(Box::new(failure))
    }
}

#[cfg(unix)]
fn fail_expired_service(
    renderer: &RendererLiveness,
    published: &BTreeMap<FrontendRequestId, Instant>,
    failure: &mut LiveFailure,
    stopping: &mut bool,
) {
    if *stopping {
        return;
    }
    let now = Instant::now();
    if renderer.expired(now) {
        failure.push(
            "renderer progress",
            boxed("renderer made no observed progress within 1500ms"),
        );
        *stopping = true;
    } else if published.values().any(|deadline| now >= *deadline) {
        failure.push(
            "protected outcome delivery",
            boxed("a protected outcome was not paint-acknowledged within 2000ms"),
        );
        *stopping = true;
    }
}

#[cfg(unix)]
fn account_cancelled_request(
    event: ParentEvent,
    credits: &mut OutcomeCredits,
    supervisor: &mut ChildSupervisor,
    failure: &mut LiveFailure,
) {
    let id = match event {
        ParentEvent::Request { id, .. } | ParentEvent::InputRejected { id, .. } => id,
        _ => {
            failure.push(
                "fetched request accounting",
                boxed("stop tail contained a non-request event"),
            );
            return;
        }
    };
    let outcome = DataMessage::Protected {
        id,
        status: ReplyStatus::CancelledBeforeExecution,
        disposition: ExecutionDisposition::NotStarted,
        text: "oxurack: command cancelled before execution".to_owned(),
        scope_fence: None,
    };
    if let Err(error) = credits.admit_expected(id) {
        failure.push(
            "frontend outcome credit/identity",
            boxed(format!(
                "fetched request {} could not be accounted: {error}",
                id.0
            )),
        );
        return;
    }
    if let Err(error) = credits.retain(outcome.clone()) {
        failure.push(
            "retain cancelled fetched request",
            boxed(format!("request {}: {error}", id.0)),
        );
    } else if let Err(error) = supervisor.send_data(&outcome) {
        failure.push(
            "publish cancelled fetched request",
            boxed(format!("request {}: {error}", id.0)),
        );
    }
}

#[cfg(unix)]
fn drain_cancelled_requests(
    pending: &mut VecDeque<ParentEvent>,
    credits: &mut OutcomeCredits,
    supervisor: &mut ChildSupervisor,
    failure: &mut LiveFailure,
) {
    while let Some(event) = pending.pop_front() {
        account_cancelled_request(event, credits, supervisor, failure);
    }
}

#[cfg(unix)]
fn account_stopped_tail(
    stopping: bool,
    pending: &mut VecDeque<ParentEvent>,
    credits: &mut OutcomeCredits,
    supervisor: &mut ChildSupervisor,
    failure: &mut LiveFailure,
) {
    if stopping {
        drain_cancelled_requests(pending, credits, supervisor, failure);
    }
}

#[cfg(unix)]
#[allow(clippy::too_many_arguments)]
fn service_control_events(
    supervisor: &mut ChildSupervisor,
    credits: &mut OutcomeCredits,
    published: &mut BTreeMap<FrontendRequestId, Instant>,
    watch_pending: &mut bool,
    renderer: &mut RendererLiveness,
    failure: &mut LiveFailure,
    stopping: &mut bool,
    child_reported_fatal: &mut bool,
    ui_budget: &mut UiTurnBudget,
    ordered_eof_pending: &mut bool,
) {
    let events = match supervisor.take_events_with_budget(0, ui_budget) {
        Ok(events) => events,
        Err(error) => {
            failure.push("editor IPC", boxed(error.to_string()));
            *stopping = true;
            return;
        }
    };
    for id in supervisor.take_published_ids() {
        match credits.mark_published(id) {
            Ok(()) => {
                published.insert(id, Instant::now() + PROTECTED_ACK_LIMIT);
            }
            Err(error) => {
                failure.push("protected outcome publication", boxed(error.to_string()));
                *stopping = true;
            }
        }
    }
    for event in events {
        match event {
            ParentEvent::PaintAck(id) => match credits.acknowledge(id) {
                Ok(true) => {
                    published.remove(&id);
                    if let Err(error) =
                        supervisor.send_control(super::protocol::ControlMessage::PaintAck { id })
                    {
                        failure.push("frontend credit ACK", boxed(error.to_string()));
                        *stopping = true;
                    }
                }
                Ok(false) => {}
                Err(error) => {
                    failure.push("frontend credit ACK protocol", boxed(error.to_string()));
                    *stopping = true;
                }
            },
            ParentEvent::RenderProgress(epoch) => {
                if let Err(error) = renderer.observe(epoch, Instant::now()) {
                    failure.push("renderer progress protocol", boxed(error));
                    *stopping = true;
                }
            }
            ParentEvent::WatchAck if *watch_pending => *watch_pending = false,
            ParentEvent::WatchAck => {
                failure.push(
                    "watch delivery protocol",
                    boxed("frontend acknowledged a watch page that was not pending"),
                );
                *stopping = true;
            }
            ParentEvent::Cancel(_) | ParentEvent::Shutdown => *stopping = true,
            ParentEvent::FrontendEof => *ordered_eof_pending = true,
            ParentEvent::Fatal(reason) => {
                failure.push("editor frontend", boxed(reason));
                *child_reported_fatal = true;
                *stopping = true;
            }
            ParentEvent::Request { .. } | ParentEvent::InputRejected { .. } => {
                failure.push(
                    "editor IPC",
                    boxed("request entered the control-only service prepass"),
                );
                *stopping = true;
            }
        }
    }
}

#[cfg(unix)]
fn completion_snapshot(rack: &mut Oxurack, generation: u64) -> DataMessage {
    const COMMANDS: &[&str] = &[
        "help",
        "play",
        "pause",
        "reset",
        "load",
        "unload",
        "restart",
        "remove",
        "patch",
        "unpatch",
        "cables",
        "label",
        "note",
        "find",
        "controller",
        "watch",
        "get",
        "set",
        "status",
        "scope",
        "scope-select",
        "save",
        "scope-save",
        "quit",
    ];
    let commands = COMMANDS.iter().map(|value| (*value).to_owned()).collect();
    let mut modules = Vec::new();
    let mut cables = Vec::new();
    let mut notes = Vec::new();
    let mut truncated = false;
    if !rack.has_patch() {
        return DataMessage::Snapshot {
            generation,
            commands,
            modules,
            cables,
            notes,
            truncated: false,
        };
    }
    if let Ok(snapshot) = rack.snapshot_patch() {
        let mut module_rows: Vec<_> = snapshot.modules.iter().collect();
        module_rows.sort_by(|left, right| left.instance_name.cmp(&right.instance_name));
        for module in module_rows {
            if modules.len() >= MAX_MODULES {
                truncated = true;
                break;
            }
            if !valid_completion_token(&module.instance_name)
                || !valid_completion_token(&module.kind)
            {
                truncated = true;
                continue;
            }
            let mut parameters: Vec<_> = module.parameters.keys().cloned().collect();
            parameters.sort();
            if parameters.len() > MAX_MODULE_ITEMS {
                parameters.truncate(MAX_MODULE_ITEMS);
                truncated = true;
            }
            parameters.retain(|name| {
                let valid = valid_completion_token(name);
                truncated |= !valid;
                valid
            });
            let schema = completion_schema(&module.kind);
            if schema.is_none() {
                truncated = true;
            }
            let mut inputs = Vec::new();
            let mut outputs = Vec::new();
            let mut scope_ports = Vec::new();
            if let Some(schema) = schema {
                for port in schema {
                    if !valid_completion_token(port.name) {
                        truncated = true;
                        continue;
                    }
                    match port.direction {
                        PortDirection::Input => inputs.push(port.name.to_owned()),
                        PortDirection::Output => outputs.push(port.name.to_owned()),
                        _ => truncated = true,
                    }
                    if matches!(
                        port.value_kind,
                        ValueKind::Float | ValueKind::Bipolar | ValueKind::Gate | ValueKind::Raw
                    ) {
                        match ron::to_string(&vec![(module.instance_name.as_str(), port.name)]) {
                            Ok(template)
                                if valid_completion_token(port.name)
                                    && valid_completion_token(&template) =>
                            {
                                scope_ports.push(port.name.to_owned());
                            }
                            _ => truncated = true,
                        }
                    }
                }
            }
            for category in [&mut inputs, &mut outputs, &mut scope_ports] {
                if category.len() > MAX_MODULE_ITEMS {
                    category.truncate(MAX_MODULE_ITEMS);
                    truncated = true;
                }
            }
            modules.push(ModuleRow {
                name: module.instance_name.clone(),
                kind: module.kind.clone(),
                parameters,
                inputs,
                outputs,
                scope_ports,
            });
        }
        match rack.cables() {
            Ok(current) => {
                let mut route_rows = current
                    .into_iter()
                    .map(|cable| CableRow {
                        source_module: cable.cable.source.0,
                        source_port: cable.cable.source.1,
                        target_module: cable.cable.target.0,
                        target_port: cable.cable.target.1,
                        occurrence: cable.cable.occurrence,
                    })
                    .collect::<Vec<_>>();
                route_rows.sort_by(|left, right| {
                    (
                        &left.source_module,
                        &left.source_port,
                        &left.target_module,
                        &left.target_port,
                        left.occurrence,
                    )
                        .cmp(&(
                            &right.source_module,
                            &right.source_port,
                            &right.target_module,
                            &right.target_port,
                            right.occurrence,
                        ))
                });
                route_rows.retain(|row| {
                    let valid = [
                        &row.source_module,
                        &row.source_port,
                        &row.target_module,
                        &row.target_port,
                    ]
                    .into_iter()
                    .all(|part| valid_completion_token(part));
                    truncated |= !valid;
                    valid
                });
                route_rows.retain(|row| {
                    let present = route_modules_present(row, &modules);
                    truncated |= !present;
                    present
                });
                if route_rows.len() > MAX_CABLES {
                    route_rows.truncate(MAX_CABLES);
                    truncated = true;
                }
                cables = route_rows;
            }
            Err(_) => truncated = true,
        }
        match rack.notes() {
            Ok(current) => {
                let mut note_rows = current
                    .into_iter()
                    .filter_map(|note| {
                        note.revisions.last().map(|revision| NoteRow {
                            id: note.id.get(),
                            active: revision.text.is_some(),
                        })
                    })
                    .collect::<Vec<_>>();
                note_rows.sort_by_key(|row| row.id);
                if note_rows.len() > MAX_NOTES {
                    note_rows.truncate(MAX_NOTES);
                    truncated = true;
                }
                notes = note_rows;
            }
            Err(_) => truncated = true,
        }
    } else {
        truncated = true;
    }
    fit_snapshot_budget(DataMessage::Snapshot {
        generation,
        commands,
        modules,
        cables,
        notes,
        truncated,
    })
}

#[cfg(unix)]
fn valid_completion_token(value: &str) -> bool {
    !value.is_empty()
        && value.chars().count() <= MAX_TOKEN_CHARS
        && !value.chars().any(char::is_whitespace)
}

#[cfg(unix)]
fn route_modules_present(route: &CableRow, modules: &[ModuleRow]) -> bool {
    modules
        .iter()
        .any(|module| module.name == route.source_module)
        && modules
            .iter()
            .any(|module| module.name == route.target_module)
}

#[cfg(unix)]
fn completion_schema(kind: &str) -> Option<&'static [oxurack::PortSchema]> {
    match kind {
        <super::ClockModule as OxurackModule>::KIND => {
            Some(<super::ClockModule as OxurackModule>::port_schema())
        }
        <super::LfoModule as OxurackModule>::KIND => {
            Some(<super::LfoModule as OxurackModule>::port_schema())
        }
        <super::TuringMachineModule as OxurackModule>::KIND => {
            Some(<super::TuringMachineModule as OxurackModule>::port_schema())
        }
        <oxurack::MidiOutModule as OxurackModule>::KIND => {
            Some(<oxurack::MidiOutModule as OxurackModule>::port_schema())
        }
        _ => None,
    }
}

#[cfg(unix)]
fn fit_snapshot_budget(mut message: DataMessage) -> DataMessage {
    loop {
        if serde_json::to_vec(&message).is_ok_and(|bytes| bytes.len() <= MAX_REPLY_TEXT) {
            break;
        }
        let DataMessage::Snapshot {
            commands,
            modules,
            cables,
            notes,
            truncated,
            ..
        } = &mut message
        else {
            return message;
        };
        *truncated = true;
        if cables.pop().is_some() {
            continue;
        }
        if notes.pop().is_some() {
            continue;
        }
        if let Some(last) = modules.last_mut()
            && (last.parameters.pop().is_some()
                || last.inputs.pop().is_some()
                || last.outputs.pop().is_some()
                || last.scope_ports.pop().is_some())
        {
            continue;
        }
        if let Some(module) = modules.pop() {
            cables.retain(|route| {
                route.source_module != module.name && route.target_module != module.name
            });
            continue;
        }
        if commands.pop().is_some() {
            continue;
        }
        break;
    }
    message
}

#[cfg(any(test, not(unix)))]
fn finish_owner<S, W, E>(
    rack: &mut Oxurack,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    diagnostics: &mut E,
    view: &mut SessionView,
    failure: &mut LiveFailure,
) where
    S: playback::MidiSender,
    W: TraceSink,
    E: Write,
{
    let cleanup_errors = finish_owner_core(rack, session, trace, failure);
    for error in cleanup_errors {
        if let Err(diagnostic_error) = writeln!(
            diagnostics,
            "oxurack: MIDI shutdown cleanup failed: {error}"
        ) {
            failure.push(
                "MIDI cleanup diagnostic write",
                boxed(diagnostic_error.to_string()),
            );
        }
    }
    for _ in 0..32 {
        if let Err(error) = flush_watch(rack, view, diagnostics) {
            failure.push("observation shutdown flush", error);
            break;
        }
    }
    if let Err(error) = diagnostics.flush() {
        failure.push("diagnostic flush", boxed(error.to_string()));
    }
}

fn finish_owner_core<S, W>(
    rack: &mut Oxurack,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    failure: &mut LiveFailure,
) -> Vec<String>
where
    S: playback::MidiSender,
    W: TraceSink,
{
    rack.stop();
    if let Err(error) = rack.reset() {
        failure.push("shutdown reset", boxed(error.to_string()));
    }
    if let Err(error) = deliver_drained(rack, session, trace, DrainPurpose::Cleanup) {
        failure.push("shutdown MIDI delivery", error);
    }
    let mut cleanup_errors = Vec::new();
    if let Some(session) = session {
        for error in session.finish().to_vec() {
            failure.push("MIDI session finish", boxed(error.clone()));
            cleanup_errors.push(error);
        }
    }
    if let Err(error) = trace.flush_batch() {
        failure.push("MIDI trace flush", boxed(error.to_string()));
    }
    cleanup_errors
}

#[derive(Default, Debug)]
struct LiveFailure {
    causes: Vec<FailureCause>,
}

#[derive(Debug)]
struct FailureCause {
    stage: String,
    error: Box<dyn Error>,
}

impl LiveFailure {
    fn push(&mut self, stage: impl Into<String>, error: Box<dyn Error>) {
        self.causes.push(FailureCause {
            stage: stage.into(),
            error,
        });
    }

    fn is_empty(&self) -> bool {
        self.causes.is_empty()
    }
}

impl fmt::Display for LiveFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, cause) in self.causes.iter().enumerate() {
            if index == 0 {
                write!(formatter, "{}: {}", cause.stage, cause.error)?;
            } else {
                write!(formatter, "; {}: {}", cause.stage, cause.error)?;
            }
        }
        Ok(())
    }
}

impl Error for LiveFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.causes.first().map(|cause| cause.error.as_ref())
    }
}

#[cfg(any(test, not(unix)))]
pub(super) fn combine_results(
    primary: Result<(), Box<dyn Error>>,
    cleanup: Result<(), Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    match (primary, cleanup) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
        (Err(primary), Err(cleanup)) => {
            let mut failure = LiveFailure::default();
            failure.push("live session", primary);
            failure.push("stdin reader shutdown", cleanup);
            Err(Box::new(failure))
        }
    }
}

#[derive(Clone, Copy)]
enum InputAction {
    Continue,
    Started,
    Exit,
}

struct CommandResult {
    action: InputAction,
    status: ReplyStatus,
}

#[cfg(any(test, not(unix)))]
struct CommandBatch {
    consumed: usize,
    exit: bool,
    terminal_error: Option<Box<dyn Error>>,
}

#[derive(Default)]
pub(super) struct SessionView {
    cursor: Option<oxurack::ObservationCursor>,
    origin: Option<PatchOrigin>,
    display_name: Option<String>,
    selectors: Vec<oxurack::ScopeSelector>,
    capacity: usize,
    last_save: Option<PathBuf>,
    scope_live: super::scope_live::ScopeController,
    pending_scope_fence: Option<super::scope_live::ScopeUpdate>,
    scope_boundary_deferred: bool,
    controller_status: Option<String>,
}

impl SessionView {
    #[cfg(test)]
    fn from_rack(rack: &mut Oxurack, startup_path: Option<&Path>) -> Self {
        Self::from_rack_with_preferences(rack, startup_path, None)
    }

    fn from_rack_with_preferences(
        rack: &mut Oxurack,
        startup_path: Option<&Path>,
        scope_preferences: Option<(Vec<oxurack::ScopeSelector>, usize)>,
    ) -> Self {
        let (selectors, capacity) = scope_preferences.unwrap_or_else(|| {
            (
                rack.scope()
                    .map_or_else(Vec::new, |capture| capture.selectors().to_vec()),
                rack.scope().map_or(100_000, |capture| capture.capacity()),
            )
        });
        let mut view = Self {
            capacity,
            selectors,
            ..Self::default()
        };
        view.refresh(rack, startup_path.map(Path::to_path_buf));
        view
    }

    fn refresh(&mut self, rack: &mut Oxurack, path_fallback: Option<PathBuf>) {
        let observed_origin = rack.patch_info().ok().flatten().map(|info| info.origin);
        if rack.has_patch() {
            self.origin = observed_origin
                .or_else(|| path_fallback.clone().map(PatchOrigin::File))
                .or_else(|| self.origin.clone())
                .or(Some(PatchOrigin::InMemory));
        } else {
            self.origin = None;
        }
        let rack_name = rack
            .snapshot_patch()
            .ok()
            .and_then(|patch| patch.rack.map(|rack| rack.display_name))
            .filter(|name| !name.is_empty());
        self.display_name = rack_name.or_else(|| {
            path_fallback
                .map(|path| path.display().to_string())
                .or_else(|| match &self.origin {
                    Some(PatchOrigin::File(path)) => Some(path.display().to_string()),
                    Some(PatchOrigin::InMemory) => Some("<in-memory>".to_owned()),
                    Some(_) => Some("<unknown-origin>".to_owned()),
                    None => None,
                })
        });
    }

    fn display_path(&self) -> PathBuf {
        match &self.origin {
            Some(PatchOrigin::File(path)) => path.clone(),
            Some(PatchOrigin::InMemory) => PathBuf::from("<in-memory>"),
            Some(_) => PathBuf::from("<unknown-origin>"),
            None => PathBuf::from("<unloaded>"),
        }
    }
}

#[cfg(any(test, not(unix)))]
fn process_ready_commands(
    first: Option<Input>,
    receiver: &Receiver<Input>,
    mut apply: impl FnMut(Input) -> Result<InputAction, Box<dyn Error>>,
) -> CommandBatch {
    let mut batch = CommandBatch {
        consumed: 0,
        exit: false,
        terminal_error: None,
    };
    let mut next = first;
    while !batch.exit && batch.consumed < COMMANDS_PER_TURN {
        let input = match next.take() {
            Some(input) => input,
            None => match receiver.try_recv() {
                Ok(input) => input,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    batch.terminal_error =
                        Some(boxed("stdin reader disconnected without sending EOF"));
                    batch.exit = true;
                    break;
                }
            },
        };
        batch.consumed += 1;
        match apply(input) {
            Ok(InputAction::Continue | InputAction::Started) => {}
            Ok(InputAction::Exit) => batch.exit = true,
            Err(error) => {
                batch.terminal_error = Some(error);
                batch.exit = true;
            }
        }
    }
    batch
}

#[derive(Debug, PartialEq, Eq)]
#[cfg(any(test, not(unix)))]
enum OwnerTurn {
    Continue,
    Wait(Duration),
    Exit,
}

#[allow(clippy::too_many_arguments)]
#[cfg(any(test, not(unix)))]
fn owner_turn<S, W, E, C>(
    rack: &mut Oxurack,
    patch: Option<&Path>,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    diagnostics: &mut E,
    receiver: &Receiver<Input>,
    cancellation: &AtomicBool,
    pending: &mut Option<Input>,
    deadline: &mut Instant,
    now: &mut C,
) -> Result<OwnerTurn, Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
    E: Write,
    C: FnMut() -> Instant,
{
    owner_turn_with_watch(
        rack,
        patch,
        session,
        trace,
        diagnostics,
        receiver,
        cancellation,
        pending,
        &mut SessionView::default(),
        deadline,
        now,
    )
}

#[allow(clippy::too_many_arguments)]
#[cfg(any(test, not(unix)))]
fn owner_turn_with_watch<S, W, E, C>(
    rack: &mut Oxurack,
    patch: Option<&Path>,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    diagnostics: &mut E,
    receiver: &Receiver<Input>,
    cancellation: &AtomicBool,
    pending: &mut Option<Input>,
    view: &mut SessionView,
    deadline: &mut Instant,
    now: &mut C,
) -> Result<OwnerTurn, Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
    E: Write,
    C: FnMut() -> Instant,
{
    if cancellation.load(Ordering::SeqCst) {
        return Ok(OwnerTurn::Exit);
    }

    let first = match pending.take() {
        Some(input) => Some(input),
        None => match receiver.try_recv() {
            Ok(input) => Some(input),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                return Err(boxed("stdin reader disconnected without sending EOF"));
            }
        },
    };
    let batch = process_ready_commands(first, receiver, |input| {
        let was_running = rack.is_running();
        let action =
            handle_input_with_watch(rack, patch, input, session, trace, diagnostics, view)?;
        if !was_running && rack.is_running() && matches!(action, InputAction::Started) {
            *deadline = now() + SAMPLE_PERIOD;
        }
        Ok(action)
    });
    if let Some(error) = batch.terminal_error {
        return Err(error);
    }
    if batch.exit || cancellation.load(Ordering::SeqCst) {
        return Ok(OwnerTurn::Exit);
    }

    if rack.is_running() && now() >= *deadline {
        tick_once(rack, session, trace)?;
        *deadline = now() + SAMPLE_PERIOD;
        flush_watch(rack, view, diagnostics)?;
        return Ok(OwnerTurn::Continue);
    }

    flush_watch(rack, view, diagnostics)?;

    let wait = if rack.is_running() {
        deadline.saturating_duration_since(now())
    } else {
        PAUSED_POLL
    };
    Ok(OwnerTurn::Wait(wait))
}

#[cfg(any(test, not(unix)))]
fn handle_input<S, W, E>(
    rack: &mut Oxurack,
    patch: Option<&Path>,
    input: Input,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    diagnostics: &mut E,
) -> Result<InputAction, Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
    E: Write,
{
    handle_input_with_watch(
        rack,
        patch,
        input,
        session,
        trace,
        diagnostics,
        &mut SessionView::default(),
    )
}

#[cfg(any(test, not(unix)))]
fn handle_input_with_watch<S, W, E>(
    rack: &mut Oxurack,
    _patch: Option<&Path>,
    input: Input,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    diagnostics: &mut E,
    view: &mut SessionView,
) -> Result<InputAction, Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
    E: Write,
{
    handle_input_with_watch_typed(rack, _patch, input, session, trace, diagnostics, view)
        .map(|result| result.action)
}

fn handle_input_with_watch_typed<S, W, E>(
    rack: &mut Oxurack,
    _patch: Option<&Path>,
    input: Input,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    diagnostics: &mut E,
    view: &mut SessionView,
) -> Result<CommandResult, Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
    E: Write,
{
    let mut status = ReplyStatus::Ok;
    #[cfg(any(test, not(unix)))]
    let line = match input {
        Input::Line(line) => line,
        Input::RejectedLine(reason) => {
            writeln!(diagnostics, "oxurack: {reason}")?;
            diagnostics.flush()?;
            return Ok(CommandResult {
                action: InputAction::Continue,
                status: ReplyStatus::Rejected,
            });
        }
        Input::Eof => {
            return Ok(CommandResult {
                action: InputAction::Exit,
                status: ReplyStatus::Ok,
            });
        }
        Input::ReadError(error) => return Err(boxed(format!("stdin read failed: {error}"))),
        Input::Disconnected => {
            return Err(boxed("stdin reader disconnected without sending EOF"));
        }
    };
    #[cfg(all(unix, not(test)))]
    let Input::Line(line) = input;
    let command = line.trim();
    if command.is_empty() {
        return Ok(CommandResult {
            action: InputAction::Continue,
            status,
        });
    }
    let mut words = command.split_whitespace();
    let verb = words.next().unwrap_or_default();
    let rest = command[verb.len()..].trim_start();
    match verb {
        "help" if rest.is_empty() => {
            writeln!(
                diagnostics,
                "help | play | pause | reset | load PATH | unload | restart | remove MODULE | patch SM SP TM TP [RON_OPTION_TRANSFORM] | unpatch SM SP TM TP OCC | cables | label get|set|clear TARGET FIELD [RON_VALUE] | note list|add|edit|delete|history | find [exact|subtree] any|all [RON_TAGS] | controller status | watch on|off | get MODULE PARAM | set MODULE PARAM VALUE | status | scope [text] | scope live|freeze|resume|off|status | scope-select [(MODULE, PORT), ...] | save PATH | scope-save PATH | quit\n\
                 examples: get clock_main bpm; set clock_main bpm 90; get tm_main inversion_probability; set tm_main inversion_probability 0.5; set tm_main write_mode force_one; scope-select [(\"tm_main\", \"register_bits\"), (\"tm_main\", \"gate\")]; save /tmp/live-patch.ron\n\
                 notes: note add (\"motif\", Some(\"Duncan\")); note edit 1 (\"new text\", None); note delete 1 Some(\"Marjorie\"); note history 1. IDs persist in patch schema 1.1; authors are explicit and may be None; empty text is valid; deletions retain tombstones. Full-list label replacement gets fresh IDs. Older readers may ignore journal history; saving with them can lose it.\n\
                 pause stops and silences at the current sample without rewinding; reset silences while preserving running state\n\
                 Unix trace uses --trace-capacity N (default 4096, range 1..=65536); reservations and committed rows occupy capacity until child stdout write+flush ACK; batches contain at most 64 rows. A 500ms observed-service age limit stops playback explicitly and still attempts MIDI cleanup"
            )?;
        }
        "play" if rest.is_empty() => {
            if !rack.has_patch() {
                writeln!(diagnostics, "oxurack: play rejected; no patch is loaded")?;
                diagnostics.flush()?;
                return Ok(CommandResult {
                    action: InputAction::Continue,
                    status: ReplyStatus::Rejected,
                });
            }
            let was_running = rack.is_running();
            rack.start();
            if !was_running && view.scope_boundary_deferred {
                advance_scope_boundary(rack, view, super::scope_live::ScopeBoundaryReason::Play)?;
                view.scope_boundary_deferred = false;
            }
            writeln!(
                diagnostics,
                "oxurack: playing from sample {}",
                rack.sample_time().completed_samples()
            )?;
            if !was_running {
                diagnostics.flush()?;
                return Ok(CommandResult {
                    action: InputAction::Started,
                    status,
                });
            }
        }
        "pause" if rest.is_empty() => {
            if rack.is_running() {
                view.scope_boundary_deferred = true;
                rack.stop();
                rack.execute_command(&CoreCommand::Panic)
                    .map_err(|error| boxed(format!("pause reset failed: {error}")))?;
                deliver_drained(rack, session, trace, DrainPurpose::Cleanup)?;
                writeln!(
                    diagnostics,
                    "oxurack: paused at sample {}",
                    rack.sample_time().completed_samples()
                )?;
            } else {
                writeln!(
                    diagnostics,
                    "oxurack: already paused at sample {}",
                    rack.sample_time().completed_samples()
                )?;
            }
        }
        "reset" if rest.is_empty() => {
            rack.execute_command(&CoreCommand::Panic)
                .map_err(|error| boxed(format!("reset failed: {error}")))?;
            deliver_drained(rack, session, trace, DrainPurpose::Cleanup)?;
            advance_scope_boundary(rack, view, super::scope_live::ScopeBoundaryReason::Reset)?;
            writeln!(
                diagnostics,
                "oxurack: reset at sample {}",
                rack.sample_time().completed_samples()
            )?;
        }
        "get" => match parse_pair(rest) {
            Ok((module, parameter)) => match rack.parameter(module, parameter) {
                Ok(value) => writeln!(
                    diagnostics,
                    "{module}.{parameter}={}",
                    display_parameter(&value)
                )?,
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: get failed: {error}")?
                }
            },
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "set" => match parse_set(rest) {
            Ok((module, parameter, raw)) => {
                match set_live_parameter(rack, module, parameter, raw) {
                    Ok(value) => writeln!(
                        diagnostics,
                        "{module}.{parameter}={}",
                        display_parameter(&value)
                    )?,
                    Err(error) => {
                        status = ReplyStatus::Error;
                        writeln!(diagnostics, "oxurack: set failed: {error}")?
                    }
                }
            }
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "status" if rest.is_empty() && !rack.has_patch() => {
            writeln!(diagnostics, "patch=<unloaded> sample=0 running=false")?;
        }
        "status" if rest.is_empty() => match rack.snapshot_patch() {
            Ok(snapshot) => {
                writeln!(
                    diagnostics,
                    "patch={} version={} origin={:?} last_save={:?} sample={} running={} global_bpm={}",
                    view.display_name.as_deref().unwrap_or("<unloaded>"),
                    snapshot.version,
                    view.origin,
                    view.last_save,
                    rack.sample_time().completed_samples(),
                    rack.is_running(),
                    snapshot.bpm
                )?;
                writeln!(
                    diagnostics,
                    "global BPM is patch metadata and differs from a Clock module's audible bpm parameter"
                )?;
                let mut modules: Vec<_> = snapshot.modules.iter().collect();
                modules.sort_by(|left, right| left.instance_name.cmp(&right.instance_name));
                for module in modules {
                    writeln!(
                        diagnostics,
                        "module={} display_name={:?} kind={}",
                        module.instance_name,
                        rack.module_display_name(&module.instance_name)?,
                        module.kind
                    )?;
                    let mut parameters: Vec<_> = module.parameters.iter().collect();
                    parameters.sort_by(|left, right| left.0.cmp(right.0));
                    for (name, value) in parameters {
                        writeln!(diagnostics, "  {name}={}", display_parameter(value))?;
                    }
                }
            }
            Err(error) => {
                status = ReplyStatus::Error;
                writeln!(diagnostics, "oxurack: status failed: {error}")?
            }
        },
        "scope" if matches!(rest, "live" | "freeze" | "resume" | "off" | "status") => {
            let scope_command = match rest {
                "live" => super::scope_live::ScopeCommand::Live,
                "freeze" => super::scope_live::ScopeCommand::Freeze,
                "resume" => super::scope_live::ScopeCommand::Resume,
                "off" => super::scope_live::ScopeCommand::Off,
                "status" => super::scope_live::ScopeCommand::Status,
                _ => unreachable!(),
            };
            if scope_command == super::scope_live::ScopeCommand::Status {
                let mode = match view.scope_live.mode() {
                    super::scope_live::ScopeMode::Off => "off",
                    super::scope_live::ScopeMode::Live => "live",
                    super::scope_live::ScopeMode::Frozen => "frozen",
                };
                let image = view.scope_live.image();
                writeln!(
                    diagnostics,
                    "scope mode={mode} running={} revision={} current_epoch={} captured_epoch={} image={} captured_sample={} current_sample={} cut={} why={}",
                    rack.is_running(),
                    view.scope_live.revision(),
                    view.scope_live.current_epoch(),
                    image.map_or_else(
                        || "none".to_owned(),
                        |image| image.captured_epoch.to_string()
                    ),
                    image.map_or_else(|| "none".to_owned(), |image| image.id.to_string()),
                    image.map_or_else(
                        || "none".to_owned(),
                        |image| image.captured_sample.to_string()
                    ),
                    rack.sample_time().completed_samples(),
                    view.scope_live.first_record(),
                    view.scope_live.boundary_reason().as_str(),
                )?;
            } else {
                let capture_ordinal = scope_capture_ordinal(rack)?;
                let body = if scope_command == super::scope_live::ScopeCommand::Freeze
                    && view.scope_live.mode() != super::scope_live::ScopeMode::Frozen
                {
                    let mut bytes = Vec::new();
                    if let Some(capture) = rack.scope() {
                        super::scope_plot::write_live_view(
                            &mut bytes,
                            &view.display_path(),
                            rack.sample_time(),
                            capture,
                            view.scope_live.first_record(),
                        )?;
                    } else {
                        super::scope_plot::write_unavailable_live_view(&mut bytes)?;
                    }
                    Some(String::from_utf8(bytes).map_err(|error| boxed(error.to_string()))?)
                } else {
                    None
                };
                match view.scope_live.command(
                    scope_command,
                    Instant::now(),
                    rack.sample_time().completed_samples(),
                    capture_ordinal,
                    body,
                ) {
                    Ok(Some(update)) => {
                        let mode = match update.mode {
                            super::scope_live::ScopeMode::Off => "off",
                            super::scope_live::ScopeMode::Live => "live",
                            super::scope_live::ScopeMode::Frozen => "frozen",
                        };
                        view.pending_scope_fence = Some(update);
                        writeln!(diagnostics, "oxurack: Scope {mode}")?;
                    }
                    Ok(None) => {
                        let mode = match view.scope_live.mode() {
                            super::scope_live::ScopeMode::Off => "off",
                            super::scope_live::ScopeMode::Live => "live",
                            super::scope_live::ScopeMode::Frozen => "frozen",
                        };
                        writeln!(diagnostics, "oxurack: Scope {mode} (unchanged)")?;
                    }
                    Err(super::scope_live::ScopeCommandError::RequiresLiveOrFrozen) => {
                        status = ReplyStatus::Rejected;
                        writeln!(
                            diagnostics,
                            "oxurack: freeze/resume requires Scope live or frozen"
                        )?;
                    }
                    Err(error) => {
                        return Err(boxed(format!("Scope transition failed: {error:?}")));
                    }
                }
            }
        }
        "scope" if rest == "text" => match rack.scope() {
            Some(capture) => {
                let current_path = view.display_path();
                workbench::write_view(diagnostics, &current_path, rack.sample_time(), capture, 12)?
            }
            None => {
                status = ReplyStatus::Error;
                writeln!(diagnostics, "oxurack: Scope capture is unavailable")?
            }
        },
        "scope" if rest.is_empty() => match rack.scope() {
            Some(capture) => {
                let current_path = view.display_path();
                super::scope_plot::write_view(
                    diagnostics,
                    &current_path,
                    rack.sample_time(),
                    capture,
                )?
            }
            None => {
                status = ReplyStatus::Error;
                writeln!(diagnostics, "oxurack: Scope capture is unavailable")?
            }
        },
        "scope" => {
            status = ReplyStatus::Rejected;
            writeln!(
                diagnostics,
                "oxurack: usage: scope [text|live|freeze|resume|off|status]"
            )?;
        }
        "scope-select" => {
            let capacity = view.capacity.max(1);
            match parse_scope_select(rest) {
                Err(message) => {
                    status = ReplyStatus::Rejected;
                    writeln!(diagnostics, "oxurack: {message}")?
                }
                Ok(selectors) => match rack.configure_scope(&selectors, capacity) {
                    Ok(_) => {
                        view.selectors = selectors;
                        view.capacity = capacity;
                        advance_scope_boundary(
                            rack,
                            view,
                            super::scope_live::ScopeBoundaryReason::Select,
                        )?;
                        writeln!(diagnostics, "oxurack: Scope selectors updated")?
                    }
                    Err(error) => {
                        status = ReplyStatus::Error;
                        writeln!(diagnostics, "oxurack: Scope selection failed: {error}")?
                    }
                },
            }
        }
        "save" => match one_path(rest) {
            Ok(path) => match rack.execute_command(&CoreCommand::SavePatch(path.clone())) {
                Ok(()) => writeln!(
                    diagnostics,
                    "oxurack: saved live configuration to {}",
                    path.display()
                )
                .and_then(|()| {
                    view.last_save = Some(path);
                    Ok(())
                })?,
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: save failed: {error}")?
                }
            },
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "scope-save" => match one_path(rest) {
            Ok(path) => match save_scope(rack, &path) {
                Ok(()) => writeln!(
                    diagnostics,
                    "oxurack: saved Scope CSV to {}",
                    path.display()
                )?,
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: Scope save failed: {error}")?
                }
            },
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "watch" => match rest {
            "on" => {
                if view.cursor.is_none() {
                    match rack.observe(oxurack::ObservationStart::Now) {
                        Ok(cursor) => view.cursor = Some(cursor),
                        Err(error) => {
                            status = ReplyStatus::Error;
                            writeln!(
                                diagnostics,
                                "oxurack: observation watch unavailable: {error}"
                            )?;
                            diagnostics.flush()?;
                            return Ok(CommandResult {
                                action: InputAction::Continue,
                                status,
                            });
                        }
                    }
                }
                writeln!(diagnostics, "oxurack: observation watch on")?;
            }
            "off" => {
                view.cursor = None;
                writeln!(diagnostics, "oxurack: observation watch off")?;
            }
            _ => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: usage: watch on|off")?
            }
        },
        "load" => match one_path(rest) {
            Ok(path) => match rack.execute_command(&CoreCommand::LoadPatch(path.clone())) {
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: load failed: {error}")?
                }
                Ok(()) => {
                    view.refresh(rack, Some(path.clone()));
                    deliver_drained(rack, session, trace, DrainPurpose::Cleanup)?;
                    reconfigure_scope(
                        rack,
                        view,
                        diagnostics,
                        super::scope_live::ScopeBoundaryReason::Load,
                    )?;
                    writeln!(diagnostics, "oxurack: loaded {}", path.display())?;
                }
            },
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "restart" if rest.is_empty() => {
            match rack.restart().map_err(|error| boxed(error.to_string())) {
                Ok(()) => {
                    view.refresh(rack, None);
                    deliver_drained(rack, session, trace, DrainPurpose::Cleanup)?;
                    reconfigure_scope(
                        rack,
                        view,
                        diagnostics,
                        super::scope_live::ScopeBoundaryReason::Restart,
                    )?;
                    writeln!(diagnostics, "oxurack: restarted at sample 0")?;
                }
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: restart failed: {error}")?
                }
            }
        }
        "unload" if rest.is_empty() => {
            match rack
                .unload_patch()
                .map_err(|error| boxed(error.to_string()))
            {
                Ok(()) => {
                    view.origin = None;
                    view.display_name = None;
                    rack.disable_scope();
                    deliver_drained(rack, session, trace, DrainPurpose::Cleanup)?;
                    advance_scope_boundary(
                        rack,
                        view,
                        super::scope_live::ScopeBoundaryReason::Unload,
                    )?;
                    writeln!(diagnostics, "oxurack: unloaded")?
                }
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: unload failed: {error}")?
                }
            }
        }
        "remove" => match one_word(rest) {
            Some(module) => {
                match rack
                    .remove_module(module)
                    .map_err(|error| boxed(error.to_string()))
                {
                    Ok(()) => {
                        deliver_drained(rack, session, trace, DrainPurpose::Cleanup)?;
                        if view
                            .selectors
                            .iter()
                            .any(|selector| selector.module == module)
                        {
                            view.selectors = view
                                .selectors
                                .iter()
                                .filter(|selector| selector.module != module)
                                .cloned()
                                .collect();
                            reconfigure_scope(
                                rack,
                                view,
                                diagnostics,
                                super::scope_live::ScopeBoundaryReason::Remove,
                            )?;
                        } else {
                            advance_scope_boundary(
                                rack,
                                view,
                                super::scope_live::ScopeBoundaryReason::Remove,
                            )?;
                        }
                        writeln!(diagnostics, "oxurack: removed {module}")?;
                    }
                    Err(error) => {
                        status = ReplyStatus::Error;
                        writeln!(diagnostics, "oxurack: remove failed: {error}")?
                    }
                }
            }
            None => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: usage: remove MODULE")?
            }
        },
        "cables" if rest.is_empty() => match rack.cables() {
            Ok(cables) => {
                for cable in cables {
                    writeln!(
                        diagnostics,
                        "cable={} {}.{} -> {}.{} occurrence={} transform={:?}",
                        cable.cable.id.get(),
                        cable.cable.source.0,
                        cable.cable.source.1,
                        cable.cable.target.0,
                        cable.cable.target.1,
                        cable.cable.occurrence,
                        cable.cable.transform
                    )?;
                }
            }
            Err(error) => {
                status = ReplyStatus::Error;
                writeln!(diagnostics, "oxurack: cables unavailable: {error}")?
            }
        },
        "patch" => match parse_patch(rest) {
            Ok((route, transform)) => match rack.patch_with_source(
                route.0,
                route.1,
                transform,
                oxurack::ChangeSource::Command,
            ) {
                Ok(occurrence) => {
                    writeln!(diagnostics, "oxurack: connected occurrence {occurrence}")?
                }
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: patch failed: {error}")?
                }
            },
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "unpatch" => match parse_unpatch(rest) {
            Ok((route, occurrence)) => match rack.unpatch_with_source(
                route.0,
                route.1,
                occurrence,
                oxurack::ChangeSource::DirectApi,
            ) {
                Ok(()) => writeln!(
                    diagnostics,
                    "oxurack: disconnected occurrence {occurrence}"
                )?,
                Err(error) => {
                    status = ReplyStatus::Error;
                    writeln!(diagnostics, "oxurack: unpatch failed: {error}")?
                }
            },
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "find" => match parse_find_with_scope(rest) {
            Ok((mode, scope, tags)) => {
                let tag_refs: Vec<_> = tags.iter().map(String::as_str).collect();
                match rack.find_tags_scoped(mode, scope, &tag_refs) {
                    Ok(targets) => {
                        for target in targets {
                            writeln!(
                                diagnostics,
                                "lifetime={} {:?}",
                                target.lifetime.get(),
                                target.target
                            )?;
                        }
                    }
                    Err(error) => {
                        status = ReplyStatus::Error;
                        writeln!(diagnostics, "oxurack: find failed: {error:?}")?
                    }
                }
            }
            Err(message) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: {message}")?
            }
        },
        "controller" if one_word(rest) == Some("status") => {
            writeln!(
                diagnostics,
                "oxurack: controller {}",
                view.controller_status
                    .as_deref()
                    .unwrap_or("disabled epoch=1 last_cc=none")
            )?;
        }
        "controller" => {
            status = ReplyStatus::Rejected;
            writeln!(diagnostics, "oxurack: usage: controller status")?;
        }
        "note" => match handle_note(rack, rest, diagnostics) {
            Ok(()) => {
                view.refresh(rack, None);
            }
            Err(error) if is_reply_too_large(error.as_ref()) || error.is::<io::Error>() => {
                return Err(error);
            }
            Err(error) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: note failed: {error}")?
            }
        },
        "label" => match handle_label(rack, rest, diagnostics) {
            Ok(()) => {
                view.refresh(rack, None);
            }
            Err(error) if is_reply_too_large(error.as_ref()) || error.is::<io::Error>() => {
                return Err(error);
            }
            Err(error) => {
                status = ReplyStatus::Rejected;
                writeln!(diagnostics, "oxurack: label failed: {error}")?
            }
        },
        "quit" if rest.is_empty() => {
            return Ok(CommandResult {
                action: InputAction::Exit,
                status,
            });
        }
        _ => {
            status = ReplyStatus::Rejected;
            writeln!(
                diagnostics,
                "oxurack: unknown command or extra arguments; enter help"
            )?
        }
    }
    diagnostics.flush()?;
    Ok(CommandResult {
        action: InputAction::Continue,
        status,
    })
}

#[derive(Clone, Copy)]
enum DrainPurpose {
    Performance,
    Cleanup,
}

fn deliver_drained<S, W>(
    rack: &mut Oxurack,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    purpose: DrainPurpose,
) -> Result<(), Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
{
    let events: Vec<MidiOutputEvent> = rack.drain_midi().collect();
    deliver_events(rack, session, trace, events, purpose)
}

fn deliver_events<S, W>(
    rack: &mut Oxurack,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
    events: Vec<MidiOutputEvent>,
    purpose: DrainPurpose,
) -> Result<(), Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
{
    for event in &events {
        rack.record_scope_midi(*event, MidiDelivery::Generated);
    }
    trace.record_generated(events.len());
    let mut failure = LiveFailure::default();
    let admitted = match trace.reserve_batch(events.len()) {
        Ok(()) => true,
        Err(error) => {
            failure.push("MIDI trace admission", error);
            false
        }
    };
    if !admitted {
        trace.record_trace_omitted(events.len());
        if matches!(purpose, DrainPurpose::Performance) {
            trace.record_native_unsent(events.len());
            trace.release_unused();
            return Err(Box::new(failure));
        }
    }
    let mut committed = 0usize;
    for (index, event) in events.iter().copied().enumerate() {
        if let Some(session) = session.as_deref_mut() {
            trace.record_native_attempt();
            if let Err(error) = session.send_performance(event) {
                trace.record_native_unsent(if matches!(purpose, DrainPurpose::Performance) {
                    events.len() - index
                } else {
                    1
                });
                if admitted {
                    trace.record_trace_omitted(if matches!(purpose, DrainPurpose::Performance) {
                        events.len() - index
                    } else {
                        1
                    });
                }
                failure.push("native MIDI send", error);
                if matches!(purpose, DrainPurpose::Performance) {
                    break;
                }
                continue;
            }
            trace.record_native_success();
            rack.record_scope_midi(event, MidiDelivery::Sent);
        }
        if !admitted {
            continue;
        }
        if let Err(error) = trace.commit_reserved(event) {
            trace.record_trace_omitted(events.len() - index);
            failure.push("MIDI trace commit", error);
            if matches!(purpose, DrainPurpose::Performance) {
                break;
            }
            continue;
        }
        committed += 1;
    }
    trace.release_unused();
    if let Err(error) = trace.flush_batch() {
        trace.record_trace_omitted(events.len().saturating_sub(committed));
        failure.push("MIDI trace flush", error);
    }
    if failure.is_empty() {
        Ok(())
    } else {
        Err(Box::new(failure))
    }
}

#[cfg(any(test, not(unix)))]
fn flush_watch<E: Write>(
    rack: &Oxurack,
    watch: &mut SessionView,
    diagnostics: &mut E,
) -> Result<(), Box<dyn Error>> {
    if let Some(page) = take_watch_page(rack, watch)? {
        writeln!(diagnostics, "{}", page.text)?;
        diagnostics.flush()?;
    }
    Ok(())
}

pub(super) struct WatchPage {
    pub(super) from: u64,
    pub(super) through: u64,
    pub(super) omitted: Option<(u64, u64)>,
    pub(super) text: String,
}

#[derive(Debug)]
struct WatchPageTooLarge {
    from: u64,
    through: u64,
}

impl fmt::Display for WatchPageTooLarge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "watch page [{},{}) exceeds the 16384-byte presentation limit; use watch off, reduce oversized metadata, then inspect current state or start a new watch",
            self.from, self.through
        )
    }
}

impl Error for WatchPageTooLarge {}

pub(super) fn take_watch_page(
    rack: &Oxurack,
    watch: &mut SessionView,
) -> Result<Option<WatchPage>, Box<dyn Error>> {
    let Some(cursor) = watch.cursor.as_mut() else {
        return Ok(None);
    };
    let page = match rack.read_observations(cursor, NonZeroUsize::new(32).unwrap()) {
        Ok(page) => page,
        Err(error) => {
            watch.cursor = None;
            return Ok(Some(WatchPage {
                from: 0,
                through: 0,
                omitted: None,
                text: format!("oxurack: observation watch stopped: {error}"),
            }));
        }
    };
    if page.gap.is_none() && page.records.is_empty() {
        return Ok(None);
    }
    let omitted = page.gap.map(|gap| (gap.from.get(), gap.to.get()));
    let from = page.records.first().map_or_else(
        || omitted.map_or(0, |gap| gap.1),
        |record| record.sequence.get(),
    );
    let through = page
        .records
        .last()
        .map_or(from, |record| record.sequence.get().saturating_add(1));
    let mut text = BoundedReply::new();
    let rendered = (|| -> io::Result<()> {
        if let Some((gap_from, gap_to)) = omitted {
            writeln!(
                text,
                "watch gap=[{gap_from},{gap_to}); missing history cannot be reconstructed; inspect current state with status, cables, or label get <target> <kind>; use watch off then watch on to resume at now"
            )?;
        }
        for record in page.records {
            let source = observation_source(&record.change);
            writeln!(
                text,
                "seq={} batch={} last={} lifetime={} sample={} source={} change={:?}",
                record.sequence.get(),
                record.batch.get(),
                record.last_in_batch,
                record.lifetime.get(),
                record.sample,
                source,
                record.change
            )?;
        }
        Ok(())
    })();
    if let Err(error) = rendered {
        if is_reply_too_large(&error) {
            return Err(Box::new(WatchPageTooLarge { from, through }));
        }
        return Err(Box::new(error));
    }
    Ok(Some(WatchPage {
        from,
        through,
        omitted,
        text: text.into_text(),
    }))
}

fn observation_source(change: &oxurack::ObservationChange) -> String {
    let source = match change {
        oxurack::ObservationChange::Core(
            oxurack_core::OwnedChange::CableConnected { source, .. }
            | oxurack_core::OwnedChange::CableDisconnected { source, .. }
            | oxurack_core::OwnedChange::ParameterChanged { source, .. }
            | oxurack_core::OwnedChange::LabelChanged { source, .. },
        ) => Some(format!("{source:?}")),
        oxurack::ObservationChange::Core(oxurack_core::OwnedChange::PatchLoaded {
            source, ..
        }) => Some(format!("{source:?}")),
        oxurack::ObservationChange::Core(
            oxurack_core::OwnedChange::NoteCreated { source, .. }
            | oxurack_core::OwnedChange::NoteEdited { source, .. }
            | oxurack_core::OwnedChange::NoteDeleted { source, .. },
        ) => Some(format!("{source:?}")),
        oxurack::ObservationChange::Core(oxurack_core::OwnedChange::NoteLoaded {
            source, ..
        }) => Some(format!("{source:?}")),
        oxurack::ObservationChange::Reset { source }
        | oxurack::ObservationChange::GlobalBpmChanged { source, .. } => {
            Some(format!("{source:?}"))
        }
        _ => None,
    };
    source.unwrap_or_else(|| "-".to_owned())
}

fn tick_once<S, W>(
    rack: &mut Oxurack,
    session: &mut Option<&mut playback::Session<S>>,
    trace: &mut W,
) -> Result<(), Box<dyn Error>>
where
    S: playback::MidiSender,
    W: TraceSink,
{
    let mut failure = LiveFailure::default();
    if let Err(error) = rack.advance_samples(1) {
        failure.push("sample advance", boxed(error.to_string()));
    }
    if let Err(error) = deliver_drained(rack, session, trace, DrainPurpose::Performance) {
        failure.push("sample output delivery", error);
    }
    if failure.is_empty() {
        Ok(())
    } else {
        Err(Box::new(failure))
    }
}

fn parse_pair(raw: &str) -> Result<(&str, &str), &'static str> {
    let mut parts = raw.split_whitespace();
    let module = parts.next().ok_or("usage: get MODULE PARAM")?;
    let parameter = parts.next().ok_or("usage: get MODULE PARAM")?;
    if parts.next().is_some() {
        return Err("usage: get MODULE PARAM");
    }
    Ok((module, parameter))
}

fn parse_set(raw: &str) -> Result<(&str, &str, &str), &'static str> {
    let (module, fields) = raw
        .split_once(char::is_whitespace)
        .ok_or("usage: set MODULE PARAM VALUE")?;
    let fields = fields.trim_start();
    let (parameter, value) = fields
        .split_once(char::is_whitespace)
        .ok_or("usage: set MODULE PARAM VALUE")?;
    let value = value.trim_start();
    if module.is_empty() || parameter.is_empty() || value.is_empty() {
        return Err("usage: set MODULE PARAM VALUE");
    }
    Ok((module, parameter, value))
}

type CableRoute<'a> = ((&'a str, &'a str), (&'a str, &'a str));

fn word(input: &str) -> Option<(&str, &str)> {
    let input = input.trim_start();
    if input.is_empty() {
        return None;
    }
    let end = input.find(char::is_whitespace).unwrap_or(input.len());
    Some((&input[..end], input[end..].trim_start()))
}

fn take_words(input: &str, count: usize) -> Result<(Vec<&str>, &str), &'static str> {
    let mut rest = input;
    let mut words = Vec::with_capacity(count);
    for _ in 0..count {
        let (part, tail) = word(rest).ok_or("not enough command arguments")?;
        words.push(part);
        rest = tail;
    }
    Ok((words, rest))
}

fn parse_patch(raw: &str) -> Result<(CableRoute<'_>, Option<oxurack::CableTransform>), String> {
    let (parts, tail) = take_words(raw, 4).map_err(str::to_owned)?;
    let transform = if tail.is_empty() {
        None
    } else {
        ron::from_str::<Option<oxurack::CableTransform>>(tail)
            .map_err(|error| format!("invalid RON cable transform: {error}"))?
    };
    Ok((((parts[0], parts[1]), (parts[2], parts[3])), transform))
}

fn parse_unpatch(raw: &str) -> Result<(CableRoute<'_>, usize), &'static str> {
    let (parts, tail) = take_words(raw, 5)?;
    if !tail.is_empty() {
        return Err(
            "usage: unpatch SOURCE_MODULE SOURCE_PORT TARGET_MODULE TARGET_PORT OCCURRENCE",
        );
    }
    let occurrence = parts[4]
        .parse::<usize>()
        .map_err(|_| "occurrence must be a nonnegative integer")?;
    Ok((((parts[0], parts[1]), (parts[2], parts[3])), occurrence))
}

fn handle_note<W: Write>(
    rack: &mut Oxurack,
    raw: &str,
    output: &mut W,
) -> Result<(), Box<dyn Error>> {
    let (operation, tail) = word(raw).ok_or("usage: note list|add|edit|delete|history")?;
    match operation {
        "list" if tail.is_empty() => {
            let notes = rack.notes()?;
            if notes.is_empty() {
                writeln!(output, "oxurack: no notes")?;
                return Ok(());
            }
            for note in &notes {
                if let Some(revision) = note.revisions.last() {
                    write_note_row(output, note.id.get(), revision)?;
                }
            }
            Ok(())
        }
        "history" => {
            let (id, extra) = note_id_tail(tail)?;
            if !extra.is_empty() {
                return Err(boxed("usage: note history ID"));
            }
            let history = rack.note_history(id)?;
            for revision in &history {
                write_note_row(output, id.get(), revision)?;
            }
            Ok(())
        }
        "add" => {
            let (text, author) = ron::from_str::<(String, Option<String>)>(tail)?;
            rack.execute_command(&CoreCommand::AddNote { text, author })?;
            writeln!(output, "oxurack: note added; use note list for ID")?;
            Ok(())
        }
        "edit" => {
            let (id, value) = note_id_tail(tail)?;
            let (text, author) = ron::from_str::<(String, Option<String>)>(value)?;
            rack.execute_command(&CoreCommand::EditNote { id, text, author })?;
            writeln!(output, "oxurack: note edited id={}", id.get())?;
            Ok(())
        }
        "delete" => {
            let (id, value) = note_id_tail(tail)?;
            let author = ron::from_str::<Option<String>>(value)?;
            rack.execute_command(&CoreCommand::DeleteNote { id, author })?;
            writeln!(output, "oxurack: note deleted id={}", id.get())?;
            Ok(())
        }
        _ => Err(boxed(
            "usage: note list | note add (TEXT, AUTHOR) | note edit ID (TEXT, AUTHOR) | note delete ID AUTHOR | note history ID",
        )),
    }
}

fn note_id_tail(raw: &str) -> Result<(oxurack::NoteId, &str), Box<dyn Error>> {
    let (id, tail) = word(raw).ok_or("note ID is required")?;
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(boxed("note ID must be decimal digits"));
    }
    let id = id
        .parse::<u64>()
        .map_err(|_| boxed("note ID exceeds u64"))?;
    if id == 0 {
        return Err(boxed("note ID must be nonzero"));
    }
    Ok((oxurack::NoteId(id), tail))
}

fn write_note_row<W: Write>(
    output: &mut W,
    id: u64,
    revision: &oxurack::NoteRevision,
) -> io::Result<()> {
    writeln!(
        output,
        "note id={id} revision={} deleted={} author={:?} text={:?}",
        revision.revision,
        revision.text.is_none(),
        revision.author,
        revision.text
    )
}

fn handle_label<W: Write>(
    rack: &mut Oxurack,
    raw: &str,
    output: &mut W,
) -> Result<(), Box<dyn Error>> {
    let (operation, mut tail) =
        word(raw).ok_or("usage: label get|set|clear TARGET FIELD [VALUE]")?;
    let (target_kind, next) = word(tail).ok_or("label target is required")?;
    tail = next;
    let (target, target_words) = match target_kind {
        "rack" => (oxurack::LabelTarget::Rack, 0),
        "module" => {
            let (name, next) = word(tail).ok_or("module target requires a name")?;
            tail = next;
            (oxurack::LabelTarget::Module(name.to_owned()), 1)
        }
        "cable" => {
            let (parts, next) = take_words(tail, 5).map_err(boxed)?;
            tail = next;
            let occurrence = parts[4].parse::<usize>()?;
            (
                oxurack::LabelTarget::Cable {
                    source: (parts[0].to_owned(), parts[1].to_owned()),
                    target: (parts[2].to_owned(), parts[3].to_owned()),
                    occurrence,
                },
                5,
            )
        }
        _ => {
            return Err(boxed(
                "target must be rack, module NAME, or cable SRC_MODULE SRC_PORT DST_MODULE DST_PORT OCCURRENCE",
            ));
        }
    };
    let _ = target_words;
    let (field, value_tail) = word(tail).ok_or("label field is required")?;
    let kind = match field {
        "display_name" => oxurack::LabelKind::DisplayName,
        "description" => oxurack::LabelKind::Description,
        "tags" => oxurack::LabelKind::Tags,
        "notes" => oxurack::LabelKind::Notes,
        _ => {
            return Err(boxed(
                "label field must be display_name, description, tags, or notes",
            ));
        }
    };
    match operation {
        "get" if value_tail.is_empty() => {
            writeln!(output, "{:?}", rack.label(&target, kind)?)?;
            Ok(())
        }
        "clear" if value_tail.is_empty() => {
            let value = match kind {
                oxurack::LabelKind::Tags => oxurack::LabelValue::Tags(Default::default()),
                oxurack::LabelKind::Notes => oxurack::LabelValue::Notes(Vec::new()),
                _ => oxurack::LabelValue::Text(String::new()),
            };
            rack.execute_command(&CoreCommand::SetLabel {
                target,
                kind,
                value,
            })?;
            writeln!(output, "oxurack: label cleared")?;
            Ok(())
        }
        "set" if !value_tail.is_empty() => {
            let value = match kind {
                oxurack::LabelKind::DisplayName | oxurack::LabelKind::Description => {
                    oxurack::LabelValue::Text(ron::from_str::<String>(value_tail)?)
                }
                oxurack::LabelKind::Tags => {
                    let mut tags = std::collections::BTreeSet::new();
                    for tag in ron::from_str::<Vec<String>>(value_tail)? {
                        tags.insert(oxurack::Tag::new(tag)?);
                    }
                    oxurack::LabelValue::Tags(tags)
                }
                oxurack::LabelKind::Notes => {
                    oxurack::LabelValue::Notes(ron::from_str::<Vec<String>>(value_tail)?)
                }
                _ => return Err(boxed("unsupported label field")),
            };
            rack.execute_command(&CoreCommand::SetLabel {
                target,
                kind,
                value,
            })?;
            writeln!(output, "oxurack: label updated")?;
            Ok(())
        }
        _ => Err(boxed("usage: label get|set|clear TARGET FIELD [RON_VALUE]")),
    }
}

fn set_live_parameter(
    rack: &mut Oxurack,
    module: &str,
    parameter: &str,
    raw: &str,
) -> Result<ParameterValue, Box<dyn Error>> {
    let current = rack.parameter(module, parameter)?;
    let value = match current {
        ParameterValue::Float(_) => {
            let value = raw.parse::<f32>()?;
            if !value.is_finite() {
                return Err(boxed("float value must be finite"));
            }
            ParameterValue::Float(value)
        }
        ParameterValue::Int(_) => ParameterValue::Int(raw.parse::<i64>()?),
        ParameterValue::Bool(_) => match raw {
            "true" => ParameterValue::Bool(true),
            "false" => ParameterValue::Bool(false),
            _ => return Err(boxed("boolean value must be true or false")),
        },
        ParameterValue::String(_) => {
            ParameterValue::String(if parameter == "waveform" && raw == "triangle" {
                "tri".to_owned()
            } else {
                raw.to_owned()
            })
        }
        ParameterValue::Scale(_) => {
            return Err(boxed(
                "Scale parameters are not editable in the terminal; edit the patch file",
            ));
        }
        _ => return Err(boxed("unsupported parameter type")),
    };
    rack.execute_command(&CoreCommand::SetParameter {
        module: module.to_owned(),
        param: parameter.to_owned(),
        value,
    })?;
    Ok(rack.parameter(module, parameter)?)
}

fn display_parameter(value: &ParameterValue) -> String {
    match value {
        ParameterValue::Float(value) => value.to_string(),
        ParameterValue::Int(value) => value.to_string(),
        ParameterValue::Bool(value) => value.to_string(),
        ParameterValue::String(value) => value.clone(),
        ParameterValue::Scale(value) => format!("Scale({value:?})"),
        _ => "unsupported".to_owned(),
    }
}

fn one_path(raw: &str) -> Result<PathBuf, &'static str> {
    if raw.is_empty() {
        return Err("usage: command PATH");
    }
    Ok(PathBuf::from(raw))
}

fn one_word(raw: &str) -> Option<&str> {
    let mut words = raw.split_whitespace();
    let word = words.next()?;
    words.next().is_none().then_some(word)
}

#[cfg(test)]
fn parse_find(raw: &str) -> Result<(oxurack::TagMatch, Vec<String>), &'static str> {
    let (mode, values) = word(raw).ok_or("usage: find any|all [RON_TAGS]")?;
    let mode = match mode {
        "any" => oxurack::TagMatch::Any,
        "all" => oxurack::TagMatch::All,
        _ => return Err("usage: find any|all [RON_TAGS]"),
    };
    let tags: Vec<String> =
        ron::from_str(values).map_err(|_| "find tags must be a RON string list")?;
    if tags.is_empty() {
        return Err("find requires a nonempty RON string list");
    }
    Ok((mode, tags))
}

fn parse_find_with_scope(
    raw: &str,
) -> Result<(oxurack::TagMatch, oxurack::TagScope, Vec<String>), &'static str> {
    let (first, tail) = word(raw).ok_or("usage: find [exact|subtree] any|all [RON_TAGS]")?;
    let (scope, rest) = match first {
        "exact" => (oxurack::TagScope::Exact, tail),
        "subtree" => (oxurack::TagScope::Subtree, tail),
        _ => (oxurack::TagScope::Exact, raw),
    };
    let (mode, values) = word(rest).ok_or("usage: find [exact|subtree] any|all [RON_TAGS]")?;
    let mode = match mode {
        "any" => oxurack::TagMatch::Any,
        "all" => oxurack::TagMatch::All,
        _ => return Err("usage: find [exact|subtree] any|all [RON_TAGS]"),
    };
    let tags: Vec<String> =
        ron::from_str(values).map_err(|_| "find tags must be a RON string list")?;
    if tags.is_empty() {
        return Err("find requires at least one tag");
    }
    Ok((mode, scope, tags))
}

fn parse_scope_select(raw: &str) -> Result<Vec<oxurack::ScopeSelector>, String> {
    let selectors: Vec<(String, String)> = ron::from_str(raw).map_err(|error| {
        format!("Scope selection must be a RON list of (module, port) pairs: {error}")
    })?;
    Ok(selectors
        .into_iter()
        .map(|(module, port)| oxurack::ScopeSelector::new(module, port))
        .collect())
}

fn reconfigure_scope<E: Write>(
    rack: &mut Oxurack,
    view: &mut SessionView,
    diagnostics: &mut E,
    reason: super::scope_live::ScopeBoundaryReason,
) -> io::Result<()> {
    let capacity = view.capacity.max(1);
    match rack.configure_scope(&view.selectors, capacity) {
        Ok(_) => {}
        Err(error) => {
            if invalid_selector(&error) {
                writeln!(
                    diagnostics,
                    "oxurack: load succeeded; invalid remembered Scope selector; falling back to MIDI-only capture: {error}"
                )?;
                view.selectors.clear();
                if let Err(fallback) = rack.configure_scope(&[], capacity) {
                    rack.disable_scope();
                    writeln!(
                        diagnostics,
                        "oxurack: load succeeded; capture unavailable: {fallback}"
                    )?;
                }
            } else {
                rack.disable_scope();
                writeln!(
                    diagnostics,
                    "oxurack: load succeeded; capture unavailable: {error}"
                )?;
            }
        }
    }
    advance_scope_boundary(rack, view, reason)
        .map_err(|error| io::Error::other(format!("Scope boundary update failed: {error:?}")))
}

fn invalid_selector(error: &oxurack::ScopeError) -> bool {
    matches!(
        error,
        oxurack::ScopeError::UnknownModule { .. }
            | oxurack::ScopeError::UnknownPort { .. }
            | oxurack::ScopeError::DuplicateSelector { .. }
            | oxurack::ScopeError::UnsupportedKind { .. }
    )
}

fn advance_scope_boundary(
    rack: &Oxurack,
    view: &mut SessionView,
    reason: super::scope_live::ScopeBoundaryReason,
) -> Result<(), Box<dyn Error>> {
    let epoch = view
        .scope_live
        .current_epoch()
        .checked_add(1)
        .ok_or_else(|| boxed("Scope context epoch exhausted"))?;
    let first_record = scope_capture_ordinal(rack)?;
    let update = view
        .scope_live
        .set_boundary(epoch, first_record, reason)
        .map_err(|error| boxed(format!("Scope revision failed: {error:?}")))?;
    view.pending_scope_fence = Some(update);
    Ok(())
}

fn scope_capture_ordinal(rack: &Oxurack) -> Result<u64, Box<dyn Error>> {
    let Some(capture) = rack.scope() else {
        return Ok(0);
    };
    let retained = u64::try_from(capture.records().count())
        .map_err(|_| boxed("Scope retained-record count exceeds u64"))?;
    capture
        .overwritten()
        .checked_add(retained)
        .ok_or_else(|| boxed("Scope private capture ordinal exhausted"))
}

fn save_scope(rack: &Oxurack, path: &Path) -> io::Result<()> {
    let capture = rack
        .scope()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Scope capture is disabled"))?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    capture.write_csv(&mut file)?;
    file.flush()
}

#[derive(Debug)]
struct MessageError(String);

impl fmt::Display for MessageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for MessageError {}

fn boxed(message: impl Into<String>) -> Box<dyn Error> {
    Box::new(MessageError(message.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::sync::atomic::AtomicU64;
    use std::sync::{Arc, Condvar, Mutex, mpsc};
    use std::thread;

    use oxurack::{ScopeSelector, SimulationDriver};
    use oxurack_core::{load_patch_from_file, save_patch_to_file};
    use oxurack_mod_clock::ClockModule;
    use oxurack_mod_lfo::LfoModule;
    use oxurack_mod_turingmachine::TuringMachineModule;

    static NEXT: AtomicU64 = AtomicU64::new(0);

    #[cfg(unix)]
    #[test]
    fn renderer_liveness_rejects_zero_ignores_stale_epochs_and_uses_exact_deadline() {
        let start = Instant::now();
        let mut liveness = RendererLiveness::new(start);
        assert!(!liveness.expired(start + RENDER_PROGRESS_LIMIT - Duration::from_millis(1)));
        assert!(liveness.expired(start + RENDER_PROGRESS_LIMIT));
        assert_eq!(
            liveness.observe(1, start + Duration::from_millis(500)),
            Ok(true)
        );
        assert!(!liveness.expired(start + Duration::from_millis(1999)));
        assert_eq!(
            liveness.observe(1, start + Duration::from_millis(1400)),
            Ok(false)
        );
        assert_eq!(
            liveness.observe(0, start + Duration::from_millis(1500)),
            Err("renderer progress epoch must be positive")
        );
        assert!(!liveness.expired(start + Duration::from_millis(1999)));
        assert!(liveness.expired(start + Duration::from_millis(2000)));
        assert_eq!(
            liveness.observe(4, start + Duration::from_millis(1999)),
            Ok(true)
        );
        assert!(!liveness.expired(start + Duration::from_millis(3498)));
        assert!(liveness.expired(start + Duration::from_millis(3499)));
    }

    #[cfg(unix)]
    #[test]
    fn stopping_accounts_exhausted_fetched_tail_once_before_credit_release() {
        use super::super::protocol::{
            ControlMessage, DataMessage, MAX_CONTROL_FRAME, MAX_DATA_FRAME,
        };

        let (mut supervisor, mut peer_data, mut peer_control, child_stdin) =
            super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        peer_data
            .set_read_timeout(Some(Duration::from_millis(20)))
            .unwrap();
        let frames = [
            DataMessage::Request {
                id: FrontendRequestId(1),
                line: "set tm_main inversion_probability 0.9".to_owned(),
            },
            DataMessage::InputRejected {
                id: FrontendRequestId(2),
                reason: "invalid utf-8".to_owned(),
            },
        ];
        for message in &frames {
            write_test_frame(&mut peer_data, message, MAX_DATA_FRAME).unwrap();
        }

        let mut budget = super::super::supervisor::UiTurnBudget::new();
        let fetched = supervisor.take_events_with_budget(2, &mut budget).unwrap();
        assert!(matches!(
            fetched.as_slice(),
            [
                ParentEvent::Request {
                    id: FrontendRequestId(1),
                    ..
                },
                ParentEvent::InputRejected {
                    id: FrontendRequestId(2),
                    ..
                }
            ]
        ));
        budget.exhaust_for_test();
        assert!(budget.exhausted());

        let mut pending = VecDeque::from(fetched);
        let mut credits = OutcomeCredits::default();
        let mut failure = LiveFailure::default();
        let mut published = BTreeMap::new();
        let mut watch_pending = false;
        let mut renderer = RendererLiveness::new(Instant::now());
        let mut stopping = false;
        let mut child_reported_fatal = false;
        let mut ordered_eof_pending = false;
        write_test_frame(
            &mut peer_control,
            &ControlMessage::Cancel {
                reason: "test urgent stop".to_owned(),
            },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        let mut stop_budget = super::super::supervisor::UiTurnBudget::new();
        service_control_events(
            &mut supervisor,
            &mut credits,
            &mut published,
            &mut watch_pending,
            &mut renderer,
            &mut failure,
            &mut stopping,
            &mut child_reported_fatal,
            &mut stop_budget,
            &mut ordered_eof_pending,
        );
        assert!(stopping, "the actual urgent control path must request stop");
        assert!(!child_reported_fatal);
        assert!(!ordered_eof_pending);

        let fixture = fast_midi_fixture();
        let rack = build_rack(&fixture, false);
        let parameter_before = rack.parameter("tm_main", "inversion_probability").unwrap();
        let samples_before = rack.sample_time().completed_samples();
        account_stopped_tail(
            stopping,
            &mut pending,
            &mut credits,
            &mut supervisor,
            &mut failure,
        );
        account_stopped_tail(
            stopping,
            &mut pending,
            &mut credits,
            &mut supervisor,
            &mut failure,
        );
        assert!(pending.is_empty());
        assert!(
            failure.is_empty(),
            "unexpected accounting failure: {failure}"
        );
        assert_eq!(
            credits.len(),
            2,
            "retained outcomes still hold both credits"
        );

        supervisor.pump_data().unwrap();
        let published = supervisor.take_published_ids();
        assert_eq!(published, vec![FrontendRequestId(1), FrontendRequestId(2)]);
        for id in &published {
            credits.mark_published(*id).unwrap();
        }
        let mut decoder = super::super::protocol::FrameDecoder::new(MAX_DATA_FRAME);
        let outcomes = read_test_frames::<DataMessage>(&mut peer_data, &mut decoder).unwrap();
        let protected: Vec<_> = outcomes
            .iter()
            .filter_map(|message| match message {
                DataMessage::Protected {
                    id,
                    status,
                    disposition,
                    ..
                } => Some((*id, *status, *disposition)),
                _ => None,
            })
            .collect();
        assert_eq!(
            protected,
            vec![
                (
                    FrontendRequestId(1),
                    ReplyStatus::CancelledBeforeExecution,
                    ExecutionDisposition::NotStarted,
                ),
                (
                    FrontendRequestId(2),
                    ReplyStatus::CancelledBeforeExecution,
                    ExecutionDisposition::NotStarted,
                ),
            ],
            "stop reports every fetched ID once, in order, without executing it"
        );
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            parameter_before,
            "stop accounting does not execute the fetched mutation"
        );
        assert_eq!(
            rack.sample_time().completed_samples(),
            samples_before,
            "stop accounting does not sample the rack"
        );
        assert_eq!(
            credits.len(),
            2,
            "publication alone does not release credit"
        );

        for id in &published {
            write_test_frame(
                &mut peer_control,
                &ControlMessage::PaintAck { id: *id },
                MAX_CONTROL_FRAME,
            )
            .unwrap();
        }
        let acknowledgements = supervisor.take_events(0).unwrap();
        assert_eq!(
            acknowledgements
                .iter()
                .filter_map(|event| match event {
                    ParentEvent::PaintAck(id) => Some(*id),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            published
        );
        for event in acknowledgements {
            if let ParentEvent::PaintAck(id) = event {
                assert!(credits.acknowledge(id).unwrap());
            }
        }
        assert_eq!(credits.len(), 0, "only valid ACKs release the credits");
        drop(child_stdin);
    }

    #[cfg(all(unix, debug_assertions))]
    #[test]
    fn real_peer_cancel_between_controller_events_stops_before_next_apply() {
        use super::super::protocol::{ControlMessage, MAX_CONTROL_FRAME};

        let (mut supervisor, _peer_data, mut peer_control, _child_stdin) =
            super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        let map = super::super::config::Mapping {
            channel: 1,
            cc: 0,
            module: "tm_main".into(),
            parameter: "inversion_probability".into(),
            value: super::super::config::Conversion::Float { min: 0.0, max: 1.0 },
        };
        let config = super::super::config::UserConfig {
            mappings: vec![map.clone()],
            ..Default::default()
        };
        let mut ingress = super::super::controller::fixture(std::slice::from_ref(&map));
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        ingress.receive_bytes_for_test(&[0xb0, 0, 0]);
        let fixture = fast_midi_fixture();
        let mut rack = build_rack(&fixture, false);
        let mut credits = OutcomeCredits::default();
        let mut published = BTreeMap::new();
        let mut watch_pending = false;
        let mut renderer = RendererLiveness::new(Instant::now());
        let mut failure = LiveFailure::default();
        let mut stopping = false;
        let mut child_reported_fatal = false;
        let mut ordered_eof_pending = false;
        let mut ui_budget = UiTurnBudget::new();
        let mut gates = 0;

        ingress.service_pending(&mut rack, &config, COMMANDS_PER_TURN, || {
            gates += 1;
            if gates == 3 {
                write_test_frame(
                    &mut peer_control,
                    &ControlMessage::Cancel {
                        reason: "cancel between CC events".into(),
                    },
                    MAX_CONTROL_FRAME,
                )
                .unwrap();
            }
            service_control_events(
                &mut supervisor,
                &mut credits,
                &mut published,
                &mut watch_pending,
                &mut renderer,
                &mut failure,
                &mut stopping,
                &mut child_reported_fatal,
                &mut ui_budget,
                &mut ordered_eof_pending,
            );
            fail_expired_service(&renderer, &published, &mut failure, &mut stopping);
            !stopping && !ui_budget.exhausted() && !ordered_eof_pending
        });

        assert!(
            stopping,
            "the real peer Cancel path must stop controller admission"
        );
        assert_eq!(gates, 3, "Cancel is observed before the second dequeue");
        assert!(failure.is_empty(), "unexpected shutdown failure: {failure}");
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(1.0),
            "only the first event is applied before Cancel"
        );
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 1);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 1);
        assert_eq!(rack.sample_time().completed_samples(), 0);
        ingress.close_and_retire();
        assert_eq!(ingress.retired.load(Ordering::Relaxed), 1);
    }

    #[cfg(all(unix, debug_assertions))]
    #[test]
    fn exhausted_ui_budget_and_expired_renderer_gate_controller_application() {
        let map = super::super::config::Mapping {
            channel: 1,
            cc: 0,
            module: "tm_main".into(),
            parameter: "inversion_probability".into(),
            value: super::super::config::Conversion::Float { min: 0.0, max: 1.0 },
        };
        let config = super::super::config::UserConfig {
            mappings: vec![map.clone()],
            ..Default::default()
        };
        let fixture = fast_midi_fixture();
        let mut rack = build_rack(&fixture, false);
        let initial = rack.parameter("tm_main", "inversion_probability").unwrap();

        let (mut supervisor, _peer_data, _peer_control, _child_stdin) =
            super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        let mut ingress = super::super::controller::fixture(std::slice::from_ref(&map));
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        let mut budget = UiTurnBudget::new();
        budget.exhaust_for_test();
        let mut credits = OutcomeCredits::default();
        let mut published = BTreeMap::new();
        let mut watch_pending = false;
        let mut renderer = RendererLiveness::new(Instant::now());
        let mut failure = LiveFailure::default();
        let mut stopping = false;
        let mut child_reported_fatal = false;
        let mut ordered_eof_pending = false;
        ingress.service_pending(&mut rack, &config, COMMANDS_PER_TURN, || {
            service_control_events(
                &mut supervisor,
                &mut credits,
                &mut published,
                &mut watch_pending,
                &mut renderer,
                &mut failure,
                &mut stopping,
                &mut child_reported_fatal,
                &mut budget,
                &mut ordered_eof_pending,
            );
            fail_expired_service(&renderer, &published, &mut failure, &mut stopping);
            !stopping && !budget.exhausted()
        });
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 0);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 1);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            initial
        );
        ingress.close_and_retire();

        let (mut supervisor, _peer_data, _peer_control, _child_stdin) =
            super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        let mut ingress = super::super::controller::fixture(std::slice::from_ref(&map));
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        let mut budget = UiTurnBudget::new();
        let mut credits = OutcomeCredits::default();
        let mut published = BTreeMap::new();
        let mut watch_pending = false;
        let mut renderer = RendererLiveness::new(
            Instant::now() - RENDER_PROGRESS_LIMIT - Duration::from_millis(1),
        );
        let mut failure = LiveFailure::default();
        let mut stopping = false;
        let mut child_reported_fatal = false;
        let mut ordered_eof_pending = false;
        ingress.service_pending(&mut rack, &config, COMMANDS_PER_TURN, || {
            service_control_events(
                &mut supervisor,
                &mut credits,
                &mut published,
                &mut watch_pending,
                &mut renderer,
                &mut failure,
                &mut stopping,
                &mut child_reported_fatal,
                &mut budget,
                &mut ordered_eof_pending,
            );
            fail_expired_service(&renderer, &published, &mut failure, &mut stopping);
            !stopping && !budget.exhausted()
        });
        assert!(stopping);
        assert!(failure.to_string().contains("renderer progress"));
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 0);
        assert_eq!(ingress.pending.load(Ordering::Acquire), 1);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            initial
        );
        ingress.close_and_retire();
    }

    #[cfg(unix)]
    #[test]
    fn ordered_eof_waits_for_three_request_fetched_tail_across_prepasses() {
        use super::super::protocol::{
            ControlMessage, MAX_CONTROL_FRAME, MAX_DATA_FRAME, encode_frame,
        };

        let (mut supervisor, mut peer_data, mut peer_control, child_stdin) =
            super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        for n in 1..=3 {
            let frame = encode_frame(
                &DataMessage::Request {
                    id: FrontendRequestId(n),
                    line: "status".to_owned(),
                },
                MAX_DATA_FRAME,
            )
            .unwrap();
            peer_data.write_all(&frame).unwrap();
        }
        let mut fetched = supervisor.take_events(3).unwrap();
        assert_eq!(fetched.len(), 3);
        let first = fetched.remove(0);
        assert!(matches!(
            first,
            ParentEvent::Request {
                id: FrontendRequestId(1),
                ..
            }
        ));

        let mut credits = OutcomeCredits::default();
        let mut published = BTreeMap::new();
        let mut watch = false;
        let mut renderer = RendererLiveness::new(Instant::now());
        let mut failure = LiveFailure::default();
        let mut stopping = false;
        let mut fatal = false;
        let mut budget = super::super::supervisor::UiTurnBudget::new();
        let mut eof_pending = false;

        let complete = |id,
                        supervisor: &mut super::super::supervisor::ChildSupervisor,
                        credits: &mut OutcomeCredits| {
            credits.admit_expected(FrontendRequestId(id)).unwrap();
            let outcome = DataMessage::Protected {
                id: FrontendRequestId(id),
                status: ReplyStatus::Ok,
                disposition: ExecutionDisposition::Completed,
                text: format!("request {id} completed"),
                scope_fence: None,
            };
            credits.retain(outcome.clone()).unwrap();
            supervisor.send_data(&outcome).unwrap();
        };
        complete(1, &mut supervisor, &mut credits);
        let eof = encode_frame(
            &ControlMessage::Cancel {
                reason: "frontend_eof".to_owned(),
            },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        peer_control.write_all(&eof).unwrap();
        service_control_events(
            &mut supervisor,
            &mut credits,
            &mut published,
            &mut watch,
            &mut renderer,
            &mut failure,
            &mut stopping,
            &mut fatal,
            &mut budget,
            &mut eof_pending,
        );
        assert!(
            !eof_pending,
            "the first control-only prepass must defer newly seen EOF"
        );
        assert!(!stopping, "the first control-only prepass must not stop");

        assert!(matches!(
            fetched.remove(0),
            ParentEvent::Request {
                id: FrontendRequestId(2),
                ..
            }
        ));
        complete(2, &mut supervisor, &mut credits);
        service_control_events(
            &mut supervisor,
            &mut credits,
            &mut published,
            &mut watch,
            &mut renderer,
            &mut failure,
            &mut stopping,
            &mut fatal,
            &mut budget,
            &mut eof_pending,
        );
        assert_eq!(fetched.len(), 1);
        assert!(eof_pending, "the second prepass should surface ordered EOF");
        assert!(
            !stopping,
            "ordered EOF stopped before fetched request 3: {failure}"
        );

        assert!(matches!(
            fetched.remove(0),
            ParentEvent::Request {
                id: FrontendRequestId(3),
                ..
            }
        ));
        complete(3, &mut supervisor, &mut credits);
        assert!(fetched.is_empty());
        stopping = eof_pending && fetched.is_empty();
        assert!(
            stopping,
            "EOF should stop only after the fetched batch is discharged"
        );
        drop(child_stdin);
    }

    fn patch_path(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources/patches")
            .join(name)
    }

    fn temp_path(suffix: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "oxurack-live-{}-{}-{suffix}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn build_rack(patch: &Path, scope: bool) -> Oxurack {
        let mut rack = Oxurack::new();
        rack.try_install::<ClockModule>().unwrap();
        rack.try_install::<LfoModule>().unwrap();
        rack.try_install::<TuringMachineModule>().unwrap();
        rack.try_install::<oxurack::MidiOutModule>().unwrap();
        rack.load_patch(patch).unwrap();
        rack.set_driver_mode(SimulationDriver::Manual);
        if scope {
            rack.configure_scope(&[ScopeSelector::new("lfo_main", "bipolar_out")], 4096)
                .unwrap();
        }
        rack
    }

    fn bounded_command(
        rack: &mut Oxurack,
        patch: &Path,
        line: &str,
        view: &mut SessionView,
    ) -> (Result<CommandResult, Box<dyn Error>>, BoundedReply) {
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut reply = BoundedReply::new();
        let result = handle_input_with_watch_typed(
            rack,
            Some(patch),
            Input::Line(line.to_owned()),
            &mut session,
            &mut trace,
            &mut reply,
            view,
        );
        (result, reply)
    }

    #[cfg(unix)]
    fn read_test_frames<T: for<'de> serde::Deserialize<'de>>(
        stream: &mut std::os::unix::net::UnixStream,
        decoder: &mut super::super::protocol::FrameDecoder,
    ) -> io::Result<Vec<T>> {
        let mut frames = Vec::new();
        let mut buffer = [0u8; 8192];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "peer closed")),
                Ok(count) => frames.extend(
                    decoder
                        .push(&buffer[..count])
                        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?,
                ),
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(frames)
    }

    #[cfg(unix)]
    fn write_test_frame<T: serde::Serialize>(
        stream: &mut std::os::unix::net::UnixStream,
        message: &T,
        maximum: usize,
    ) -> io::Result<()> {
        let frame = super::super::protocol::encode_frame(message, maximum)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        stream.write_all(&frame)
    }

    #[cfg(unix)]
    #[test]
    fn supervised_renderer_timeout_cleans_dirty_session_before_held_watch_and_paint_acks() {
        supervised_dirty_session_shutdown(false);
    }

    #[cfg(unix)]
    #[test]
    fn supervised_cancel_cleans_dirty_session_before_held_watch_and_paint_acks() {
        supervised_dirty_session_shutdown(true);
    }

    #[cfg(unix)]
    fn supervised_dirty_session_shutdown(cancel_after_acks: bool) {
        use super::super::protocol::{
            ControlMessage, DataMessage, MAX_CONTROL_FRAME, MAX_DATA_FRAME,
        };

        let fixture = fast_midi_fixture();
        let mut rack = build_rack(&fixture, false);
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&sent),
        });
        let mut session_ref = Some(&mut session);
        let mut trace = Vec::new();
        rack.start();
        for _ in 0..252 {
            tick_once(&mut rack, &mut session_ref, &mut trace).unwrap();
            if sent
                .lock()
                .unwrap()
                .iter()
                .any(|message| message[0] & 0xf0 == 0x90)
            {
                break;
            }
        }
        rack.stop();
        let before_cancel = sent.lock().unwrap().clone();
        let (note_status, note) = before_cancel
            .iter()
            .rev()
            .find(|message| message[0] & 0xf0 == 0x90)
            .map(|message| (message[0] & 0xf0, message[1]))
            .expect("fast MIDI fixture should leave one note active in the Session");
        assert_eq!(note_status, 0x90);
        assert!(
            !before_cancel
                .iter()
                .rev()
                .take_while(|message| message[1] == note)
                .any(|message| message[0] & 0xf0 == 0x80)
        );

        let (mut supervisor, mut peer_data, mut peer_control, child_stdin) =
            super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        peer_data
            .set_read_timeout(Some(Duration::from_millis(2)))
            .unwrap();
        peer_control
            .set_read_timeout(Some(Duration::from_millis(2)))
            .unwrap();
        let (stopped_tx, stopped_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let peer_alive = Arc::new(AtomicBool::new(false));
        let peer_alive_thread = Arc::clone(&peer_alive);
        let peer = thread::spawn(move || {
            let mut data_decoder = super::super::protocol::FrameDecoder::new(MAX_DATA_FRAME);
            let mut control_decoder = super::super::protocol::FrameDecoder::new(MAX_CONTROL_FRAME);
            let mut held_paints = Vec::new();
            let mut held_watches = 0usize;
            let mut requests_sent = false;
            let mut cancel_sent = false;
            let mut progress_epoch = 0u64;
            let mut last_progress = Instant::now();
            peer_alive_thread.store(true, Ordering::SeqCst);
            let deadline = Instant::now() + Duration::from_secs(8);
            loop {
                if Instant::now() >= deadline {
                    return Err("test peer timed out".to_owned());
                }
                match release_rx.try_recv() {
                    Ok(()) => {
                        let held_paint_count = held_paints.len();
                        let held_watch_count = held_watches;
                        for id in held_paints.drain(..) {
                            write_test_frame(
                                &mut peer_control,
                                &ControlMessage::PaintAck { id },
                                MAX_CONTROL_FRAME,
                            )
                            .map_err(|error| error.to_string())?;
                        }
                        for _ in 0..held_watches {
                            write_test_frame(
                                &mut peer_control,
                                &ControlMessage::WatchAck,
                                MAX_CONTROL_FRAME,
                            )
                            .map_err(|error| error.to_string())?;
                        }
                        peer_alive_thread.store(false, Ordering::SeqCst);
                        return Ok((held_paint_count, held_watch_count));
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                    Err(mpsc::TryRecvError::Disconnected) => {
                        return Err("renderer-timeout release channel disconnected".to_owned());
                    }
                }
                for message in read_test_frames::<DataMessage>(&mut peer_data, &mut data_decoder)
                    .map_err(|error| error.to_string())?
                {
                    match message {
                        DataMessage::Protected { id, .. } => {
                            held_paints.push(id);
                        }
                        DataMessage::WatchPage { .. } => {
                            held_watches += 1;
                        }
                        _ => {}
                    }
                }

                for message in
                    read_test_frames::<ControlMessage>(&mut peer_control, &mut control_decoder)
                        .map_err(|error| error.to_string())?
                {
                    match message {
                        ControlMessage::InitialCredits { .. } if !requests_sent => {
                            progress_epoch += 1;
                            write_test_frame(
                                &mut peer_control,
                                &ControlMessage::RenderProgress {
                                    epoch: progress_epoch,
                                },
                                MAX_CONTROL_FRAME,
                            )
                            .map_err(|error| error.to_string())?;
                            last_progress = Instant::now();
                            if !cancel_after_acks {
                                stopped_tx
                                    .send(last_progress)
                                    .map_err(|error| error.to_string())?;
                            }
                            write_test_frame(
                                &mut peer_data,
                                &DataMessage::Request {
                                    id: FrontendRequestId(1),
                                    line: "watch on".to_owned(),
                                },
                                MAX_DATA_FRAME,
                            )
                            .map_err(|error| error.to_string())?;
                            write_test_frame(
                                &mut peer_data,
                                &DataMessage::Request {
                                    id: FrontendRequestId(2),
                                    line: "set tm_main inversion_probability 0.5".to_owned(),
                                },
                                MAX_DATA_FRAME,
                            )
                            .map_err(|error| error.to_string())?;
                            requests_sent = true;
                        }
                        ControlMessage::Shutdown => {
                            return Ok((held_paints.len(), held_watches));
                        }
                        _ => {}
                    }
                }

                if cancel_after_acks {
                    if last_progress.elapsed() >= Duration::from_millis(100) {
                        progress_epoch += 1;
                        write_test_frame(
                            &mut peer_control,
                            &ControlMessage::RenderProgress {
                                epoch: progress_epoch,
                            },
                            MAX_CONTROL_FRAME,
                        )
                        .map_err(|error| error.to_string())?;
                        last_progress = Instant::now();
                    }
                    if !cancel_sent
                        && held_paints.iter().any(|id| id.0 == 1)
                        && held_paints.iter().any(|id| id.0 == 2)
                        && held_watches > 0
                    {
                        let cancel_at = Instant::now();
                        write_test_frame(
                            &mut peer_control,
                            &ControlMessage::Cancel {
                                reason: "test_parent_cancel".to_owned(),
                            },
                            MAX_CONTROL_FRAME,
                        )
                        .map_err(|error| error.to_string())?;
                        stopped_tx
                            .send(cancel_at)
                            .map_err(|error| error.to_string())?;
                        cancel_sent = true;
                    }
                }

                thread::sleep(Duration::from_millis(1));
            }
        });

        let cancellation = AtomicBool::new(false);
        let observed_sender = Arc::clone(&sent);
        let observer = thread::spawn(move || {
            let progress_stopped_at = stopped_rx.recv_timeout(Duration::from_secs(5)).ok();
            let mut peer_alive_at_cleanup = false;
            let timely_cleanup = progress_stopped_at.is_some_and(|stopped_at| {
                let cleanup_limit = if cancel_after_acks { 1_250 } else { 2_750 };
                let deadline = stopped_at + Duration::from_millis(cleanup_limit);
                loop {
                    let messages = observed_sender.lock().unwrap();
                    let note_off = messages
                        .iter()
                        .any(|message| message[0] & 0xf0 == 0x80 && message[1] == note);
                    let reset_pairs = messages.iter().filter(|message| message[1] == 123).count()
                        >= 2
                        && messages.iter().filter(|message| message[1] == 120).count() >= 2;
                    drop(messages);
                    if note_off && reset_pairs {
                        peer_alive_at_cleanup = peer_alive.load(Ordering::SeqCst);
                        break true;
                    }
                    if Instant::now() >= deadline {
                        break false;
                    }
                    thread::sleep(Duration::from_millis(2));
                }
            });
            if let Some(stopped_at) = progress_stopped_at {
                let release_at = stopped_at + Duration::from_millis(1_900);
                if Instant::now() < release_at {
                    thread::sleep(release_at - Instant::now());
                }
            }
            release_tx.send(()).unwrap();
            (timely_cleanup, peer_alive_at_cleanup)
        });
        let trace_witness = Arc::new(Mutex::new(None));
        let mut trace = OrderedShutdownTrace {
            child_stdin: Some(child_stdin),
            sent: Arc::clone(&sent),
            witness: Arc::clone(&trace_witness),
            delayed: false,
            force_calls: 0,
        };
        let result = run_supervised::<RecordingSender, _>(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            (Some(&mut session), &mut trace),
            "test startup",
            &cancellation,
            &mut supervisor,
            (None, None),
        );
        let (timely_cleanup, peer_alive_at_cleanup) = observer.join().unwrap();
        let peer_result = peer.join().unwrap();
        let before_repeat_finish = sent.lock().unwrap().clone();
        let repeated_finish_errors = session.finish().to_vec();
        let after_repeat_finish = sent.lock().unwrap().clone();
        let _ = std::fs::remove_file(fixture);

        assert!(peer_result.is_ok(), "test peer failed: {peer_result:?}");
        let (held_paints, held_watches) = peer_result.unwrap();
        assert!(
            held_paints >= 2,
            "peer did not retain both protected paint ACKs: {held_paints}"
        );
        assert!(held_watches > 0, "peer did not retain the watch ACK");
        assert!(
            result.is_err(),
            "stopped renderer or framed Cancel with a live peer and held ACK debt must fail bounded recovery"
        );
        let failure = result.unwrap_err().to_string();
        if cancel_after_acks {
            assert!(
                !failure.contains("renderer progress"),
                "periodic health should keep the Cancel case distinct: {failure}"
            );
        } else {
            assert!(failure.contains("renderer progress"));
        }
        assert!(
            repeated_finish_errors.is_empty(),
            "repeating Session::finish after owner cleanup must remain idempotent"
        );
        assert_eq!(
            after_repeat_finish, before_repeat_finish,
            "repeating Session::finish after run_supervised must emit no additional MIDI"
        );
        assert!(!rack.is_running());
        assert!(
            timely_cleanup,
            "rack and Session MIDI cleanup did not reach the sender within the bounded renderer-timeout cleanup window"
        );
        assert!(
            peer_alive_at_cleanup,
            "frontend peer was not alive when native cleanup occurred"
        );
        assert_eq!(
            trace.force_calls, 1,
            "trace finalization must precede editor force"
        );
        assert_eq!(
            *trace_witness.lock().unwrap(),
            Some((true, true)),
            "native cleanup must precede trace force while the editor child is alive"
        );
        assert!(supervisor.child_status().unwrap().is_some());
        assert!(supervisor.reap_summary().contains("forced_kill=true"));
    }

    #[test]
    fn typed_real_handler_results_separate_success_rejection_and_domain_error() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();

        let mut reply = Vec::new();
        let success = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("get clock_main bpm".into()),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(success.status, ReplyStatus::Ok);
        assert!(matches!(success.action, InputAction::Continue));
        assert!(
            String::from_utf8(reply)
                .unwrap()
                .contains("clock_main.bpm=120")
        );

        let mut reply = Vec::new();
        let syntax = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("not-a-command".into()),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(syntax.status, ReplyStatus::Rejected);

        let before = rack.parameter("clock_main", "bpm").unwrap();
        let mut reply = Vec::new();
        let domain = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("get absent bpm".into()),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(domain.status, ReplyStatus::Error);
        assert_eq!(rack.parameter("clock_main", "bpm").unwrap(), before);

        let mut reply = Vec::new();
        let invalid_note = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("note edit 0 (\"bad\", None)".into()),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(invalid_note.status, ReplyStatus::Rejected);

        let before_load_failure = rack.parameter("tm_main", "inversion_probability").unwrap();
        let missing_patch = temp_path("missing-patch.ron");
        let mut reply = Vec::new();
        let missing_load = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line(format!("load {}", missing_patch.display())),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(missing_load.status, ReplyStatus::Error);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            before_load_failure
        );

        let missing_parent = temp_path("missing-parent");
        let failed_save_path = missing_parent.join("cannot-save.ron");
        let mut reply = Vec::new();
        let failed_save = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line(format!("save {}", failed_save_path.display())),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(failed_save.status, ReplyStatus::Error);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            before_load_failure
        );
    }

    #[test]
    fn retained_frontend_capacity_wraps_real_handler_payloads_and_blocks_the_thirty_third_mutation()
    {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut credits = OutcomeCredits::default();
        let mut retained = Vec::new();

        for sequence in 1..=RETAINED_OUTCOMES as u64 {
            let id = FrontendRequestId(sequence);
            credits.admit_expected(id).unwrap();
            let mut reply = BoundedReply::new();
            let result = handle_input_with_watch_typed(
                &mut rack,
                Some(fixture.as_path()),
                Input::Line("get clock_main bpm".to_owned()),
                &mut session,
                &mut trace,
                &mut reply,
                &mut view,
            )
            .unwrap();
            assert_eq!(result.status, ReplyStatus::Ok);
            let outcome = DataMessage::Protected {
                id,
                status: result.status,
                disposition: ExecutionDisposition::Completed,
                text: reply.into_text(),
                scope_fence: None,
            };
            credits.retain(outcome.clone()).unwrap();
            credits.mark_published(id).unwrap();
            retained.push(outcome);
        }

        assert_eq!(credits.len(), RETAINED_OUTCOMES);
        assert_eq!(retained.len(), RETAINED_OUTCOMES);
        for (index, outcome) in retained.iter().enumerate() {
            assert!(
                matches!(outcome, DataMessage::Protected { id, status: ReplyStatus::Ok, disposition: ExecutionDisposition::Completed, text, .. } if id.0 == index as u64 + 1 && text.contains("clock_main.bpm=120"))
            );
        }
        let unchanged = rack.parameter("tm_main", "inversion_probability").unwrap();
        assert!(credits.admit_expected(FrontendRequestId(33)).is_err());
        assert_eq!(
            credits.next_id(),
            32,
            "a rejected thirty-third request must not advance the parent request ID"
        );
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            unchanged
        );

        assert!(credits.acknowledge(FrontendRequestId(1)).unwrap());
        assert!(
            !credits.acknowledge(FrontendRequestId(1)).unwrap(),
            "replaying ACK 1 must not release another credit"
        );
        assert!(credits.admit_expected(FrontendRequestId(33)).is_ok());
        assert!(
            credits.acknowledge(FrontendRequestId(33)).is_err(),
            "ACK before request 33 has a retained result is invalid"
        );

        let mut reply = BoundedReply::new();
        let changed = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("set tm_main inversion_probability 0.9".to_owned()),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(changed.status, ReplyStatus::Ok);
        let outcome = DataMessage::Protected {
            id: FrontendRequestId(33),
            status: changed.status,
            disposition: ExecutionDisposition::Completed,
            text: reply.into_text(),
            scope_fence: None,
        };
        assert!(
            matches!(&outcome, DataMessage::Protected { id: FrontendRequestId(33), status: ReplyStatus::Ok, disposition: ExecutionDisposition::Completed, text, .. } if text.contains("0.9"))
        );
        credits.retain(outcome).unwrap();
        credits.mark_published(FrontendRequestId(33)).unwrap();
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(0.9)
        );
        assert!(
            credits.acknowledge(FrontendRequestId(34)).is_err(),
            "a future ACK is a protocol failure"
        );
    }

    #[test]
    fn bounded_reply_writer_rejects_overflow_without_truncating_success() {
        let mut reply = BoundedReply::new();
        assert_eq!(
            reply.write(&vec![b'x'; MAX_REPLY_TEXT]).unwrap(),
            MAX_REPLY_TEXT
        );
        assert_eq!(reply.bytes.len(), MAX_REPLY_TEXT);
        let overflow = reply.write(b"x").unwrap_err();
        assert_eq!(overflow.kind(), io::ErrorKind::InvalidData);
        assert!(is_reply_too_large(&overflow));
        assert!(reply.bytes.is_empty());
    }

    #[test]
    fn typed_note_label_and_watch_presentations_fail_bounded_without_partial_success() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut note_ids = Vec::new();
        for index in 0..3 {
            let value = format!("note-{index}-{}", "x".repeat(6990));
            let line = format!("note add ({value:?}, None)");
            let (result, reply) = bounded_command(&mut rack, &fixture, &line, &mut view);
            assert_eq!(result.unwrap().status, ReplyStatus::Ok);
            assert!(reply.bytes.len() < MAX_REPLY_TEXT);
            note_ids.push(rack.notes().unwrap().last().unwrap().id);
        }
        let history_id = note_ids[0];
        for revision in 1..3 {
            let value = format!("revision-{revision}-{}", "y".repeat(6990));
            let line = format!("note edit {} ({value:?}, None)", history_id.get());
            let (result, _) = bounded_command(&mut rack, &fixture, &line, &mut view);
            assert_eq!(result.unwrap().status, ReplyStatus::Ok);
        }

        let (list_result, list_reply) =
            bounded_command(&mut rack, &fixture, "note list", &mut view);
        let list_error = match list_result {
            Err(error) => error,
            Ok(_) => panic!("oversized note list unexpectedly succeeded"),
        };
        assert!(is_reply_too_large(list_error.as_ref()));
        assert!(
            list_reply.bytes.is_empty(),
            "oversized list retained partial bytes"
        );
        let (history_result, history_reply) = bounded_command(
            &mut rack,
            &fixture,
            &format!("note history {}", history_id.get()),
            &mut view,
        );
        let history_error = match history_result {
            Err(error) => error,
            Ok(_) => panic!("oversized note history unexpectedly succeeded"),
        };
        assert!(is_reply_too_large(history_error.as_ref()));
        assert!(
            history_reply.bytes.is_empty(),
            "oversized history retained partial bytes"
        );
        let stored_history = rack.note_history(history_id).unwrap();
        assert_eq!(stored_history.len(), 3);
        assert_eq!(stored_history[0].text.as_deref().unwrap().len(), 6997);
        assert_eq!(stored_history[2].text.as_deref().unwrap().len(), 7001);
        assert_eq!(rack.notes().unwrap().len(), 3);

        let label_value = "z".repeat(MAX_REPLY_TEXT + 100);
        rack.execute_command(&CoreCommand::SetLabel {
            target: oxurack::LabelTarget::Rack,
            kind: oxurack::LabelKind::Description,
            value: oxurack::LabelValue::Text(label_value.clone()),
        })
        .unwrap();
        let (label_result, label_reply) =
            bounded_command(&mut rack, &fixture, "label get rack description", &mut view);
        let label_error = match label_result {
            Err(error) => error,
            Ok(_) => panic!("oversized label unexpectedly succeeded"),
        };
        assert!(is_reply_too_large(label_error.as_ref()));
        assert!(
            label_reply.bytes.is_empty(),
            "oversized label retained partial bytes"
        );
        assert_eq!(
            rack.label(&oxurack::LabelTarget::Rack, oxurack::LabelKind::Description)
                .unwrap(),
            Some(oxurack::LabelValue::Text(label_value))
        );

        let (watch_result, _) = bounded_command(&mut rack, &fixture, "watch on", &mut view);
        assert_eq!(watch_result.unwrap().status, ReplyStatus::Ok);
        let mut independent_cursor = rack.observe(oxurack::ObservationStart::Now).unwrap();
        for index in 0..20 {
            let value = format!("{index}-{}", "w".repeat(900));
            let line = format!("label set rack description {value:?}");
            let (result, _) = bounded_command(&mut rack, &fixture, &line, &mut view);
            assert_eq!(result.unwrap().status, ReplyStatus::Ok);
        }
        let watch_error = match take_watch_page(&rack, &mut view) {
            Err(error) => error,
            Ok(_) => panic!("oversized watch page unexpectedly succeeded"),
        };
        let too_large = watch_error
            .downcast_ref::<WatchPageTooLarge>()
            .expect("watch overflow returns a typed range error");
        assert!(too_large.through > too_large.from);
        let independent_page = rack
            .read_observations(&mut independent_cursor, NonZeroUsize::new(20).unwrap())
            .unwrap();
        assert_eq!(independent_page.records.len(), 20);
        assert_eq!(
            too_large.from,
            independent_page.records.first().unwrap().sequence.get()
        );
        assert_eq!(
            too_large.through,
            independent_page.records.last().unwrap().sequence.get() + 1
        );
        assert!(
            watch_error
                .to_string()
                .contains(&format!("[{},{})", too_large.from, too_large.through))
        );
        assert!(watch_error.to_string().contains("use watch off"));
    }

    #[test]
    fn owned_completion_snapshot_refreshes_after_module_removal() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let initial = completion_snapshot(&mut rack, 1);
        assert!(
            matches!(&initial, DataMessage::Snapshot { generation: 1, commands, modules, .. } if commands.contains(&"get".to_owned()) && modules.iter().any(|module| module.name == "tm_main" && module.parameters.contains(&"inversion_probability".to_owned())))
        );

        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut reply = Vec::new();
        let result = handle_input_with_watch_typed(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("remove midi_main".to_owned()),
            &mut session,
            &mut trace,
            &mut reply,
            &mut view,
        )
        .unwrap();
        assert_eq!(result.status, ReplyStatus::Ok);
        let refreshed = completion_snapshot(&mut rack, 2);
        assert!(
            matches!(refreshed, DataMessage::Snapshot { generation: 2, ref modules, .. } if !modules.iter().any(|module| module.name == "midi_main"))
        );
    }

    #[test]
    fn completion_snapshot_byte_budget_drops_whole_escaped_candidates() {
        let candidates = (0..64)
            .map(|index| format!("parameter{index}_{}", "x".repeat(240)))
            .collect::<Vec<_>>();
        let fitted = fit_snapshot_budget(DataMessage::Snapshot {
            generation: 7,
            commands: vec!["get".to_owned()],
            modules: vec![ModuleRow {
                name: "module".to_owned(),
                kind: "clock".to_owned(),
                parameters: candidates.clone(),
                inputs: Vec::new(),
                outputs: Vec::new(),
                scope_ports: Vec::new(),
            }],
            cables: Vec::new(),
            notes: Vec::new(),
            truncated: false,
        });
        let DataMessage::Snapshot {
            modules, truncated, ..
        } = fitted
        else {
            panic!("snapshot type changed")
        };
        assert!(
            truncated,
            "dropping candidates must be visible to completion users"
        );
        assert_eq!(modules.len(), 1);
        let parameters = &modules[0].parameters;
        assert!(!parameters.is_empty());
        assert!(parameters.len() < candidates.len());
        assert!(
            parameters
                .iter()
                .all(|parameter| candidates.contains(parameter))
        );
        assert!(
            serde_json::to_vec(&DataMessage::Snapshot {
                generation: 7,
                commands: vec!["get".to_owned()],
                modules,
                cables: Vec::new(),
                notes: Vec::new(),
                truncated,
            })
            .unwrap()
            .len()
                <= MAX_REPLY_TEXT
        );
    }

    #[cfg(unix)]
    #[test]
    fn completion_routes_never_reference_omitted_modules() {
        let modules = vec![ModuleRow {
            name: "clock_main".to_owned(),
            kind: "clock".to_owned(),
            parameters: Vec::new(),
            inputs: Vec::new(),
            outputs: vec!["pulse".to_owned()],
            scope_ports: Vec::new(),
        }];
        let route = CableRow {
            source_module: "clock_main".to_owned(),
            source_port: "pulse".to_owned(),
            target_module: "omitted_module".to_owned(),
            target_port: "clock".to_owned(),
            occurrence: 0,
        };
        assert!(!route_modules_present(&route, &modules));
    }

    #[cfg(unix)]
    #[test]
    fn owned_completion_snapshot_refreshes_live_routes_notes_and_lifecycle() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut reply = Vec::new();
        let initial = completion_snapshot(&mut rack, 1);
        let DataMessage::Snapshot {
            modules,
            cables,
            notes,
            ..
        } = initial
        else {
            panic!("snapshot type changed")
        };
        assert_eq!(modules.len(), 4);
        assert!(
            modules
                .iter()
                .any(|m| m.name == "clock_main" && m.kind == "clock" && m.outputs == ["pulse"])
        );
        assert!(modules.iter().any(|m| m.name == "lfo_main"
            && m.inputs.contains(&"freq_in".to_owned())
            && m.outputs.contains(&"bipolar_out".to_owned())
            && m.scope_ports.contains(&"bipolar_out".to_owned())));
        assert!(modules.iter().any(|m| m.name == "tm_main"
            && m.inputs.contains(&"clock".to_owned())
            && m.outputs.contains(&"gate".to_owned())
            && m.scope_ports.contains(&"gate".to_owned())));
        assert!(modules.iter().any(|m| m.name == "midi_main"
            && m.inputs.contains(&"noise_cc".to_owned())
            && m.scope_ports.contains(&"noise_cc".to_owned())));
        assert!(cables.iter().any(|c| c.source_module == "clock_main"
            && c.source_port == "pulse"
            && c.target_module == "tm_main"
            && c.target_port == "clock"
            && c.occurrence == 0));
        assert!(notes.is_empty());

        macro_rules! command {
            ($line:expr) => {
                handle_input_with_watch_typed(
                    &mut rack,
                    Some(fixture.as_path()),
                    Input::Line($line.to_owned()),
                    &mut session,
                    &mut trace,
                    &mut reply,
                    &mut view,
                )
                .unwrap()
            };
        }
        assert_eq!(
            command!("unpatch clock_main pulse tm_main clock 0").status,
            ReplyStatus::Ok
        );
        let DataMessage::Snapshot { cables, .. } = completion_snapshot(&mut rack, 2) else {
            panic!("snapshot type changed")
        };
        assert!(
            !cables
                .iter()
                .any(|c| c.source_module == "clock_main" && c.target_module == "tm_main")
        );
        assert_eq!(
            command!("patch clock_main pulse tm_main clock").status,
            ReplyStatus::Ok
        );
        let DataMessage::Snapshot { cables, .. } = completion_snapshot(&mut rack, 3) else {
            panic!("snapshot type changed")
        };
        assert!(cables.iter().any(|c| c.source_module == "clock_main"
            && c.target_module == "tm_main"
            && c.occurrence == 0));

        assert_eq!(
            command!("note add (\"first\", None)").status,
            ReplyStatus::Ok
        );
        let DataMessage::Snapshot { notes, .. } = completion_snapshot(&mut rack, 4) else {
            panic!("snapshot type changed")
        };
        assert_eq!(
            notes,
            vec![NoteRow {
                id: 1,
                active: true
            }]
        );
        assert_eq!(command!("note delete 1 None").status, ReplyStatus::Ok);
        assert_eq!(
            command!("note add (\"second\", None)").status,
            ReplyStatus::Ok
        );
        let DataMessage::Snapshot { notes, .. } = completion_snapshot(&mut rack, 5) else {
            panic!("snapshot type changed")
        };
        assert_eq!(
            notes,
            vec![
                NoteRow {
                    id: 1,
                    active: false
                },
                NoteRow {
                    id: 2,
                    active: true
                }
            ]
        );

        assert_eq!(
            command!("label set module tm_main display_name \"Machine\"").status,
            ReplyStatus::Ok
        );
        let DataMessage::Snapshot {
            generation,
            modules,
            ..
        } = completion_snapshot(&mut rack, 6)
        else {
            panic!("snapshot type changed")
        };
        assert_eq!(generation, 6);
        assert!(modules.iter().any(|m| m.name == "tm_main"));

        assert_eq!(command!("unload").status, ReplyStatus::Ok);
        let DataMessage::Snapshot {
            modules,
            cables,
            notes,
            ..
        } = completion_snapshot(&mut rack, 7)
        else {
            panic!("snapshot type changed")
        };
        assert!(modules.is_empty() && cables.is_empty() && notes.is_empty());
        assert_eq!(
            command!(format!("load {}", fixture.display())).status,
            ReplyStatus::Ok
        );
        assert_eq!(command!("restart").status, ReplyStatus::Ok);
        let DataMessage::Snapshot {
            generation,
            modules,
            cables,
            ..
        } = completion_snapshot(&mut rack, 9)
        else {
            panic!("snapshot type changed")
        };
        assert_eq!(generation, 9);
        assert!(modules.iter().any(|m| m.name == "tm_main"));
        assert!(
            cables
                .iter()
                .any(|c| c.source_module == "clock_main" && c.target_module == "tm_main")
        );
    }

    fn fast_midi_fixture() -> PathBuf {
        let source = patch_path("turing-machine-midi.ron");
        let mut patch = load_patch_from_file(&source).unwrap();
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
        let path = temp_path("fast-midi.ron");
        save_patch_to_file(&patch, &path).unwrap();
        path
    }

    fn command(rack: &mut Oxurack, patch: &Path, line: &str, diagnostic: &mut Vec<u8>) {
        let mut no_session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let action = handle_input(
            rack,
            Some(patch),
            Input::Line(line.to_owned()),
            &mut no_session,
            &mut trace,
            diagnostic,
        )
        .unwrap();
        assert!(matches!(
            action,
            InputAction::Continue | InputAction::Started
        ));
    }

    fn take_sample(rack: &mut Oxurack) -> Vec<(u64, [u8; 3])> {
        rack.advance_samples(1).unwrap();
        rack.drain_midi()
            .map(|event| (event.sample, event.message.to_bytes()))
            .collect()
    }

    fn trace_rows(bytes: &[u8]) -> Vec<(u64, [u8; 3])> {
        String::from_utf8(bytes.to_vec())
            .unwrap()
            .lines()
            .map(|line| {
                let (sample, message) = line.split_once('|').unwrap();
                let mut bytes = message
                    .split_whitespace()
                    .map(|byte| u8::from_str_radix(byte, 16).unwrap());
                (
                    sample.parse().unwrap(),
                    [
                        bytes.next().unwrap(),
                        bytes.next().unwrap(),
                        bytes.next().unwrap(),
                    ],
                )
            })
            .collect()
    }

    fn direct_sample_with_scope(rack: &mut Oxurack) -> Vec<(u64, [u8; 3])> {
        rack.advance_samples(1).unwrap();
        let events: Vec<_> = rack.drain_midi().collect();
        for event in &events {
            rack.record_scope_midi(*event, MidiDelivery::Generated);
        }
        events
            .into_iter()
            .map(|event| (event.sample, event.message.to_bytes()))
            .collect()
    }

    struct RecordingSender {
        sent: Arc<std::sync::Mutex<Vec<[u8; 3]>>>,
    }

    impl Default for RecordingSender {
        fn default() -> Self {
            Self {
                sent: Arc::new(std::sync::Mutex::new(Vec::new())),
            }
        }
    }

    impl playback::MidiSender for RecordingSender {
        fn send(&mut self, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
            self.sent
                .lock()
                .map_err(|error| boxed(error.to_string()))?
                .push([bytes[0], bytes[1], bytes[2]]);
            Ok(())
        }
    }

    struct FailingRecordingSender {
        sent: Arc<Mutex<Vec<[u8; 3]>>>,
        attempted: Arc<Mutex<Vec<[u8; 3]>>>,
        attempts: usize,
        fail_at: usize,
    }

    impl playback::MidiSender for FailingRecordingSender {
        fn send(&mut self, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
            self.attempts += 1;
            self.attempted
                .lock()
                .map_err(|error| boxed(error.to_string()))?
                .push([bytes[0], bytes[1], bytes[2]]);
            if self.attempts == self.fail_at {
                return Err(boxed("injected native send failure"));
            }
            self.sent
                .lock()
                .map_err(|error| boxed(error.to_string()))?
                .push([bytes[0], bytes[1], bytes[2]]);
            Ok(())
        }
    }

    #[derive(Default)]
    struct RecordingTrace {
        capacity: usize,
        reserved: usize,
        fail_admission: bool,
        fail_flush: bool,
        rows: Vec<MidiOutputEvent>,
        generated: usize,
        native_attempted: usize,
        native_succeeded: usize,
        native_unsent: usize,
        omitted: usize,
        high_water: usize,
    }

    struct OrderedShutdownTrace {
        child_stdin: Option<std::process::ChildStdin>,
        sent: Arc<Mutex<Vec<[u8; 3]>>>,
        witness: Arc<Mutex<Option<(bool, bool)>>>,
        delayed: bool,
        force_calls: usize,
    }

    impl TraceSink for OrderedShutdownTrace {
        fn reserve_batch(&mut self, _count: usize) -> Result<(), Box<dyn Error>> {
            Ok(())
        }

        fn commit_reserved(&mut self, _event: MidiOutputEvent) -> Result<(), Box<dyn Error>> {
            Ok(())
        }

        fn release_unused(&mut self) {}

        fn flush_batch(&mut self) -> Result<(), Box<dyn Error>> {
            if !self.delayed {
                self.delayed = true;
                thread::sleep(Duration::from_millis(200));
            }
            Ok(())
        }

        fn is_drained(&self) -> bool {
            false
        }

        fn force_reap(&mut self) -> Result<(), Box<dyn Error>> {
            self.force_calls += 1;
            let messages = self.sent.lock().unwrap();
            let cleanup_preceded_trace = messages.iter().any(|message| message[0] & 0xf0 == 0x80)
                && messages.iter().filter(|message| message[1] == 123).count() >= 2
                && messages.iter().filter(|message| message[1] == 120).count() >= 2;
            drop(messages);
            let child_alive = self
                .child_stdin
                .as_mut()
                .is_some_and(|stdin| stdin.write_all(b"x").is_ok());
            *self.witness.lock().unwrap() = Some((cleanup_preceded_trace, child_alive));
            Err(boxed("intentional trace force/reap ordering witness"))
        }

        fn status(&self) -> String {
            "ordering test trace remains unACKed".to_owned()
        }
    }

    impl TraceSink for RecordingTrace {
        fn reserve_batch(&mut self, count: usize) -> Result<(), Box<dyn Error>> {
            if self.fail_admission || self.rows.len().saturating_add(count) > self.capacity {
                return Err(boxed("injected/full trace admission"));
            }
            self.reserved = count;
            self.high_water = self.high_water.max(self.rows.len() + self.reserved);
            Ok(())
        }

        fn commit_reserved(&mut self, event: MidiOutputEvent) -> Result<(), Box<dyn Error>> {
            if self.reserved == 0 {
                return Err(boxed("test trace commit without reservation"));
            }
            self.reserved -= 1;
            self.rows.push(event);
            Ok(())
        }

        fn release_unused(&mut self) {
            self.reserved = 0;
        }

        fn flush_batch(&mut self) -> Result<(), Box<dyn Error>> {
            if self.fail_flush {
                Err(boxed("injected trace flush failure"))
            } else {
                Ok(())
            }
        }

        fn record_generated(&mut self, count: usize) {
            self.generated += count;
        }

        fn record_native_attempt(&mut self) {
            self.native_attempted += 1;
        }

        fn record_native_success(&mut self) {
            self.native_succeeded += 1;
        }

        fn record_native_unsent(&mut self, count: usize) {
            self.native_unsent += count;
        }

        fn record_trace_omitted(&mut self, count: usize) {
            self.omitted += count;
        }

        fn status(&self) -> String {
            format!("rows={} reserved={}", self.rows.len(), self.reserved)
        }
    }

    fn pending_midi_events(rack: &mut Oxurack, count: usize) -> Vec<MidiOutputEvent> {
        rack.start();
        let mut events = Vec::new();
        for _ in 0..2_000 {
            rack.advance_samples(1).unwrap();
            events.extend(rack.drain_midi());
            if events.len() >= count {
                events.truncate(count);
                return events;
            }
        }
        panic!("fixture did not produce {count} MIDI events");
    }

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("injected trace write failure"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("injected trace flush failure"))
        }
    }

    #[derive(Default)]
    struct FailOnceWriter {
        failed: bool,
        later_bytes: Vec<u8>,
    }

    struct TraceSignalWriter {
        bytes: Vec<u8>,
        seen: Arc<std::sync::atomic::AtomicBool>,
    }

    impl Write for TraceSignalWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(buffer);
            self.seen.store(true, Ordering::SeqCst);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct FailWatchAfterTrace {
        trace_seen: Arc<std::sync::atomic::AtomicBool>,
        bytes: Vec<u8>,
    }

    impl Write for FailWatchAfterTrace {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            if self.trace_seen.load(Ordering::SeqCst) && buffer.starts_with(b"seq=") {
                return Err(io::Error::other("injected watch writer failure"));
            }
            self.bytes.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Write for FailOnceWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            if !self.failed {
                self.failed = true;
                return Err(io::Error::other("injected first trace write failure"));
            }
            self.later_bytes.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct FailingSender(Arc<std::sync::atomic::AtomicUsize>);

    impl playback::MidiSender for FailingSender {
        fn send(&mut self, _bytes: &[u8]) -> Result<(), Box<dyn Error>> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Err(boxed("injected MIDI send failure"))
        }
    }

    #[derive(Clone, Default)]
    struct TickCounter(Arc<(Mutex<usize>, Condvar)>);

    impl TickCounter {
        fn count(&self) -> usize {
            *self.0.0.lock().unwrap()
        }

        fn wait_for(&self, target: usize) {
            let (count, changed) = &*self.0;
            let mut count = count.lock().unwrap();
            while *count < target {
                count = changed.wait(count).unwrap();
            }
        }
    }

    impl Write for TickCounter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            let (count, changed) = &*self.0;
            *count
                .lock()
                .map_err(|error| io::Error::other(error.to_string()))? += 1;
            changed.notify_all();
            Ok(())
        }
    }

    #[derive(Clone)]
    struct FakeClock(Arc<Mutex<Instant>>);

    impl FakeClock {
        fn now(&self) -> Instant {
            *self.0.lock().unwrap()
        }

        fn advance(&self, duration: Duration) {
            let mut now = self.0.lock().unwrap();
            *now += duration;
        }
    }

    struct AdvancingWriter {
        clock: FakeClock,
        step: Duration,
    }

    impl Write for AdvancingWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.clock.advance(self.step);
            Ok(())
        }
    }

    struct AdvancingBuffer {
        clock: FakeClock,
        step: Duration,
        bytes: Vec<u8>,
    }

    impl Write for AdvancingBuffer {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.clock.advance(self.step);
            Ok(())
        }
    }

    #[test]
    fn command_grammars_preserve_string_tail_and_reject_extras() {
        assert_eq!(parse_pair("clock_main bpm").unwrap(), ("clock_main", "bpm"));
        assert!(parse_pair("clock_main bpm extra").is_err());
        assert_eq!(
            parse_set("lfo_main waveform triangle").unwrap(),
            ("lfo_main", "waveform", "triangle")
        );
        assert_eq!(
            parse_set("lfo_main label saw wave").unwrap(),
            ("lfo_main", "label", "saw wave")
        );
        assert!(parse_set("lfo_main waveform").is_err());
    }

    #[test]
    fn structured_command_tails_use_complete_ron_values() {
        let (_, transform) = parse_patch(
            "lfo_main bipolar_out tm_main write_modulation Some(Affine(factor: 0.25, offset: 0.0))",
        )
        .unwrap();
        assert_eq!(
            transform,
            Some(oxurack::CableTransform::Affine {
                factor: 0.25,
                offset: 0.0
            })
        );
        assert!(parse_patch(
            "lfo_main bipolar_out tm_main write_modulation Some(Affine(factor: 0.25, offset: 0.0)) extra"
        )
        .is_err());
        assert_eq!(
            parse_find("all [\"demo\", \"session\", \"demo\"]").unwrap(),
            (
                oxurack::TagMatch::All,
                vec!["demo".to_owned(), "session".to_owned(), "demo".to_owned()]
            )
        );
        let selectors = parse_scope_select("[(\"lfo_main\", \"bipolar_out\")]").unwrap();
        assert_eq!(selectors[0].module, "lfo_main");
        assert_eq!(selectors[0].port, "bipolar_out");
        assert!(parse_scope_select("[(\"lfo_main\", \"bipolar_out\")] junk").is_err());
    }

    #[test]
    fn note_grammar_uses_nonzero_decimal_ids_and_complete_ron_values() {
        let (id, tail) = note_id_tail("12 (\"two lines\\ntext\", Some(\"Duncan\"))").unwrap();
        assert_eq!(id.get(), 12);
        let parsed: (String, Option<String>) = ron::from_str(tail).unwrap();
        assert_eq!(
            parsed,
            ("two lines\ntext".to_owned(), Some("Duncan".to_owned()))
        );
        assert!(note_id_tail("0 None").is_err());
        assert!(note_id_tail("18446744073709551616 None").is_err());
        assert!(ron::from_str::<Option<String>>(note_id_tail("1 None extra").unwrap().1).is_err());
        assert!(ron::from_str::<(String, Option<String>)>("(\"x\", Some(\" \")) extra").is_err());
    }

    #[test]
    fn public_note_handler_recovers_from_bad_lines_and_records_only_success() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        rack.set_label(
            &oxurack::LabelTarget::Rack,
            oxurack::LabelKind::Notes,
            oxurack::LabelValue::Notes(vec!["legacy".into()]),
        )
        .unwrap();
        let before = rack.snapshot_patch().unwrap();
        let before_sample = rack.sample_time();
        let mut cursor = rack.observe(oxurack::ObservationStart::Now).unwrap();
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut diagnostics = Vec::new();
        let mut trace = Vec::new();

        for line in [
            "note edit 0 (\"x\", None)",
            "note edit 18446744073709551616 (\"x\", None)",
            "note add (\"bad\", Some(\" \"))",
            "note add (\"new\", None) extra",
            "note delete 1 None extra",
            "note list extra",
            "note edit 99 (\"x\", None)",
        ] {
            assert!(matches!(
                handle_input_with_watch(
                    &mut rack,
                    Some(fixture.as_path()),
                    Input::Line(line.into()),
                    &mut session,
                    &mut trace,
                    &mut diagnostics,
                    &mut view,
                )
                .unwrap(),
                InputAction::Continue
            ));
            assert_eq!(rack.snapshot_patch().unwrap(), before, "{line}");
            assert_eq!(rack.sample_time(), before_sample, "{line}");
            let page = rack
                .read_observations(&mut cursor, NonZeroUsize::new(8).unwrap())
                .unwrap();
            assert!(page.records.is_empty(), "{line}: {page:?}");
        }

        assert!(matches!(
            handle_input_with_watch(
                &mut rack,
                Some(fixture.as_path()),
                Input::Line("note add (\"\", None)".into()),
                &mut session,
                &mut trace,
                &mut diagnostics,
                &mut view,
            )
            .unwrap(),
            InputAction::Continue
        ));
        let added = rack.notes().unwrap();
        assert_eq!(added.last().unwrap().id, oxurack::NoteId(2));
        assert_eq!(added.last().unwrap().revisions[0].text.as_deref(), Some(""));
        let success = rack
            .read_observations(&mut cursor, NonZeroUsize::new(8).unwrap())
            .unwrap();
        assert_eq!(success.records.len(), 2);
        assert!(matches!(
            &success.records[0].change,
            oxurack::ObservationChange::Core(oxurack_core::OwnedChange::NoteCreated {
                id: oxurack::NoteId(2),
                source: oxurack::ChangeSource::Command,
                ..
            })
        ));
        assert!(matches!(
            &success.records[1].change,
            oxurack::ObservationChange::Core(oxurack_core::OwnedChange::LabelChanged {
                kind: oxurack::LabelKind::Notes,
                source: oxurack::ChangeSource::Command,
                ..
            })
        ));
        assert!(success.records[1].last_in_batch);

        for line in ["note list", "note history 2", "status"] {
            assert!(matches!(
                handle_input_with_watch(
                    &mut rack,
                    Some(fixture.as_path()),
                    Input::Line(line.into()),
                    &mut session,
                    &mut trace,
                    &mut diagnostics,
                    &mut view,
                )
                .unwrap(),
                InputAction::Continue
            ));
        }
        let after_reads = rack
            .read_observations(&mut cursor, NonZeroUsize::new(8).unwrap())
            .unwrap();
        assert!(after_reads.records.is_empty());
        assert!(trace.is_empty());
        let diagnostics = String::from_utf8(diagnostics).unwrap();
        assert_eq!(diagnostics.matches("oxurack: note failed:").count(), 7);
        assert!(diagnostics.contains("author must contain a non-whitespace character"));
        assert!(
            diagnostics.contains("note id=2 revision=1 deleted=false author=None text=Some(\"\")")
        );
        assert!(diagnostics.contains("version=1.1"));
        assert!(diagnostics.lines().all(|line| !line.contains('\r')));
    }

    #[test]
    fn malformed_ron_is_recoverable_and_leaves_live_metadata_unchanged() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let before = rack.snapshot_patch().unwrap();
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut diagnostics = Vec::new();
        let mut trace = Vec::new();
        let bad = handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("label set rack description \"unterminated".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut view,
        )
        .unwrap();
        let next = handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("status".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut view,
        )
        .unwrap();
        assert!(matches!(bad, InputAction::Continue));
        assert!(matches!(next, InputAction::Continue));
        assert_eq!(rack.snapshot_patch().unwrap(), before);
        assert!(
            String::from_utf8(diagnostics)
                .unwrap()
                .contains("label failed")
        );
    }

    #[test]
    fn session_view_keeps_scope_capacity_and_selection_across_unload_reload() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let other =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/session-observation.ron");
        let mut rack = build_rack(&fixture, true);
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut diagnostics = Vec::new();
        let load_other = format!("load {}", other.display());
        for line in ["unload", load_other.as_str()] {
            handle_input_with_watch(
                &mut rack,
                Some(fixture.as_path()),
                Input::Line(line.to_owned()),
                &mut session,
                &mut trace,
                &mut diagnostics,
                &mut view,
            )
            .unwrap();
        }
        assert_eq!(rack.scope().unwrap().capacity(), 4096);
        assert!(rack.scope().unwrap().selectors().is_empty());
        assert!(
            String::from_utf8(diagnostics.clone())
                .unwrap()
                .contains("falling back to MIDI-only")
        );
        assert_eq!(view.origin, Some(PatchOrigin::File(other.clone())));

        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("scope-select [(\"a_lfo\", \"bipolar_out\")]".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut view,
        )
        .unwrap();
        let retained_scope = rack.scope().unwrap().records().copied().collect::<Vec<_>>();
        let retained_selectors = view.selectors.clone();
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("scope-select [(\"missing\", \"out\")]".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut view,
        )
        .unwrap();
        assert_eq!(view.selectors, retained_selectors);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            retained_scope
        );
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("unload".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut view,
        )
        .unwrap();
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line(format!("load {}", other.display())),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut view,
        )
        .unwrap();
        assert_eq!(rack.scope().unwrap().capacity(), 4096);
        assert_eq!(rack.scope().unwrap().selectors()[0].module, "a_lfo");
        assert_eq!(view.origin, Some(PatchOrigin::File(other)));
    }

    #[test]
    fn empty_session_keeps_scope_preferences_until_first_successful_load() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let selectors = vec![ScopeSelector::new("lfo_main", "bipolar_out")];
        let mut rack = Oxurack::new();
        rack.try_install::<ClockModule>().unwrap();
        rack.try_install::<LfoModule>().unwrap();
        rack.try_install::<TuringMachineModule>().unwrap();
        rack.try_install::<oxurack::MidiOutModule>().unwrap();
        rack.set_driver_mode(SimulationDriver::Manual);

        let mut view =
            SessionView::from_rack_with_preferences(&mut rack, None, Some((selectors.clone(), 64)));
        assert!(!rack.has_patch());
        assert_eq!(view.origin, None);
        assert_eq!(view.selectors, selectors);
        assert_eq!(view.capacity, 64);

        rack.load_patch(&fixture).unwrap();
        reconfigure_scope(
            &mut rack,
            &mut view,
            &mut Vec::new(),
            super::super::scope_live::ScopeBoundaryReason::Load,
        )
        .unwrap();
        let capture = rack.scope().expect("load activates remembered capture");
        assert_eq!(capture.capacity(), 64);
        assert_eq!(capture.selectors(), selectors);
    }

    #[test]
    fn production_turn_services_commands_then_admits_one_due_sample_without_burst() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        rack.start();
        let base = Instant::now();
        let clock = FakeClock(Arc::new(Mutex::new(base)));
        let mut deadline = base + SAMPLE_PERIOD;
        let (sender, receiver) = mpsc::sync_channel(COMMANDS_PER_TURN + 2);
        for _ in 0..COMMANDS_PER_TURN + 2 {
            sender.send(Input::Line("status".into())).unwrap();
        }
        let mut trace = Vec::new();
        let mut diagnostics = AdvancingWriter {
            clock: clock.clone(),
            step: SAMPLE_PERIOD * 2,
        };
        let cancellation = AtomicBool::new(false);
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut pending = None;
        let mut now = || clock.now();
        let turn = owner_turn::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
            &mut pending,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert_eq!(turn, OwnerTurn::Continue);
        assert_eq!(rack.sample_time().completed_samples(), 1);
        assert!(deadline > clock.now());
        assert_eq!(
            receiver.try_iter().count(),
            2,
            "one production turn must cap ready work at eight commands"
        );

        // A second late turn admits one sample, then schedules from after that
        // sample instead of replaying missed periods in a catch-up burst.
        clock.advance(SAMPLE_PERIOD * 20);
        let before = rack.sample_time().completed_samples();
        let turn = owner_turn::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
            &mut pending,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert_eq!(turn, OwnerTurn::Continue);
        assert_eq!(rack.sample_time().completed_samples(), before + 1);
        assert_eq!(deadline, clock.now() + SAMPLE_PERIOD);

        // A due pause is serviced before sampling and stops that turn.
        let (pause_sender, pause_receiver) = mpsc::sync_channel(1);
        pause_sender.send(Input::Line("pause".into())).unwrap();
        deadline = clock.now();
        let before_pause = rack.sample_time().completed_samples();
        let _ = owner_turn::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &pause_receiver,
            &cancellation,
            &mut pending,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert!(!rack.is_running());
        assert_eq!(rack.sample_time().completed_samples(), before_pause);

        // A paused turn cannot sample; a due quit also wins over sampling.
        deadline = clock.now();
        let paused = owner_turn::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &pause_receiver,
            &cancellation,
            &mut pending,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert_eq!(paused, OwnerTurn::Wait(PAUSED_POLL));
        rack.start();
        deadline = clock.now();
        let (quit_sender, quit_receiver) = mpsc::sync_channel(1);
        quit_sender.send(Input::Line("quit".into())).unwrap();
        let before_quit = rack.sample_time().completed_samples();
        let quit = owner_turn::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &quit_receiver,
            &cancellation,
            &mut pending,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert_eq!(quit, OwnerTurn::Exit);
        assert_eq!(rack.sample_time().completed_samples(), before_quit);
        drop(sender);
        drop(pause_sender);
        drop(quit_sender);
    }

    #[test]
    fn production_turn_preserves_due_sample_across_repeated_play_and_long_status() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        rack.start();
        let base = Instant::now();
        let clock = FakeClock(Arc::new(Mutex::new(base)));
        let mut deadline = base;
        let (sender, receiver) = mpsc::sync_channel(COMMANDS_PER_TURN);
        for _ in 0..COMMANDS_PER_TURN {
            sender.send(Input::Line("play".into())).unwrap();
        }
        let mut trace = Vec::new();
        let mut diagnostics = AdvancingWriter {
            clock: clock.clone(),
            step: SAMPLE_PERIOD * 2,
        };
        let cancellation = AtomicBool::new(false);
        let mut session = None;
        let mut pending = None;
        let mut now = || clock.now();
        let turn = owner_turn::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
            &mut pending,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert_eq!(turn, OwnerTurn::Continue);
        assert_eq!(rack.sample_time().completed_samples(), 1);
        assert_eq!(deadline, clock.now() + SAMPLE_PERIOD);
        drop(sender);
    }

    #[test]
    fn production_turn_bounds_watch_backlog_after_one_due_sample() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        let mut watch = SessionView {
            cursor: Some(rack.observe(oxurack::ObservationStart::Now).unwrap()),
            ..SessionView::default()
        };
        for index in 0..40 {
            rack.set_bpm(100.0 + index as f32).unwrap();
        }
        rack.start();

        let base = Instant::now();
        let clock = FakeClock(Arc::new(Mutex::new(base)));
        let mut deadline = base;
        let (_sender, receiver) = mpsc::sync_channel(1);
        let cancellation = AtomicBool::new(false);
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut diagnostics = AdvancingBuffer {
            clock: clock.clone(),
            step: SAMPLE_PERIOD * 100,
            bytes: Vec::new(),
        };
        let mut pending = None;
        let mut now = || clock.now();

        let first = owner_turn_with_watch::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
            &mut pending,
            &mut watch,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert_eq!(first, OwnerTurn::Continue);
        assert_eq!(rack.sample_time().completed_samples(), 1);
        assert_eq!(
            String::from_utf8_lossy(&diagnostics.bytes)
                .matches("seq=")
                .count(),
            32
        );

        let second = owner_turn_with_watch::<RecordingSender, _, _, _>(
            &mut rack,
            Some(fixture.as_path()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
            &mut pending,
            &mut watch,
            &mut deadline,
            &mut now,
        )
        .unwrap();
        assert_eq!(second, OwnerTurn::Continue);
        assert_eq!(rack.sample_time().completed_samples(), 2);
        assert_eq!(
            String::from_utf8_lossy(&diagnostics.bytes)
                .matches("seq=")
                .count(),
            41
        );
    }

    #[test]
    fn ready_input_is_capped_at_eight_fifo_messages() {
        let (sender, receiver) = mpsc::sync_channel(COMMANDS_PER_TURN + 1);
        for index in 0..=COMMANDS_PER_TURN {
            sender.send(Input::Line(format!("help {index}"))).unwrap();
        }
        let first = receiver.try_recv().unwrap();
        let mut handled = Vec::new();
        let batch = process_ready_commands(Some(first), &receiver, |input| {
            if let Input::Line(line) = input {
                handled.push(line);
            }
            Ok(InputAction::Continue)
        });
        assert_eq!(batch.consumed, COMMANDS_PER_TURN);
        assert_eq!(handled.len(), COMMANDS_PER_TURN);
        assert!(
            matches!(receiver.try_recv().unwrap(), Input::Line(line) if line == format!("help {COMMANDS_PER_TURN}"))
        );
    }

    #[test]
    fn combining_owner_and_reader_shutdown_errors_keeps_both_causes() {
        let error = combine_results(
            Err(boxed("primary owner failure")),
            Err(boxed("completed reader panic")),
        )
        .unwrap_err();
        let text = error.to_string();
        assert!(text.contains("primary owner failure"));
        assert!(text.contains("completed reader panic"));
    }

    #[test]
    fn native_delivery_keeps_trace_and_records_only_successful_sends() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut native = build_rack(&fixture, true);
        let mut trace_only = build_rack(&fixture, true);
        native.start();
        trace_only.start();
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&sent),
        });
        let mut session_option = Some(&mut session);
        let mut native_trace = Vec::new();
        let mut trace_only_option: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace_only_trace = Vec::new();
        for _ in 0..1200 {
            tick_once(&mut native, &mut session_option, &mut native_trace).unwrap();
            tick_once(
                &mut trace_only,
                &mut trace_only_option,
                &mut trace_only_trace,
            )
            .unwrap();
        }

        let mut native_diagnostics = Vec::new();
        let _ = handle_input(
            &mut native,
            Some(fixture.as_path()),
            Input::Line("pause".into()),
            &mut session_option,
            &mut native_trace,
            &mut native_diagnostics,
        )
        .unwrap();
        let _ = handle_input(
            &mut trace_only,
            Some(fixture.as_path()),
            Input::Line("pause".into()),
            &mut trace_only_option,
            &mut trace_only_trace,
            &mut Vec::new(),
        )
        .unwrap();

        let native_rows = trace_rows(&native_trace);
        let trace_rows = trace_rows(&trace_only_trace);
        assert!(!native_rows.is_empty());
        assert_eq!(native_rows, trace_rows);
        let successful_sends = sent.lock().unwrap().clone();
        assert_eq!(
            successful_sends,
            native_rows.iter().map(|row| row.1).collect::<Vec<_>>()
        );

        let native_records: Vec<_> = native.scope().unwrap().records().copied().collect();
        let trace_records: Vec<_> = trace_only.scope().unwrap().records().copied().collect();
        let generated = |records: &[oxurack::ScopeRecord]| {
            records
                .iter()
                .filter_map(|record| match record {
                    oxurack::ScopeRecord::Midi {
                        event,
                        delivery: MidiDelivery::Generated,
                    } => Some((event.sample, event.message.to_bytes())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let sent_records = native_records
            .iter()
            .filter(|record| {
                matches!(
                    record,
                    oxurack::ScopeRecord::Midi {
                        delivery: MidiDelivery::Sent,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(generated(&native_records), generated(&trace_records));
        assert_eq!(sent_records, successful_sends.len());
        assert!(trace_records.iter().all(|record| !matches!(
            record,
            oxurack::ScopeRecord::Midi {
                delivery: MidiDelivery::Sent,
                ..
            }
        )));
    }

    #[test]
    fn native_failure_commits_only_successful_prefix_and_releases_reservation() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let events = pending_midi_events(&mut rack, 3);
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut session = playback::Session::new(FailingRecordingSender {
            sent: Arc::clone(&sent),
            attempted: Arc::new(Mutex::new(Vec::new())),
            attempts: 0,
            fail_at: 2,
        });
        let mut session = Some(&mut session);
        let mut trace = RecordingTrace {
            capacity: 3,
            ..RecordingTrace::default()
        };

        let error = deliver_events(
            &mut rack,
            &mut session,
            &mut trace,
            events.clone(),
            DrainPurpose::Performance,
        )
        .unwrap_err();

        assert!(error.to_string().contains("injected native send failure"));
        assert_eq!(trace.rows, vec![events[0]]);
        assert_eq!(trace.reserved, 0);
        assert_eq!(trace.generated, 3);
        assert_eq!(trace.native_attempted, 2);
        assert_eq!(trace.native_succeeded, 1);
        assert_eq!(trace.native_unsent, 2);
        assert_eq!(trace.omitted, 2);
        assert_eq!(
            sent.lock().unwrap().as_slice(),
            &[events[0].message.to_bytes()]
        );
        let sent_scope = rack
            .scope()
            .unwrap()
            .records()
            .filter(|record| {
                matches!(
                    record,
                    oxurack::ScopeRecord::Midi {
                        delivery: MidiDelivery::Sent,
                        ..
                    }
                )
            })
            .count();
        let generated_scope = rack
            .scope()
            .unwrap()
            .records()
            .filter(|record| {
                matches!(
                    record,
                    oxurack::ScopeRecord::Midi {
                        delivery: MidiDelivery::Generated,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(generated_scope, 3);
        assert_eq!(sent_scope, 1);
    }

    #[test]
    fn performance_capacity_rejection_sends_nothing_but_cleanup_keeps_attempting() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let events = pending_midi_events(&mut rack, 3);

        let rejected_sent = Arc::new(Mutex::new(Vec::new()));
        let mut rejected_session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&rejected_sent),
        });
        let mut rejected_session = Some(&mut rejected_session);
        let mut rejected_trace = RecordingTrace {
            capacity: 1,
            ..RecordingTrace::default()
        };
        assert!(
            deliver_events(
                &mut rack,
                &mut rejected_session,
                &mut rejected_trace,
                events.clone(),
                DrainPurpose::Performance,
            )
            .is_err()
        );
        assert!(rejected_sent.lock().unwrap().is_empty());
        assert!(rejected_trace.rows.is_empty());
        assert_eq!(rejected_trace.reserved, 0);
        assert_eq!(rejected_trace.native_attempted, 0);
        assert_eq!(rejected_trace.native_unsent, 3);
        assert_eq!(rejected_trace.omitted, 3);

        let cleanup_sent = Arc::new(Mutex::new(Vec::new()));
        let mut cleanup_session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&cleanup_sent),
        });
        let mut cleanup_session = Some(&mut cleanup_session);
        let mut cleanup_trace = RecordingTrace {
            capacity: 0,
            fail_admission: true,
            ..RecordingTrace::default()
        };
        assert!(
            deliver_events(
                &mut rack,
                &mut cleanup_session,
                &mut cleanup_trace,
                events.clone(),
                DrainPurpose::Cleanup,
            )
            .is_err()
        );
        assert_eq!(
            cleanup_sent.lock().unwrap().as_slice(),
            events
                .iter()
                .map(|event| event.message.to_bytes())
                .collect::<Vec<_>>()
        );
        assert!(cleanup_trace.rows.is_empty());
        assert_eq!(cleanup_trace.native_attempted, 3);
        assert_eq!(cleanup_trace.native_succeeded, 3);
        assert_eq!(cleanup_trace.native_unsent, 0);
        assert_eq!(cleanup_trace.omitted, 3);

        let cleanup_failure_sent = Arc::new(Mutex::new(Vec::new()));
        let mut cleanup_failure_session = playback::Session::new(FailingRecordingSender {
            sent: Arc::clone(&cleanup_failure_sent),
            attempted: Arc::new(Mutex::new(Vec::new())),
            attempts: 0,
            fail_at: 2,
        });
        let mut cleanup_failure_session = Some(&mut cleanup_failure_session);
        let mut cleanup_failure_trace = RecordingTrace {
            capacity: 3,
            ..RecordingTrace::default()
        };
        assert!(
            deliver_events(
                &mut rack,
                &mut cleanup_failure_session,
                &mut cleanup_failure_trace,
                events.clone(),
                DrainPurpose::Cleanup,
            )
            .is_err()
        );
        assert_eq!(cleanup_failure_trace.native_attempted, 3);
        assert_eq!(cleanup_failure_trace.native_succeeded, 2);
        assert_eq!(cleanup_failure_trace.native_unsent, 1);
        assert_eq!(cleanup_failure_trace.omitted, 1);
        assert_eq!(cleanup_failure_trace.rows, vec![events[0], events[2]]);
        assert_eq!(
            cleanup_failure_sent.lock().unwrap().as_slice(),
            &[events[0].message.to_bytes(), events[2].message.to_bytes()]
        );
    }

    #[test]
    fn finish_owner_core_runs_session_cleanup_after_trace_flush_failure_and_is_idempotent() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let event = pending_midi_events(&mut rack, 1).remove(0);
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&sent),
        });
        session.send_performance(event).unwrap();
        let mut session = Some(&mut session);
        let mut trace = RecordingTrace {
            capacity: 1,
            fail_flush: true,
            ..RecordingTrace::default()
        };
        let mut failure = LiveFailure::default();

        let cleanup_errors = finish_owner_core(&mut rack, &mut session, &mut trace, &mut failure);
        assert!(cleanup_errors.is_empty());
        assert!(!failure.is_empty());
        let first_finish = sent.lock().unwrap().clone();
        assert!(first_finish.len() >= 4);
        assert!(first_finish.contains(&[0x80, event.message.data1, 0]));
        assert_eq!(
            &first_finish[first_finish.len() - 2..],
            &[[0xB0, 123, 0], [0xB0, 120, 0]]
        );

        let _ = finish_owner_core(&mut rack, &mut session, &mut trace, &mut failure);
        assert_eq!(sent.lock().unwrap().len(), first_finish.len());
    }

    #[test]
    fn renderer_primary_and_first_native_cleanup_error_preserve_all_cleanup_attempts() {
        let fixture = fast_midi_fixture();
        let mut rack = build_rack(&fixture, false);
        let event = pending_midi_events(&mut rack, 1).remove(0);
        assert_eq!(event.message.status & 0xf0, 0x90);
        rack.stop();
        rack.reset().unwrap();
        let _: Vec<_> = rack.drain_midi().collect();
        let sent = Arc::new(Mutex::new(Vec::new()));
        let attempted = Arc::new(Mutex::new(Vec::new()));
        let mut session = playback::Session::new(FailingRecordingSender {
            sent: Arc::clone(&sent),
            attempted: Arc::clone(&attempted),
            attempts: 0,
            fail_at: 2,
        });
        session.send_performance(event).unwrap();
        let mut session = Some(&mut session);
        let mut trace = RecordingTrace {
            capacity: 8,
            ..RecordingTrace::default()
        };
        let mut failure = LiveFailure::default();
        failure.push(
            "renderer progress",
            boxed("renderer stopped after initial paint"),
        );

        let cleanup_errors = finish_owner_core(&mut rack, &mut session, &mut trace, &mut failure);
        assert_eq!(
            cleanup_errors.len(),
            1,
            "attempts={:?} sent={:?} failure={}",
            attempted.lock().unwrap(),
            sent.lock().unwrap(),
            failure
        );
        assert!(cleanup_errors[0].contains("injected native send failure"));
        let summary = failure.to_string();
        assert!(summary.contains("renderer progress"));
        assert!(summary.contains("injected native send failure"));
        let first_attempts = attempted.lock().unwrap().clone();
        assert!(
            first_attempts.len() >= 4,
            "cleanup stopped after the first failed send: {first_attempts:?}"
        );
        assert_eq!(first_attempts[0], event.message.to_bytes());
        assert_eq!(first_attempts[1], [0x80, event.message.data1, 0]);
        assert!(first_attempts[2..].iter().any(|message| message[1] == 123));
        assert!(first_attempts[2..].iter().any(|message| message[1] == 120));
        let successful = sent.lock().unwrap().clone();
        assert!(!successful.contains(&[0x80, event.message.data1, 0]));
        assert!(successful.iter().any(|message| message[1] == 123));
        assert!(successful.iter().any(|message| message[1] == 120));

        let repeat_errors = session.as_deref_mut().unwrap().finish().to_vec();
        assert_eq!(repeat_errors, cleanup_errors);
        let _ = finish_owner_core(&mut rack, &mut session, &mut trace, &mut failure);
        assert_eq!(
            attempted.lock().unwrap().as_slice(),
            first_attempts.as_slice()
        );
        assert_eq!(sent.lock().unwrap().as_slice(), successful.as_slice());
        let _ = std::fs::remove_file(fixture);
    }

    #[test]
    fn live_get_set_and_save_use_typed_live_values_and_bad_commands_recover() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let mut output = Vec::new();
        command(&mut rack, &fixture, "set clock_main bpm 90", &mut output);
        command(
            &mut rack,
            &fixture,
            "set lfo_main frequency_hz 1",
            &mut output,
        );
        assert_eq!(
            rack.parameter("lfo_main", "frequency_hz").unwrap(),
            ParameterValue::Float(1.0)
        );
        command(
            &mut rack,
            &fixture,
            "set lfo_main frequency_hz 0",
            &mut output,
        );
        assert_eq!(
            rack.parameter("lfo_main", "frequency_hz").unwrap(),
            ParameterValue::Float(0.0)
        );
        command(
            &mut rack,
            &fixture,
            "set lfo_main frequency_hz 1",
            &mut output,
        );
        command(
            &mut rack,
            &fixture,
            "set tm_main inversion_probability 0.375",
            &mut output,
        );
        command(
            &mut rack,
            &fixture,
            "set lfo_main waveform triangle",
            &mut output,
        );
        command(&mut rack, &fixture, "get lfo_main waveform", &mut output);
        assert_eq!(
            rack.parameter("clock_main", "bpm").unwrap(),
            ParameterValue::Float(90.0)
        );
        assert_eq!(
            rack.parameter("lfo_main", "frequency_hz").unwrap(),
            ParameterValue::Float(1.0)
        );
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            ParameterValue::Float(0.375)
        );
        assert_eq!(
            rack.parameter("lfo_main", "waveform").unwrap(),
            ParameterValue::String("tri".into())
        );

        let before = rack.snapshot_patch().unwrap();
        let before_time = rack.sample_time();
        command(&mut rack, &fixture, "get clock_main bpm extra", &mut output);
        command(
            &mut rack,
            &fixture,
            "set lfo_main frequency_hz NaN",
            &mut output,
        );
        command(
            &mut rack,
            &fixture,
            "set lfo_main frequency_hz -1",
            &mut output,
        );
        command(&mut rack, &fixture, "set unknown bpm 90", &mut output);
        command(&mut rack, &fixture, "set tm_main scale Major", &mut output);
        assert_eq!(rack.snapshot_patch().unwrap(), before);
        assert_eq!(rack.sample_time(), before_time);
        command(&mut rack, &fixture, "set clock_main bpm 90", &mut output);
        command(&mut rack, &fixture, "get clock_main bpm", &mut output);
        assert_eq!(rack.snapshot_patch().unwrap(), before);
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("get failed") || output.contains("usage: get"));
        assert!(output.contains("finite"));
        assert!(output.contains("set failed"));
        assert!(output.contains("terminal; edit the patch file"));

        let saved = temp_path("live.ron");
        command(
            &mut rack,
            &fixture,
            &format!("save {}", saved.display()),
            &mut Vec::new(),
        );
        let snapshot = load_patch_from_file(&saved).unwrap();
        let clock = snapshot
            .modules
            .iter()
            .find(|module| module.instance_name == "clock_main")
            .unwrap();
        let lfo = snapshot
            .modules
            .iter()
            .find(|module| module.instance_name == "lfo_main")
            .unwrap();
        let tm = snapshot
            .modules
            .iter()
            .find(|module| module.instance_name == "tm_main")
            .unwrap();
        assert_eq!(clock.parameters["bpm"], ParameterValue::Float(90.0));
        assert_eq!(
            lfo.parameters["waveform"],
            ParameterValue::String("tri".into())
        );
        assert_eq!(lfo.parameters["frequency_hz"], ParameterValue::Float(1.0));
        assert_eq!(
            tm.parameters["inversion_probability"],
            ParameterValue::Float(0.375)
        );
        let _ = std::fs::remove_file(saved);
    }

    #[test]
    fn status_and_help_report_sorted_live_parameters_and_clock_bpm_distinction() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        rack.set_parameter("clock_main", "bpm", ParameterValue::Float(90.0))
            .unwrap();
        let time = rack.sample_time();
        let records: Vec<_> = rack.scope().unwrap().records().copied().collect();
        let mut output = Vec::new();
        command(&mut rack, &fixture, "status", &mut output);
        command(&mut rack, &fixture, "help", &mut output);
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("sample=0 running=false global_bpm=120"));
        assert!(text.contains("global BPM is patch metadata"));
        assert!(text.contains("module=clock_main display_name=\"Clock Main\" kind=clock"));
        assert!(text.contains("bpm=90"));
        assert!(text.contains("module=lfo_main display_name=\"LFO Main\" kind=lfo"));
        assert!(text.contains("module=midi_main display_name=\"MIDI Main\" kind=midi_out"));
        assert!(text.contains("module=tm_main display_name=\"Tm Main\" kind=turing_machine"));
        assert!(text.contains("get clock_main bpm"));
        assert!(text.contains("set clock_main bpm 90"));
        assert!(text.contains("get tm_main inversion_probability"));
        assert!(text.contains("set tm_main inversion_probability 0.5"));
        assert!(text.contains("set tm_main write_mode force_one"));
        assert!(text.contains("scope-select [(\"tm_main\", \"register_bits\")"));
        assert!(text.contains("save /tmp/live-patch.ron"));
        assert!(text.contains("pause stops and silences"));
        assert!(text.contains("reset silences while preserving running state"));
        let names = ["clock_main", "lfo_main", "midi_main", "tm_main"];
        let positions: Vec<_> = names.iter().map(|name| text.find(name).unwrap()).collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(rack.sample_time(), time);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            records
        );
    }

    #[test]
    fn command_subject_and_direct_control_match_while_unchanged_control_diverges() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut subject = build_rack(&fixture, true);
        let mut direct = build_rack(&fixture, true);
        let mut unchanged = build_rack(&fixture, true);
        subject.start();
        direct.start();
        unchanged.start();
        let mut subject_trace = Vec::new();
        let mut direct_trace = Vec::new();
        let mut unchanged_trace = Vec::new();
        for _ in 0..200 {
            subject_trace.extend(take_sample(&mut subject));
            direct_trace.extend(take_sample(&mut direct));
            unchanged_trace.extend(take_sample(&mut unchanged));
        }
        command(
            &mut subject,
            &fixture,
            "set lfo_main frequency_hz 1",
            &mut Vec::new(),
        );
        direct
            .set_parameter("lfo_main", "frequency_hz", ParameterValue::Float(1.0))
            .unwrap();
        for _ in 0..1000 {
            subject_trace.extend(take_sample(&mut subject));
            direct_trace.extend(take_sample(&mut direct));
            unchanged_trace.extend(take_sample(&mut unchanged));
        }
        assert_eq!(subject_trace, direct_trace);
        assert_eq!(subject.sample_time().completed_samples(), 1200);
        assert_eq!(direct.sample_time().completed_samples(), 1200);
        assert_eq!(unchanged.sample_time().completed_samples(), 1200);
        let subject_records: Vec<_> = subject.scope().unwrap().records().copied().collect();
        let direct_records: Vec<_> = direct.scope().unwrap().records().copied().collect();
        let unchanged_records: Vec<_> = unchanged.scope().unwrap().records().copied().collect();
        assert_eq!(subject_records, direct_records);
        assert_ne!(subject_records, unchanged_records);
        assert_eq!(subject_trace, direct_trace);
    }

    #[test]
    fn pause_reset_and_resume_have_one_cleanup_boundary_and_keep_the_rack_running_state() {
        let fixture = patch_path("turing-machine-midi.ron");
        let mut rack = build_rack(&fixture, false);
        rack.set_parameter("clock_main", "bpm", ParameterValue::Float(1000.0))
            .unwrap();
        rack.set_parameter("clock_main", "ppqn", ParameterValue::Int(30))
            .unwrap();
        let sent = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&sent),
        });
        rack.start();
        let mut found_note = false;
        let mut active_note = 0;
        for _ in 0..64 {
            rack.advance_samples(1).unwrap();
            let events: Vec<_> = rack.drain_midi().collect();
            for event in events {
                session.send_performance(event).unwrap();
                if event.message.status & 0xf0 == 0x90 && event.message.data2 > 0 {
                    active_note = event.message.data1;
                    found_note = true;
                }
            }
            if found_note {
                break;
            }
        }
        assert!(found_note);
        let paused_at = rack.sample_time();
        let mut output = Vec::new();
        let mut session_option = Some(&mut session);
        let mut trace = Vec::new();
        let action = handle_input(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("pause".into()),
            &mut session_option,
            &mut trace,
            &mut output,
        )
        .unwrap();
        assert!(matches!(action, InputAction::Continue));
        assert!(!rack.is_running());
        assert_eq!(rack.sample_time(), paused_at);
        let after_pause = sent.lock().unwrap().clone();
        assert!(after_pause.ends_with(&[[0x80, active_note, 0], [0xB0, 123, 0], [0xB0, 120, 0]]));
        let after_first_pause = sent.lock().unwrap().len();
        let _ = handle_input(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("pause".into()),
            &mut session_option,
            &mut trace,
            &mut output,
        )
        .unwrap();
        assert_eq!(sent.lock().unwrap().len(), after_first_pause);
        rack.start();
        let before_reset = rack.sample_time();
        let _ = handle_input(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("reset".into()),
            &mut session_option,
            &mut trace,
            &mut output,
        )
        .unwrap();
        assert!(rack.is_running());
        assert_eq!(rack.sample_time(), before_reset);
        rack.stop();
        assert_eq!(rack.sample_time(), before_reset);
    }

    #[test]
    fn frontend_pause_and_resumed_engines_match_a_public_control_after_1000_samples() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut subject = build_rack(&fixture, true);
        let mut control = build_rack(&fixture, true);
        for rack in [&mut subject, &mut control] {
            rack.set_parameter("clock_main", "bpm", ParameterValue::Float(1000.0))
                .unwrap();
            rack.set_parameter("clock_main", "ppqn", ParameterValue::Int(30))
                .unwrap();
            rack.set_parameter("lfo_main", "frequency_hz", ParameterValue::Float(5.0))
                .unwrap();
            rack.start();
        }

        let mut session_option: Option<&mut playback::Session<RecordingSender>> = None;
        let mut subject_trace = Vec::new();
        let mut control_trace = Vec::new();
        for _ in 0..1000 {
            tick_once(&mut subject, &mut session_option, &mut subject_trace).unwrap();
            control_trace.extend(direct_sample_with_scope(&mut control));
            if trace_rows(&subject_trace)
                .iter()
                .any(|(_, bytes)| bytes[0] & 0xf0 == 0x90 && bytes[2] > 0)
            {
                break;
            }
        }
        let initial_subject = trace_rows(&subject_trace);
        assert!(
            initial_subject
                .iter()
                .any(|(_, bytes)| bytes[0] & 0xf0 == 0x90 && bytes[2] > 0)
        );
        assert_eq!(initial_subject, control_trace);

        subject_trace.clear();
        let paused_at = subject.sample_time();
        let mut diagnostics = Vec::new();
        let action = handle_input(
            &mut subject,
            Some(fixture.as_path()),
            Input::Line("pause".into()),
            &mut session_option,
            &mut subject_trace,
            &mut diagnostics,
        )
        .unwrap();
        assert!(matches!(action, InputAction::Continue));
        control.stop();
        control.reset().unwrap();
        let control_cleanup: Vec<_> = control.drain_midi().collect();
        for event in &control_cleanup {
            control.record_scope_midi(*event, MidiDelivery::Generated);
        }
        let control_cleanup: Vec<_> = control_cleanup
            .iter()
            .map(|event| (event.sample, event.message.to_bytes()))
            .collect();
        assert_eq!(trace_rows(&subject_trace), control_cleanup);
        assert!(
            control_cleanup
                .iter()
                .any(|(_, bytes)| bytes[0] & 0xf0 == 0x80)
        );
        assert!(control_cleanup.contains(&(paused_at.completed_samples(), [0xB0, 123, 0])));
        assert!(control_cleanup.contains(&(paused_at.completed_samples(), [0xB0, 120, 0])));
        assert!(!subject.is_running());
        assert!(!control.is_running());
        assert_eq!(subject.sample_time(), paused_at);
        assert_eq!(control.sample_time(), paused_at);

        subject_trace.clear();
        control_trace.clear();
        command(&mut subject, &fixture, "play", &mut diagnostics);
        control.start();
        for _ in 0..1000 {
            tick_once(&mut subject, &mut session_option, &mut subject_trace).unwrap();
            control_trace.extend(direct_sample_with_scope(&mut control));
        }
        let resumed_subject = trace_rows(&subject_trace);
        assert!(!resumed_subject.is_empty());
        assert_eq!(resumed_subject, control_trace);
        assert_eq!(
            subject.sample_time().completed_samples(),
            paused_at.completed_samples() + 1000
        );
        assert_eq!(subject.sample_time(), control.sample_time());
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
        let distinct_lfo_values: std::collections::HashSet<_> = subject
            .scope()
            .unwrap()
            .records()
            .filter_map(|record| match record {
                oxurack::ScopeRecord::Signal {
                    selection: 0,
                    value,
                    ..
                } => Some(format!("{value:?}")),
                _ => None,
            })
            .collect();
        assert!(distinct_lfo_values.len() > 1, "LFO output did not change");
    }

    #[test]
    fn scope_export_collision_and_save_keep_current_capture_and_sample_cursor() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        rack.configure_scope(&[ScopeSelector::new("lfo_main", "bipolar_out")], 4)
            .unwrap();
        rack.start();
        for _ in 0..25 {
            take_sample(&mut rack);
        }
        let time = rack.sample_time();
        let records: Vec<_> = rack.scope().unwrap().records().copied().collect();
        let mut view = Vec::new();
        command(&mut rack, &fixture, "scope text", &mut view);
        let view = String::from_utf8(view).unwrap();
        assert!(view.contains("completed_samples=25 capacity=4 retained=4 overwritten=21"));
        assert_eq!(rack.sample_time(), time);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            records
        );

        rack.set_parameter("clock_main", "bpm", ParameterValue::Float(90.0))
            .unwrap();
        let csv = temp_path("capture.csv");
        save_scope(&rack, &csv).unwrap();
        let original = std::fs::read(&csv).unwrap();
        assert!(save_scope(&rack, &csv).is_err());
        assert_eq!(std::fs::read(&csv).unwrap(), original);
        assert_eq!(rack.sample_time(), time);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            records
        );
        assert_eq!(original.iter().filter(|byte| **byte == b'\n').count(), 5);
        assert_eq!(take_sample(&mut rack).len(), 0);
        assert_eq!(rack.sample_time().completed_samples(), 26);

        let save = temp_path("snapshot.ron");
        rack.execute_command(&CoreCommand::SavePatch(save.clone()))
            .unwrap();
        assert_eq!(rack.sample_time().completed_samples(), 26);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            records
                .iter()
                .copied()
                .skip(1)
                .chain(rack.scope().unwrap().records().copied().last())
                .collect::<Vec<_>>()
        );
        let saved = load_patch_from_file(&save).unwrap();
        let mut fresh_rack = build_rack(&fixture, false);
        fresh_rack.load_patch(&save).unwrap();
        assert_eq!(fresh_rack.sample_time().completed_samples(), 0);
        assert_eq!(saved.modules.len(), 4);
        let mut independent = build_rack(&fixture, false);
        independent
            .set_parameter("clock_main", "bpm", ParameterValue::Float(90.0))
            .unwrap();
        fresh_rack.start();
        independent.start();
        for _ in 0..100 {
            assert_eq!(take_sample(&mut fresh_rack), take_sample(&mut independent));
        }
        assert_eq!(fresh_rack.sample_time().completed_samples(), 100);
        assert_eq!(independent.sample_time().completed_samples(), 100);
        rack.stop();
        fresh_rack.stop();
        independent.stop();
        let _ = std::fs::remove_file(csv);
        let _ = std::fs::remove_file(save);
    }

    #[test]
    fn graphical_scope_query_is_frozen_and_text_compatibility_is_explicit() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        rack.start();
        for _ in 0..25 {
            let _ = take_sample(&mut rack);
        }
        let before_time = rack.sample_time();
        let before_records = rack.scope().unwrap().records().copied().collect::<Vec<_>>();
        let mut view = SessionView::from_rack(&mut rack, Some(fixture.as_path()));
        let (result, first) = bounded_command(&mut rack, &fixture, "scope", &mut view);
        assert!(matches!(result.unwrap().status, ReplyStatus::Ok));
        let first = first.into_text();
        assert!(first.contains("Scope "));
        assert!(first.contains("axis="));
        let (result, second) = bounded_command(&mut rack, &fixture, "scope", &mut view);
        assert!(matches!(result.unwrap().status, ReplyStatus::Ok));
        assert_eq!(second.into_text(), first);
        assert_eq!(rack.sample_time(), before_time);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            before_records
        );
        let csv_path = temp_path("frozen-scope.csv");
        let mut expected_csv = Vec::new();
        rack.scope().unwrap().write_csv(&mut expected_csv).unwrap();
        let (result, csv_reply) = bounded_command(
            &mut rack,
            &fixture,
            &format!("scope-save {}", csv_path.display()),
            &mut view,
        );
        assert!(matches!(result.unwrap().status, ReplyStatus::Ok));
        assert!(csv_reply.into_text().contains("saved Scope CSV"));
        assert_eq!(std::fs::read(&csv_path).unwrap(), expected_csv);
        assert_eq!(rack.sample_time(), before_time);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            before_records
        );
        let _ = std::fs::remove_file(csv_path);
        let (result, rejected) = bounded_command(&mut rack, &fixture, "scope scroll", &mut view);
        assert!(matches!(result.unwrap().status, ReplyStatus::Rejected));
        assert!(
            rejected
                .into_text()
                .contains("usage: scope [text|live|freeze|resume|off|status]")
        );
        let (result, text) = bounded_command(&mut rack, &fixture, "scope text", &mut view);
        assert!(matches!(result.unwrap().status, ReplyStatus::Ok));
        assert!(
            text.into_text()
                .contains("module=\"lfo_main\" port=\"bipolar_out\"")
        );
        assert_eq!(rack.sample_time(), before_time);
        assert_eq!(
            rack.scope().unwrap().records().copied().collect::<Vec<_>>(),
            before_records
        );
        rack.stop();
    }

    #[test]
    fn scope_and_save_leave_live_control_continuous_and_replay_matches_for_2000_samples() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut subject = build_rack(&fixture, true);
        let mut control = build_rack(&fixture, true);
        let mut subject_trace = Vec::new();
        let mut control_trace = Vec::new();
        let mut view_state = SessionView::from_rack(&mut subject, Some(fixture.as_path()));
        subject.start();
        control.start();
        for _ in 0..200 {
            subject_trace.extend(direct_sample_with_scope(&mut subject));
            control_trace.extend(direct_sample_with_scope(&mut control));
        }

        let mut diagnostics = Vec::new();
        let mut trace = Vec::new();
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        for line in [
            "watch on",
            "label set rack description \"hello world\\nsecond line\"",
            "label set rack notes [\"alpha\", \"beta\"]",
            "note edit 1 (\"alpha revised\\nsecond\", Some(\"Duncan\"))",
            "note add (\"\", None)",
            "note delete 2 Some(\"Marjorie\")",
            "note history 1",
            "note list",
            "label set rack tags [\"demo\", \"session\"]",
            "set clock_main bpm 90",
            "set tm_main inversion_probability 0.375",
            "set lfo_main frequency_hz 1",
            "unpatch lfo_main bipolar_out tm_main change_modulation 0",
            "patch lfo_main bipolar_out tm_main change_modulation Some(Affine(factor: -0.25, offset: 0.0))",
            "find all [\"demo\", \"session\", \"demo\"]",
            "label get rack notes",
        ] {
            handle_input_with_watch(
                &mut subject,
                Some(fixture.as_path()),
                Input::Line(line.to_owned()),
                &mut session,
                &mut trace,
                &mut diagnostics,
                &mut view_state,
            )
            .unwrap();
        }
        flush_watch(&subject, &mut view_state, &mut diagnostics).unwrap();
        let watch_output = String::from_utf8(diagnostics.clone()).unwrap();
        assert!(watch_output.contains("LabelChanged"));
        assert!(watch_output.contains("CableDisconnected"));
        assert!(watch_output.contains("\\nsecond line"));
        for line in ["scope live", "scope freeze"] {
            handle_input_with_watch(
                &mut subject,
                Some(fixture.as_path()),
                Input::Line(line.to_owned()),
                &mut session,
                &mut trace,
                &mut diagnostics,
                &mut view_state,
            )
            .unwrap();
        }
        let frozen_at_200 = view_state.scope_live.image().unwrap().clone();
        assert_eq!(frozen_at_200.captured_sample, 200);
        assert_eq!(
            view_state.scope_live.mode(),
            super::super::scope_live::ScopeMode::Frozen
        );
        let capture_at_200 = subject.scope().unwrap().records().count();
        control
            .set_parameter("clock_main", "bpm", ParameterValue::Float(90.0))
            .unwrap();
        control
            .set_parameter(
                "tm_main",
                "inversion_probability",
                ParameterValue::Float(0.375),
            )
            .unwrap();
        control
            .set_parameter("lfo_main", "frequency_hz", ParameterValue::Float(1.0))
            .unwrap();
        assert_eq!(
            subject
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            ParameterValue::Float(0.375)
        );
        assert_eq!(
            control
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            ParameterValue::Float(0.375)
        );
        control
            .set_label(
                &oxurack::LabelTarget::Rack,
                oxurack::LabelKind::Description,
                oxurack::LabelValue::Text("hello world\nsecond line".to_owned()),
            )
            .unwrap();
        control
            .set_label(
                &oxurack::LabelTarget::Rack,
                oxurack::LabelKind::Notes,
                oxurack::LabelValue::Notes(vec!["alpha".to_owned(), "beta".to_owned()]),
            )
            .unwrap();
        control
            .edit_note(oxurack::NoteId(1), "alpha revised\nsecond", Some("Duncan"))
            .unwrap();
        assert_eq!(control.add_note("", None).unwrap(), oxurack::NoteId(3));
        control
            .delete_note(oxurack::NoteId(2), Some("Marjorie"))
            .unwrap();
        control
            .set_label(
                &oxurack::LabelTarget::Rack,
                oxurack::LabelKind::Tags,
                oxurack::LabelValue::Tags(
                    [
                        oxurack::Tag::new("demo".to_owned()).unwrap(),
                        oxurack::Tag::new("session".to_owned()).unwrap(),
                    ]
                    .into_iter()
                    .collect(),
                ),
            )
            .unwrap();
        control
            .unpatch(
                ("lfo_main", "bipolar_out"),
                ("tm_main", "change_modulation"),
                0,
            )
            .unwrap();
        control
            .patch(
                ("lfo_main", "bipolar_out"),
                ("tm_main", "change_modulation"),
                Some(oxurack::CableTransform::Affine {
                    factor: -0.25,
                    offset: 0.0,
                }),
            )
            .unwrap();

        let save = temp_path("continuing-live.ron");
        let csv = temp_path("continuing-scope.csv");
        let query_time = subject.sample_time();
        let query_records = subject
            .scope()
            .unwrap()
            .records()
            .copied()
            .collect::<Vec<_>>();
        let query_clock = subject.parameter("clock_main", "bpm").unwrap();
        let query_lfo = subject.parameter("lfo_main", "frequency_hz").unwrap();
        let mut graphical = Vec::new();
        command(&mut subject, &fixture, "scope", &mut graphical);
        let graphical = String::from_utf8(graphical).unwrap();
        assert!(graphical.contains("Scope "));
        assert!(graphical.contains("axis="));
        assert!(graphical.contains("type=bipolar scale=auto"));
        assert_eq!(subject.sample_time(), query_time);
        assert_eq!(
            subject
                .scope()
                .unwrap()
                .records()
                .copied()
                .collect::<Vec<_>>(),
            query_records
        );
        assert_eq!(subject.parameter("clock_main", "bpm").unwrap(), query_clock);
        assert_eq!(
            subject.parameter("lfo_main", "frequency_hz").unwrap(),
            query_lfo
        );
        let mut view = Vec::new();
        command(&mut subject, &fixture, "scope text", &mut view);
        command(
            &mut subject,
            &fixture,
            &format!("save {}", save.display()),
            &mut diagnostics,
        );
        command(
            &mut subject,
            &fixture,
            &format!("scope-save {}", csv.display()),
            &mut diagnostics,
        );
        assert!(
            String::from_utf8(view)
                .unwrap()
                .contains("completed_samples=200")
        );
        assert_eq!(
            subject.notes().unwrap()[0].revisions[1].text.as_deref(),
            Some("alpha revised\nsecond")
        );
        assert_eq!(subject.notes().unwrap()[1].revisions[1].text, None);
        assert_eq!(
            subject.notes().unwrap()[2].revisions[0].text.as_deref(),
            Some("")
        );
        assert!(std::fs::read_to_string(&csv).unwrap().lines().count() > 200);
        assert_eq!(subject.sample_time().completed_samples(), 200);
        assert_eq!(control.sample_time().completed_samples(), 200);

        for _ in 0..1000 {
            subject_trace.extend(direct_sample_with_scope(&mut subject));
            control_trace.extend(direct_sample_with_scope(&mut control));
        }
        assert_eq!(subject.sample_time().completed_samples(), 1200);
        assert_eq!(control.sample_time().completed_samples(), 1200);
        assert!(subject.scope().unwrap().records().count() > capture_at_200);
        assert_eq!(view_state.scope_live.image(), Some(&frozen_at_200));
        assert_eq!(view_state.scope_live.image().unwrap().captured_sample, 200);
        assert_eq!(subject_trace, control_trace);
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
        assert!(!subject_trace.is_empty());

        handle_input_with_watch(
            &mut subject,
            Some(fixture.as_path()),
            Input::Line("scope resume".to_owned()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut view_state,
        )
        .unwrap();
        assert_eq!(
            view_state.scope_live.mode(),
            super::super::scope_live::ScopeMode::Live
        );
        assert!(view_state.scope_live.image().is_none());
        let mut live_poll_now = Instant::now();
        let mut live_poll_updates = 0usize;
        for expected_sample in 1201..=2000 {
            subject_trace.extend(direct_sample_with_scope(&mut subject));
            control_trace.extend(direct_sample_with_scope(&mut control));
            live_poll_now += super::super::scope_live::MIN_REFRESH;
            let capture_ordinal = scope_capture_ordinal(&subject).unwrap();
            if view_state
                .scope_live
                .refresh_needed(live_poll_now, capture_ordinal)
            {
                let mut frame = Vec::new();
                super::super::scope_plot::write_live_view(
                    &mut frame,
                    &view_state.display_path(),
                    subject.sample_time(),
                    subject.scope().unwrap(),
                    view_state.scope_live.first_record(),
                )
                .unwrap();
                let update = view_state
                    .scope_live
                    .refresh_due(
                        live_poll_now,
                        true,
                        true,
                        subject.sample_time().completed_samples(),
                        capture_ordinal,
                        String::from_utf8(frame).unwrap(),
                    )
                    .unwrap()
                    .unwrap();
                assert_eq!(update.image.unwrap().captured_sample, expected_sample);
                live_poll_updates += 1;
            }
        }
        assert_eq!(live_poll_updates, 800);
        assert_eq!(subject.sample_time().completed_samples(), 2000);
        assert_eq!(control.sample_time().completed_samples(), 2000);
        assert_eq!(subject_trace, control_trace);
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
        assert_eq!(view_state.scope_live.image().unwrap().captured_sample, 2000);

        let saved_patch = load_patch_from_file(&save).unwrap();
        assert_eq!(saved_patch.modules.len(), 4);
        assert_eq!(
            saved_patch
                .modules
                .iter()
                .find(|module| module.instance_name == "tm_main")
                .unwrap()
                .parameters["inversion_probability"],
            ParameterValue::Float(0.375)
        );
        let mut replay = build_rack(&save, true);
        assert_eq!(
            replay
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            ParameterValue::Float(0.375)
        );
        let mut independent_patch = load_patch_from_file(&fixture).unwrap();
        independent_patch.version = "1.1".to_owned();
        independent_patch
            .modules
            .iter_mut()
            .find(|module| module.instance_name == "clock_main")
            .unwrap()
            .parameters
            .insert("bpm".into(), ParameterValue::Float(90.0));
        independent_patch
            .modules
            .iter_mut()
            .find(|module| module.instance_name == "lfo_main")
            .unwrap()
            .parameters
            .insert("frequency_hz".into(), ParameterValue::Float(1.0));
        independent_patch
            .modules
            .iter_mut()
            .find(|module| module.instance_name == "tm_main")
            .unwrap()
            .parameters
            .insert("inversion_probability".into(), ParameterValue::Float(0.375));
        independent_patch.rack = Some(oxurack_core::RackConfig {
            description: "hello world\nsecond line".to_owned(),
            notes: Vec::new(),
            note_journal: Some(oxurack::NoteJournal {
                next_id: 4,
                notes: vec![
                    oxurack::NoteRecord {
                        id: oxurack::NoteId(1),
                        revisions: vec![
                            oxurack::NoteRevision {
                                revision: 1,
                                author: None,
                                text: Some("alpha".to_owned()),
                            },
                            oxurack::NoteRevision {
                                revision: 2,
                                author: Some("Duncan".to_owned()),
                                text: Some("alpha revised\nsecond".to_owned()),
                            },
                        ],
                    },
                    oxurack::NoteRecord {
                        id: oxurack::NoteId(2),
                        revisions: vec![
                            oxurack::NoteRevision {
                                revision: 1,
                                author: None,
                                text: Some("beta".to_owned()),
                            },
                            oxurack::NoteRevision {
                                revision: 2,
                                author: Some("Marjorie".to_owned()),
                                text: None,
                            },
                        ],
                    },
                    oxurack::NoteRecord {
                        id: oxurack::NoteId(3),
                        revisions: vec![oxurack::NoteRevision {
                            revision: 1,
                            author: None,
                            text: Some(String::new()),
                        }],
                    },
                ],
            }),
            tags: vec!["demo".to_owned(), "session".to_owned()],
            ..oxurack_core::RackConfig::default()
        });
        let modulation_index = independent_patch
            .cables
            .iter()
            .position(|cable| {
                cable.source == ("lfo_main".to_owned(), "bipolar_out".to_owned())
                    && cable.target == ("tm_main".to_owned(), "change_modulation".to_owned())
            })
            .unwrap();
        let mut modulation = independent_patch.cables.remove(modulation_index);
        modulation.transform = Some(oxurack::CableTransform::Affine {
            factor: -0.25,
            offset: 0.0,
        });
        independent_patch.cables.push(modulation);
        let independent_fixture = temp_path("independent-config.ron");
        save_patch_to_file(&independent_patch, &independent_fixture).unwrap();
        let mut independent = build_rack(&independent_fixture, true);
        assert_eq!(
            independent
                .parameter("tm_main", "inversion_probability")
                .unwrap(),
            ParameterValue::Float(0.375)
        );
        let mut unchanged = build_rack(&fixture, true);
        assert_eq!(saved_patch, independent.snapshot_patch().unwrap());
        assert_eq!(replay.sample_time().completed_samples(), 0);
        replay.start();
        independent.start();
        unchanged.start();
        let mut replay_trace = Vec::new();
        let mut independent_trace = Vec::new();
        let mut unchanged_trace = Vec::new();
        for _ in 0..2000 {
            replay_trace.extend(direct_sample_with_scope(&mut replay));
            independent_trace.extend(direct_sample_with_scope(&mut independent));
            unchanged_trace.extend(direct_sample_with_scope(&mut unchanged));
        }
        assert_eq!(replay.sample_time().completed_samples(), 2000);
        assert_eq!(
            replay_trace,
            independent_trace,
            "replay clock={:?} lfo={:?}; independent clock={:?} lfo={:?}",
            replay.parameter("clock_main", "bpm"),
            replay.parameter("lfo_main", "frequency_hz"),
            independent.parameter("clock_main", "bpm"),
            independent.parameter("lfo_main", "frequency_hz"),
        );
        assert_eq!(
            replay
                .scope()
                .unwrap()
                .records()
                .copied()
                .collect::<Vec<_>>(),
            independent
                .scope()
                .unwrap()
                .records()
                .copied()
                .collect::<Vec<_>>()
        );
        assert!(!replay_trace.is_empty());
        assert_ne!(replay_trace, unchanged_trace);
        assert_ne!(
            replay
                .scope()
                .unwrap()
                .records()
                .copied()
                .collect::<Vec<_>>(),
            unchanged
                .scope()
                .unwrap()
                .records()
                .copied()
                .collect::<Vec<_>>()
        );

        let _ = std::fs::remove_file(save);
        let _ = std::fs::remove_file(csv);
        let _ = std::fs::remove_file(independent_fixture);
    }

    #[test]
    fn owner_ticks_while_terminal_reader_is_blocked_in_stdin() {
        struct BlockingAfterPlay {
            first: bool,
            release: mpsc::Receiver<()>,
        }
        impl std::io::Read for BlockingAfterPlay {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                if !self.first {
                    self.first = true;
                    buffer[..5].copy_from_slice(b"play\n");
                    return Ok(5);
                }
                let _ = self.release.recv();
                Ok(0)
            }
        }
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        let (release_sender, release_receiver) = mpsc::channel();
        let reader = super::super::input::Reader::spawn(BlockingAfterPlay {
            first: false,
            release: release_receiver,
        });
        let cancellation = Arc::new(AtomicBool::new(false));
        let cancel = Arc::clone(&cancellation);
        let tick_counter = TickCounter::default();
        let observer_counter = tick_counter.clone();
        let stopper = thread::spawn(move || {
            observer_counter.wait_for(10);
            cancel.store(true, Ordering::SeqCst);
        });
        let mut trace = tick_counter;
        let mut diagnostics = Vec::new();
        let result = run::<RecordingSender, _, _>(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            None,
            &mut trace,
            &mut diagnostics,
            reader.receiver(),
            &cancellation,
        );
        let samples = rack.sample_time().completed_samples();
        reader.shutdown().unwrap();
        assert!(result.is_ok());
        assert!(samples >= 10, "owner completed only {samples} samples");
        release_sender.send(()).unwrap();
        stopper.join().unwrap();
    }

    #[test]
    fn quit_and_eof_stop_and_cleanup_the_active_owner() {
        for close_with_eof in [false, true] {
            let fixture = fast_midi_fixture();
            let mut rack = build_rack(&fixture, false);
            let (sender, receiver) = mpsc::sync_channel(32);
            sender.send(Input::Line("play".into())).unwrap();
            let tick_counter = TickCounter::default();
            let producer_counter = tick_counter.clone();
            let producer = thread::spawn(move || {
                producer_counter.wait_for(10);
                if close_with_eof {
                    sender.send(Input::Eof).unwrap();
                } else {
                    sender.send(Input::Line("quit".into())).unwrap();
                }
            });
            let cancellation = AtomicBool::new(false);
            let mut trace = tick_counter;
            let mut diagnostics = Vec::new();
            run::<RecordingSender, _, _>(
                &mut rack,
                SessionInit {
                    patch: Some(fixture.as_path()),
                    scope_preferences: None,
                },
                None,
                &mut trace,
                &mut diagnostics,
                &receiver,
                &cancellation,
            )
            .unwrap();
            producer.join().unwrap();
            assert!(!rack.is_running());
            assert!(rack.sample_time().completed_samples() > 0);
            assert!(trace.count() >= 10);
            let _ = std::fs::remove_file(fixture);
        }
    }

    #[test]
    fn watch_writer_failure_still_cleans_up_dirty_midi_session() {
        let fixture = fast_midi_fixture();
        let mut rack = build_rack(&fixture, false);
        let (sender, receiver) = mpsc::sync_channel(8);
        let trace_seen = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let producer_seen = Arc::clone(&trace_seen);
        let producer = thread::spawn(move || {
            sender.send(Input::Line("watch on".into())).unwrap();
            sender.send(Input::Line("play".into())).unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            while !producer_seen.load(Ordering::SeqCst) && Instant::now() < deadline {
                thread::yield_now();
            }
            assert!(
                producer_seen.load(Ordering::SeqCst),
                "playback produced no MIDI trace"
            );
            sender
                .send(Input::Line("set clock_main bpm 90".into()))
                .unwrap();
        });
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&sent),
        });
        let mut trace = TraceSignalWriter {
            bytes: Vec::new(),
            seen: trace_seen.clone(),
        };
        let mut diagnostics = FailWatchAfterTrace {
            trace_seen,
            bytes: Vec::new(),
        };
        let error = run(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            Some(&mut session),
            &mut trace,
            &mut diagnostics,
            &receiver,
            &AtomicBool::new(false),
        )
        .unwrap_err();
        producer.join().unwrap();
        assert!(error.to_string().contains("injected watch writer failure"));
        assert!(!rack.is_running());
        let sent = sent.lock().unwrap();
        assert!(sent.iter().any(|message| message[0] & 0xf0 == 0x90));
        assert!(sent.iter().any(|message| message[0] & 0xf0 == 0x80));
        assert!(sent.contains(&[0xB0, 123, 0]));
        assert!(sent.contains(&[0xB0, 120, 0]));
        assert!(!trace.bytes.is_empty());
        let _ = std::fs::remove_file(fixture);
    }

    #[test]
    fn failures_preserve_primary_and_cleanup_causes_and_still_silence_dirty_native_voice() {
        let fixture = fast_midi_fixture();
        let mut rack = build_rack(&fixture, false);
        rack.configure_scope(&[], 4096).unwrap();
        let (sender, receiver) = mpsc::sync_channel(32);
        sender
            .send(Input::ReadError(io::Error::other("CRC_PRIMARY_READ")))
            .unwrap();
        let cancellation = AtomicBool::new(false);
        let mut trace = FailingWriter;
        let mut diagnostics = Vec::new();
        let error = run::<RecordingSender, _, _>(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            None,
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
        )
        .unwrap_err();
        let details = error.to_string();
        assert!(details.contains("CRC_PRIMARY_READ"));
        assert!(details.contains("MIDI trace flush"));
        assert!(details.contains("injected trace flush failure"));
        assert!(!rack.is_running());
        assert_eq!(rack.sample_time().completed_samples(), 0);
        drop(sender);

        let mut rack = build_rack(&fixture, false);
        let (sender, receiver) = mpsc::sync_channel(32);
        sender.send(Input::Line("play".into())).unwrap();
        let sent = Arc::new(Mutex::new(Vec::new()));
        let mut session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&sent),
        });
        let mut trace = FailOnceWriter::default();
        let mut diagnostics = Vec::new();
        let error = run(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            Some(&mut session),
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("injected first trace write failure")
        );
        assert!(!rack.is_running());
        let sent = sent.lock().unwrap().clone();
        assert!(sent.iter().any(|message| message[0] & 0xf0 == 0x90));
        assert!(sent.iter().any(|message| message[0] & 0xf0 == 0x80));
        assert!(sent.contains(&[0xB0, 123, 0]));
        assert!(sent.contains(&[0xB0, 120, 0]));
        let cleanup_trace = trace_rows(&trace.later_bytes);
        assert!(
            cleanup_trace
                .iter()
                .any(|(_, message)| message[0] & 0xf0 == 0x80)
        );

        let mut rack = build_rack(&fixture, false);
        rack.configure_scope(&[], 4096).unwrap();
        let (sender, receiver) = mpsc::sync_channel(1);
        sender.send(Input::Line("play".into())).unwrap();
        let cancellation = AtomicBool::new(false);
        let mut session = playback::Session::new(FailingSender(Arc::new(
            std::sync::atomic::AtomicUsize::new(0),
        )));
        let mut trace = Vec::new();
        let mut diagnostics = Vec::new();
        let error = run(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            Some(&mut session),
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
        )
        .unwrap_err();
        assert!(error.to_string().contains("injected MIDI send failure"));
        assert!(rack.scope().unwrap().records().any(|record| matches!(
            record,
            oxurack::ScopeRecord::Midi {
                delivery: MidiDelivery::Generated,
                ..
            }
        )));
        assert!(!rack.scope().unwrap().records().any(|record| matches!(
            record,
            oxurack::ScopeRecord::Midi {
                delivery: MidiDelivery::Sent,
                ..
            }
        )));
        drop(sender);
        let _ = std::fs::remove_file(fixture);
    }

    #[test]
    fn quit_while_reader_is_blocked_on_full_bounded_channel_does_not_hang() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        let lines = format!(
            "quit\n{}",
            "help\n".repeat(super::super::input::INPUT_CAPACITY * 4)
        );
        let reader = super::super::input::Reader::spawn(std::io::Cursor::new(lines));
        let cancellation = AtomicBool::new(false);
        let mut trace = Vec::new();
        let mut diagnostics = Vec::new();
        run::<RecordingSender, _, _>(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            None,
            &mut trace,
            &mut diagnostics,
            reader.receiver(),
            &cancellation,
        )
        .unwrap();
        reader.shutdown().unwrap();
        assert_eq!(rack.sample_time().completed_samples(), 0);
        assert!(!rack.is_running());
    }

    #[test]
    fn reader_error_is_visible_and_uses_common_cleanup() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        rack.start();
        let (sender, receiver) = mpsc::sync_channel(32);
        sender
            .send(Input::ReadError(io::Error::other(
                "injected stdin read failure",
            )))
            .unwrap();
        let cancellation = AtomicBool::new(false);
        let mut trace = Vec::new();
        let mut diagnostics = Vec::new();
        let error = run::<RecordingSender, _, _>(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            None,
            &mut trace,
            &mut diagnostics,
            &receiver,
            &cancellation,
        )
        .unwrap_err();
        assert!(error.to_string().contains("injected stdin read failure"));
        assert!(!rack.is_running());
        assert_eq!(rack.sample_time().completed_samples(), 0);
        drop(sender);

        let mut rack = build_rack(&fixture, false);
        rack.start();
        let (sender, receiver) = mpsc::sync_channel(32);
        drop(sender);
        let error = run::<RecordingSender, _, _>(
            &mut rack,
            SessionInit {
                patch: Some(fixture.as_path()),
                scope_preferences: None,
            },
            None,
            &mut Vec::new(),
            &mut Vec::new(),
            &receiver,
            &cancellation,
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("disconnected without sending EOF")
        );
        assert!(!rack.is_running());
    }

    #[test]
    fn watch_cursor_starts_now_and_off_releases_it() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        let mut watch = SessionView::default();
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut diagnostics = Vec::new();
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("watch on".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut watch,
        )
        .unwrap();
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("set clock_main bpm 90".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut watch,
        )
        .unwrap();
        flush_watch(&rack, &mut watch, &mut diagnostics).unwrap();
        let first = String::from_utf8(diagnostics.clone()).unwrap();
        assert!(first.contains("ParameterChanged"));
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("watch off".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut watch,
        )
        .unwrap();
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("set clock_main bpm 91".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut watch,
        )
        .unwrap();
        let before = diagnostics.len();
        flush_watch(&rack, &mut watch, &mut diagnostics).unwrap();
        assert_eq!(diagnostics.len(), before);
    }

    #[test]
    fn watch_gap_reports_current_state_recovery_without_advancing_music() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        let mut watch = SessionView {
            cursor: Some(rack.observe(oxurack::ObservationStart::Now).unwrap()),
            ..SessionView::default()
        };
        let mut oldest = rack
            .observe(oxurack::ObservationStart::OldestRetained)
            .unwrap();
        let initial = rack
            .read_observations(&mut oldest, NonZeroUsize::new(1024).unwrap())
            .unwrap();
        let base = initial.records.last().unwrap().sequence.get() + 1;
        let sample = rack.sample_time().completed_samples();
        let running = rack.is_running();

        for index in 0..1025 {
            let bpm = if index % 2 == 0 { 121.0 } else { 120.0 };
            rack.set_parameter("clock_main", "bpm", ParameterValue::Float(bpm))
                .unwrap();
        }

        let mut diagnostics = Vec::new();
        flush_watch(&rack, &mut watch, &mut diagnostics).unwrap();
        let output = String::from_utf8(diagnostics).unwrap();
        assert!(output.contains(&format!(
            "watch gap=[{base},{}); missing history cannot be reconstructed; inspect current state with status, cables, or label get <target> <kind>; use watch off then watch on to resume at now",
            base + 1
        )));
        assert_eq!(output.matches("seq=").count(), 32);
        assert!(output.contains(&format!("seq={} ", base + 1)));
        assert_eq!(rack.sample_time().completed_samples(), sample);
        assert_eq!(rack.is_running(), running);
    }

    #[test]
    fn failed_load_preserves_the_paused_owner_and_observation_position() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, false);
        rack.execute_command(&CoreCommand::SetParameter {
            module: "clock_main".into(),
            param: "bpm".into(),
            value: ParameterValue::Float(91.0),
        })
        .unwrap();
        let before_sample = rack.sample_time().completed_samples();
        let before_parameter = rack.parameter("clock_main", "bpm").unwrap();
        let mut cursor = rack.observe(oxurack::ObservationStart::Now).unwrap();
        let mut watch = SessionView::default();
        let mut session: Option<&mut playback::Session<RecordingSender>> = None;
        let mut trace = Vec::new();
        let mut diagnostics = Vec::new();

        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("load /definitely/missing/session-observation.ron".into()),
            &mut session,
            &mut trace,
            &mut diagnostics,
            &mut watch,
        )
        .unwrap();

        assert!(rack.has_patch());
        assert_eq!(rack.sample_time().completed_samples(), before_sample);
        assert_eq!(
            rack.parameter("clock_main", "bpm").unwrap(),
            before_parameter
        );
        assert!(
            rack.read_observations(&mut cursor, NonZeroUsize::new(8).unwrap())
                .unwrap()
                .records
                .is_empty()
        );
        assert!(
            String::from_utf8(diagnostics)
                .unwrap()
                .contains("load failed")
        );
    }

    #[test]
    fn restart_and_unload_drain_through_the_same_live_sender_session() {
        let fixture = patch_path("turing-machine-lfo.ron");
        let mut rack = build_rack(&fixture, true);
        rack.set_parameter(
            "tm_main",
            "write_mode",
            ParameterValue::String("force_one".into()),
        )
        .unwrap();
        let sent = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut session = playback::Session::new(RecordingSender {
            sent: Arc::clone(&sent),
        });
        let mut session_option = Some(&mut session);
        let mut trace = Vec::new();
        let mut diagnostics = Vec::new();
        let mut watch = SessionView::default();

        rack.start();
        for _ in 0..252 {
            tick_once(&mut rack, &mut session_option, &mut trace).unwrap();
        }
        rack.stop();
        let before_restart = sent.lock().unwrap().len();
        assert!(before_restart > 0);
        assert!(
            sent.lock()
                .unwrap()
                .iter()
                .any(|bytes| bytes[0] & 0xf0 == 0x90)
        );

        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("restart".into()),
            &mut session_option,
            &mut trace,
            &mut diagnostics,
            &mut watch,
        )
        .unwrap();
        assert!(sent.lock().unwrap().len() > before_restart);
        assert!(rack.scope().unwrap().records().next().is_none());

        rack.start();
        for _ in 0..252 {
            tick_once(&mut rack, &mut session_option, &mut trace).unwrap();
        }
        rack.stop();
        let before_unload = sent.lock().unwrap().len();
        handle_input_with_watch(
            &mut rack,
            Some(fixture.as_path()),
            Input::Line("unload".into()),
            &mut session_option,
            &mut trace,
            &mut diagnostics,
            &mut watch,
        )
        .unwrap();
        assert!(!rack.has_patch());
        assert!(sent.lock().unwrap().len() > before_unload);
        assert!(session_option.is_some());
    }

    #[test]
    fn successful_lifecycle_commands_retire_queued_cc_but_failed_load_keeps_epoch() {
        let config = super::super::config::UserConfig {
            mappings: vec![super::super::config::Mapping {
                channel: 1,
                cc: 0,
                module: "tm_main".into(),
                parameter: "inversion_probability".into(),
                value: super::super::config::Conversion::Float { min: 0.0, max: 1.0 },
            }],
            ..Default::default()
        };
        let patch = patch_path("turing-machine-lfo.ron");
        for command in [
            format!("load {}", patch.display()),
            "restart".to_owned(),
            "unload".to_owned(),
            "remove tm_main".to_owned(),
        ] {
            let mut rack = build_rack(&patch, false);
            let mut ingress = super::super::controller::fixture(&config.mappings);
            ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
            let epoch_before = ingress.epoch.load(Ordering::Acquire);
            let mut view = SessionView::from_rack(&mut rack, Some(patch.as_path()));
            let (result, _) = bounded_command(&mut rack, &patch, &command, &mut view);
            assert_eq!(result.unwrap().status, ReplyStatus::Ok, "{command}");

            // This is the exact post-command transition used by the owner loop.
            super::super::controller::advance_epoch(&ingress.epoch).unwrap();
            assert_eq!(ingress.epoch.load(Ordering::Acquire), epoch_before + 1);
            ingress.service_pending(&mut rack, &config, 8, || true);
            assert_eq!(ingress.retired.load(Ordering::Relaxed), 1, "{command}");
            assert_eq!(ingress.applied.load(Ordering::Relaxed), 0, "{command}");
            assert_eq!(rack.sample_time().completed_samples(), 0);
            ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
            if matches!(command.as_str(), "unload" | "remove tm_main") {
                let mut observation = rack.observe(oxurack::ObservationStart::Now).unwrap();
                ingress.service_pending(&mut rack, &config, 8, || true);
                assert_eq!(ingress.rejected.load(Ordering::Relaxed), 1, "{command}");
                assert_eq!(ingress.applied.load(Ordering::Relaxed), 0, "{command}");
                let page = rack
                    .read_observations(&mut observation, std::num::NonZeroUsize::new(8).unwrap())
                    .unwrap();
                assert!(!page.records.iter().any(|record| matches!(
                    &record.change,
                    oxurack::ObservationChange::Core(
                        oxurack_core::OwnedChange::ParameterChanged { .. }
                    )
                )));
            } else {
                ingress.service_pending(&mut rack, &config, 8, || true);
                assert_eq!(ingress.applied.load(Ordering::Relaxed), 1, "{command}");
                assert_eq!(
                    rack.parameter("tm_main", "inversion_probability").unwrap(),
                    oxurack::ParameterValue::Float(1.0),
                    "current selector resolves after {command}"
                );
            }
        }

        let mut rack = build_rack(&patch, false);
        let mut ingress = super::super::controller::fixture(&config.mappings);
        ingress.receive_bytes_for_test(&[0xb0, 0, 127]);
        let epoch_before = ingress.epoch.load(Ordering::Acquire);
        let mut view = SessionView::from_rack(&mut rack, Some(patch.as_path()));
        let (result, _) = bounded_command(
            &mut rack,
            &patch,
            "load /definitely/missing/slice03-controller-epoch.ron",
            &mut view,
        );
        assert!(match result {
            Ok(result) => result.status != ReplyStatus::Ok,
            Err(_) => true,
        });
        assert_eq!(ingress.epoch.load(Ordering::Acquire), epoch_before);
        ingress.service_pending(&mut rack, &config, 8, || true);
        assert_eq!(ingress.retired.load(Ordering::Relaxed), 0);
        assert_eq!(ingress.applied.load(Ordering::Relaxed), 1);
        assert_eq!(
            rack.parameter("tm_main", "inversion_probability").unwrap(),
            oxurack::ParameterValue::Float(1.0)
        );
    }
}
