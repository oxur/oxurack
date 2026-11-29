use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use reedline::{
    ColumnarMenu, Completer, CompletionResult, DefaultPrompt, DefaultPromptSegment, EditMode,
    Emacs, ExternalPrinter, FileBackedHistory, InputMode, KeyCode, KeyModifiers, MenuBuilder,
    Prompt, PromptEditMode, PromptHistorySearch, Reedline, ReedlineEvent, ReedlineMenu,
    ReedlineRawEvent, Signal, default_emacs_keybindings,
};

use super::completion::{self, CompletionSnapshot};
use super::protocol::{
    ControlMessage, DataMessage, FrameDecoder, FrontendMode, FrontendRequestId, MAX_CONTROL_FRAME,
    MAX_DATA_FRAME, MAX_INPUT_LINE, MAX_REASON, MAX_REPLY_TEXT, PROTOCOL_VERSION,
    RETAINED_OUTCOMES, bounded_format, bounded_text, encode_frame,
};
use super::scope_live::{ScopeMode, ScopeUpdate};

const IPC_POLL: Duration = Duration::from_millis(10);
const EDITOR_POLL: Duration = Duration::from_millis(20);
#[cfg(test)]
const HISTORY_CAPACITY: usize = 1000;
const RENDER_PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
const IO_QUEUE: usize = RETAINED_OUTCOMES;
const LINE_READ: usize = 512;

#[derive(Debug)]
struct HistoryFileError {
    operation: &'static str,
    path: std::path::PathBuf,
    source: Box<dyn std::error::Error>,
}

impl fmt::Display for HistoryFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "persistent editor history {} failed for {:?}: {}",
            self.operation, self.path, self.source
        )
    }
}

impl std::error::Error for HistoryFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

#[derive(Debug)]
struct EditorAndHistorySyncError {
    primary: Box<dyn std::error::Error>,
    sync: Box<dyn std::error::Error>,
}

impl fmt::Display for EditorAndHistorySyncError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}; persistent editor history sync also failed: {}",
            self.primary, self.sync
        )
    }
}

impl std::error::Error for EditorAndHistorySyncError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.primary.as_ref())
    }
}

struct LiveCompleter(Arc<Mutex<CompletionSnapshot>>);

impl Completer for LiveCompleter {
    fn complete(&mut self, line: &str, pos: usize) -> CompletionResult {
        let snapshot = self.0.lock().map_or_else(
            |_| CompletionSnapshot::default(),
            |snapshot| snapshot.clone(),
        );
        completion::complete(&snapshot, line, pos)
    }
}

enum WorkerEvent {
    Message(DataMessage),
}

#[derive(Debug, PartialEq, Eq)]
enum FrontendPayload {
    Line(String),
    Rejected(String),
}

#[derive(Debug)]
struct FrontendRequest {
    id: FrontendRequestId,
    payload: FrontendPayload,
}

#[derive(Debug)]
enum Admission {
    Submitted,
    Full(FrontendPayload),
    NotReady(FrontendPayload),
    Stopped(FrontendPayload),
}

#[derive(Default)]
struct ChildCreditBook {
    initialized: bool,
    stopped: bool,
    next_id: u64,
    active: BTreeSet<FrontendRequestId>,
    repaint: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl ChildCreditBook {
    fn initialize(&mut self, count: u8) -> io::Result<Option<Arc<dyn Fn() + Send + Sync>>> {
        if self.initialized || usize::from(count) != RETAINED_OUTCOMES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid initial frontend credit grant",
            ));
        }
        self.initialized = true;
        Ok(self.repaint.clone())
    }

    fn try_submit(
        &mut self,
        requests: &SyncSender<FrontendRequest>,
        payload: FrontendPayload,
    ) -> io::Result<Admission> {
        if self.stopped {
            return Ok(Admission::Stopped(payload));
        }
        if !self.initialized {
            return Ok(Admission::NotReady(payload));
        }
        if self.active.len() == RETAINED_OUTCOMES {
            return Ok(Admission::Full(payload));
        }
        let id = FrontendRequestId(
            self.next_id
                .checked_add(1)
                .ok_or_else(|| io::Error::other("frontend request identifier exhausted"))?,
        );
        let request = FrontendRequest { id, payload };
        match requests.try_send(request) {
            Ok(()) => {
                self.active.insert(id);
                self.next_id = id.0;
                Ok(Admission::Submitted)
            }
            Err(TrySendError::Full(request)) => Ok(Admission::Full(request.payload)),
            Err(TrySendError::Disconnected(request)) => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                format!(
                    "child IPC worker stopped before request {} admission",
                    request.id.0
                ),
            )),
        }
    }

    fn acknowledge(&mut self, id: FrontendRequestId) -> io::Result<()> {
        if !self.active.remove(&id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "parent acknowledged an unknown frontend request",
            ));
        }
        Ok(())
    }

    fn install_repaint(&mut self, repaint: Arc<dyn Fn() + Send + Sync>) {
        self.repaint = Some(repaint);
    }

    fn repaint_after_unlock(&self) -> Option<Arc<dyn Fn() + Send + Sync>> {
        self.repaint.clone()
    }

    fn is_ready(&self) -> bool {
        self.initialized && !self.stopped
    }

    fn is_full(&self) -> bool {
        self.active.len() == RETAINED_OUTCOMES
    }

    fn unresolved(&self) -> usize {
        self.active.len()
    }

    fn stop(&mut self) -> Option<Arc<dyn Fn() + Send + Sync>> {
        if self.stopped {
            return None;
        }
        self.stopped = true;
        self.repaint.clone()
    }
}

#[derive(Default)]
struct UrgentState {
    stop_admission: AtomicBool,
    interrupted: AtomicBool,
    shutdown: AtomicBool,
    failure: Mutex<Option<String>>,
    immediate_cancel: Mutex<Option<String>>,
    ordered_eof: AtomicBool,
}

impl UrgentState {
    fn fail(&self, message: fmt::Arguments<'_>) {
        self.stop_admission.store(true, Ordering::Release);
        self.shutdown.store(true, Ordering::Release);
        if let Ok(mut failure) = self.failure.lock()
            && failure.is_none()
        {
            *failure = Some(bounded_format(message, MAX_REASON));
        }
    }

    fn interrupt(&self) {
        self.stop_admission.store(true, Ordering::Release);
        self.interrupted.store(true, Ordering::Release);
        if let Ok(mut cancel) = self.immediate_cancel.lock()
            && cancel.is_none()
        {
            *cancel = Some("frontend_sigint".to_owned());
        }
    }

    fn failure(&self) -> Option<String> {
        self.failure.lock().ok().and_then(|failure| failure.clone())
    }
}

struct CreditAwareEmacs {
    inner: Emacs,
    credits: Arc<Mutex<ChildCreditBook>>,
}

impl EditMode for CreditAwareEmacs {
    fn parse_event(&mut self, event: ReedlineRawEvent) -> ReedlineEvent {
        let parsed = self.inner.parse_event(event);
        let full = self
            .credits
            .lock()
            .map_or(true, |credits| !credits.is_ready() || credits.is_full());
        gate_submit_event(parsed, full)
    }

    fn edit_mode(&self) -> PromptEditMode {
        self.inner.edit_mode()
    }
}

fn gate_submit_event(event: ReedlineEvent, full: bool) -> ReedlineEvent {
    if !full {
        return event;
    }
    match event {
        ReedlineEvent::Enter | ReedlineEvent::Submit | ReedlineEvent::SubmitOrNewline => {
            ReedlineEvent::None
        }
        ReedlineEvent::Multiple(events) => ReedlineEvent::Multiple(
            events
                .into_iter()
                .map(|event| gate_submit_event(event, true))
                .collect(),
        ),
        ReedlineEvent::UntilFound(events) => ReedlineEvent::UntilFound(
            events
                .into_iter()
                .map(|event| gate_submit_event(event, true))
                .collect(),
        ),
        other => other,
    }
}

struct CreditPrompt {
    base: DefaultPrompt,
    credits: Arc<Mutex<ChildCreditBook>>,
    scope: Arc<Mutex<ChildScopeSlot>>,
}

impl Prompt for CreditPrompt {
    fn render_prompt_left(&self) -> std::borrow::Cow<'_, str> {
        let base = self.base.render_prompt_left();
        let _ =
            super::ui_diagnostics::sample_geometry("stdin", std::io::stdin().as_fd().as_raw_fd());
        let _ =
            super::ui_diagnostics::sample_geometry("stderr", std::io::stderr().as_fd().as_raw_fd());
        let panel = self
            .scope
            .lock()
            .ok()
            .and_then(|slot| slot.latest.as_ref().and_then(format_scope_panel));
        if let Some(panel) = panel {
            super::ui_diagnostics::critical("scope_prompt_panel_requested", || {
                let bytes = panel.as_bytes();
                serde_json::json!({
                    "text": panel,
                    "byte_len": bytes.len(),
                    "lf_count": bytes.iter().filter(|byte| **byte == b'\n').count(),
                    "cr_count": bytes.iter().filter(|byte| **byte == b'\r').count(),
                    "tab_count": bytes.iter().filter(|byte| **byte == b'\t').count(),
                    "esc_count": bytes.iter().filter(|byte| **byte == 0x1b).count(),
                    "line_lengths": panel.lines().map(str::len).collect::<Vec<_>>(),
                    "stdin_geometry": super::ui_diagnostics::sample_geometry("stdin", std::io::stdin().as_fd().as_raw_fd()),
                    "stderr_geometry": super::ui_diagnostics::sample_geometry("stderr", std::io::stderr().as_fd().as_raw_fd()),
                })
            });
            return format!("{base}\n{panel}").into();
        }
        base
    }
    fn render_prompt_right(&self) -> std::borrow::Cow<'_, str> {
        self.base.render_prompt_right()
    }
    fn render_prompt_indicator(&self, _mode: PromptEditMode) -> std::borrow::Cow<'_, str> {
        if self
            .credits
            .lock()
            .is_ok_and(|credits| credits.is_ready() && !credits.is_full())
        {
            "[ready]> ".into()
        } else {
            "[busy; edit retained]> ".into()
        }
    }
    fn render_prompt_multiline_indicator(&self) -> std::borrow::Cow<'_, str> {
        self.base.render_prompt_multiline_indicator()
    }
    fn render_prompt_history_search_indicator(
        &self,
        search: PromptHistorySearch,
    ) -> std::borrow::Cow<'_, str> {
        self.base.render_prompt_history_search_indicator(search)
    }
}

struct ChildIo {
    requests: SyncSender<FrontendRequest>,
    controls: SyncSender<ControlMessage>,
    events: Receiver<WorkerEvent>,
    watches: Receiver<DataMessage>,
    snapshot: Arc<Mutex<Option<DataMessage>>>,
    scope: Arc<Mutex<ChildScopeSlot>>,
    notices: Receiver<String>,
    credits: Arc<Mutex<ChildCreditBook>>,
    urgent: Arc<UrgentState>,
    render_progress: RendererProgress,
    handle: Option<
        JoinHandle<(
            io::Result<()>,
            Option<super::ui_diagnostics::DiagnosticWarning>,
        )>,
    >,
}

struct IoWorkerChannels {
    requests: Receiver<FrontendRequest>,
    controls: Receiver<ControlMessage>,
    events: SyncSender<WorkerEvent>,
    watches: SyncSender<DataMessage>,
    snapshot: Arc<Mutex<Option<DataMessage>>>,
    scope: Arc<Mutex<ChildScopeSlot>>,
    notices: SyncSender<String>,
    credits: Arc<Mutex<ChildCreditBook>>,
    urgent: Arc<UrgentState>,
    render_progress: Arc<AtomicU64>,
}

struct RendererProgress {
    latest: Arc<AtomicU64>,
    last_published: u64,
    last_at: Option<Instant>,
}

impl RendererProgress {
    fn new(latest: Arc<AtomicU64>) -> Self {
        Self {
            latest,
            last_published: 0,
            last_at: None,
        }
    }

    fn publish(&mut self, now: Instant, initialized: bool, healthy: bool) -> io::Result<()> {
        if !initialized || !healthy {
            return Ok(());
        }
        if self
            .last_at
            .is_some_and(|last| now.saturating_duration_since(last) < RENDER_PROGRESS_INTERVAL)
        {
            return Ok(());
        }
        let next = self
            .last_published
            .checked_add(1)
            .ok_or_else(|| io::Error::other("renderer progress epoch exhausted"))?;
        self.latest.store(next, Ordering::Release);
        self.last_published = next;
        self.last_at = Some(now);
        super::ui_diagnostics::event(
            "renderer_progress_published",
            || serde_json::json!({"progress_epoch": next}),
        );
        Ok(())
    }
}

impl ChildIo {
    fn connect(
        directory: &Path,
        mode: FrontendMode,
        diagnostics_directory: Option<&Path>,
    ) -> io::Result<Self> {
        let data_path = directory.join("d");
        let control_path = directory.join("c");
        let mut data = connect_until(&data_path)?;
        let mut control = connect_until(&control_path)?;
        write_frame_blocking(
            &mut data,
            &DataMessage::Ready {
                version: PROTOCOL_VERSION,
                process_id: std::process::id(),
                mode,
            },
            MAX_DATA_FRAME,
        )?;
        write_frame_blocking(
            &mut control,
            &ControlMessage::Hello {
                version: PROTOCOL_VERSION,
                process_id: std::process::id(),
                mode,
            },
            MAX_CONTROL_FRAME,
        )?;
        data.set_nonblocking(true)?;
        control.set_nonblocking(true)?;

        let (request_tx, request_rx) = mpsc::sync_channel(RETAINED_OUTCOMES);
        let (control_tx, control_rx) = mpsc::sync_channel(64);
        let (event_tx, event_rx) = mpsc::sync_channel(IO_QUEUE);
        let (watch_tx, watch_rx) = mpsc::sync_channel(1);
        let snapshot = Arc::new(Mutex::new(None));
        let worker_snapshot = Arc::clone(&snapshot);
        let scope = Arc::new(Mutex::new(ChildScopeSlot::default()));
        let worker_scope = Arc::clone(&scope);
        let (notice_tx, notice_rx) = mpsc::sync_channel(1);
        let credits = Arc::new(Mutex::new(ChildCreditBook::default()));
        let urgent = Arc::new(UrgentState::default());
        let worker_credits = Arc::clone(&credits);
        let worker_urgent = Arc::clone(&urgent);
        let render_progress = Arc::new(AtomicU64::new(0));
        let worker_render_progress = Arc::clone(&render_progress);
        let worker_diagnostics_directory = diagnostics_directory.map(Path::to_path_buf);
        let handle = thread::Builder::new()
            .name("rack-live-child-ipc".to_owned())
            .spawn(move || {
                let setup = worker_diagnostics_directory
                    .as_deref()
                    .map_or(Ok(()), |path| {
                        super::ui_diagnostics::install(path, super::ui_diagnostics::Role::EditorIpc)
                    });
                let result = setup.and_then(|()| {
                    io_worker(
                        data,
                        control,
                        IoWorkerChannels {
                            requests: request_rx,
                            controls: control_rx,
                            events: event_tx.clone(),
                            watches: watch_tx,
                            snapshot: worker_snapshot,
                            scope: worker_scope,
                            notices: notice_tx,
                            credits: worker_credits,
                            urgent: worker_urgent.clone(),
                            render_progress: worker_render_progress,
                        },
                    )
                });
                if let Err(error) = &result {
                    worker_urgent.fail(format_args!("{error}"));
                }
                let warning = super::ui_diagnostics::finish();
                (result, warning)
            })?;
        Ok(Self {
            requests: request_tx,
            controls: control_tx,
            events: event_rx,
            watches: watch_rx,
            snapshot,
            scope,
            notices: notice_rx,
            credits,
            urgent,
            render_progress: RendererProgress::new(render_progress),
            handle: Some(handle),
        })
    }

    fn publish_renderer_progress(&mut self) -> io::Result<()> {
        let initialized = self
            .credits
            .lock()
            .map_err(|_| io::Error::other("child credit book poisoned"))?
            .initialized;
        let healthy =
            !self.urgent.shutdown.load(Ordering::Acquire) && self.urgent.failure().is_none();
        self.render_progress
            .publish(Instant::now(), initialized, healthy)?;
        Ok(())
    }

    fn try_submit(&self, payload: FrontendPayload) -> io::Result<Admission> {
        if matches!(&payload, FrontendPayload::Line(line) if line.len() > MAX_INPUT_LINE) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "input line exceeds 8192 bytes",
            ));
        }
        if matches!(&payload, FrontendPayload::Rejected(reason) if reason.len() > 1024) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "input rejection reason exceeds 1024 bytes",
            ));
        }
        try_submit_locked(&self.credits, &self.requests, payload)
    }

    fn stop_admission(&self) {
        self.urgent.stop_admission.store(true, Ordering::Release);
        let repaint = self
            .credits
            .lock()
            .ok()
            .and_then(|mut credits| credits.stop());
        if let Some(repaint) = repaint {
            repaint();
        }
    }

    fn cancel(&self, reason: &str) {
        self.stop_admission();
        let reason = bounded_reason(reason);
        if reason == "frontend_eof" {
            self.urgent.ordered_eof.store(true, Ordering::Release);
        } else if let Ok(mut cancel) = self.urgent.immediate_cancel.lock()
            && cancel.is_none()
        {
            *cancel = Some(reason);
        }
    }

    fn report_fatal(&self, reason: fmt::Arguments<'_>) -> io::Result<()> {
        let reason = bounded_format(reason, MAX_REASON);
        self.controls
            .try_send(ControlMessage::Fatal { reason })
            .map_err(|error| match error {
                TrySendError::Full(_) => io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "child fatal control queue is full",
                ),
                TrySendError::Disconnected(_) => io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "child fatal control queue is disconnected",
                ),
            })
    }

    fn stop_and_join(&mut self) -> io::Result<()> {
        drop(std::mem::replace(
            &mut self.events,
            mpsc::sync_channel(IO_QUEUE).1,
        ));
        drop(std::mem::replace(
            &mut self.watches,
            mpsc::sync_channel(1).1,
        ));
        self.urgent.shutdown.store(true, Ordering::Release);
        self.stop_admission();
        if let Some(handle) = self.handle.take() {
            let (result, warning) = handle
                .join()
                .map_err(|_| io::Error::other("child IPC worker panicked"))?;
            if let Some(warning) = warning {
                super::ui_diagnostics::defer(warning);
            }
            result?;
        }
        Ok(())
    }
}

fn try_submit_locked(
    book: &Arc<Mutex<ChildCreditBook>>,
    requests: &SyncSender<FrontendRequest>,
    payload: FrontendPayload,
) -> io::Result<Admission> {
    let mut credits = book
        .lock()
        .map_err(|_| io::Error::other("child credit book poisoned"))?;
    let admission = credits.try_submit(requests, payload)?;
    let repaint = matches!(&admission, Admission::Submitted)
        .then(|| credits.repaint_after_unlock())
        .flatten();
    drop(credits);
    if let Some(repaint) = repaint {
        repaint();
    }
    Ok(admission)
}

impl Drop for ChildIo {
    fn drop(&mut self) {
        let _ = self.stop_and_join();
    }
}

fn connect_until(path: &Path) -> io::Result<UnixStream> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match UnixStream::connect(path) {
            Ok(stream) => return Ok(stream),
            Err(error) if Instant::now() < deadline => {
                let _ = error;
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => return Err(error),
        }
    }
}

fn write_frame_blocking<T: serde::Serialize>(
    stream: &mut UnixStream,
    value: &T,
    maximum: usize,
) -> io::Result<()> {
    let frame = encode_frame(value, maximum)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    stream.write_all(&frame)?;
    stream.flush()
}

struct PendingFrame {
    frame: Vec<u8>,
    offset: usize,
}

fn io_worker(
    mut data: UnixStream,
    mut control: UnixStream,
    channels: IoWorkerChannels,
) -> io::Result<()> {
    let IoWorkerChannels {
        requests,
        controls,
        events,
        watches,
        snapshot,
        scope,
        notices,
        credits,
        urgent,
        render_progress,
    } = channels;
    let mut data_decoder = FrameDecoder::new(MAX_DATA_FRAME);
    let mut control_decoder = FrameDecoder::new(MAX_CONTROL_FRAME);
    let mut data_out = VecDeque::<PendingFrame>::new();
    let mut control_out = VecDeque::<PendingFrame>::new();
    let mut pending_progress = None;
    let mut latest_progress = 0u64;
    let mut sent_progress = 0u64;
    let mut pending_protected = VecDeque::<DataMessage>::with_capacity(IO_QUEUE);
    let mut pending_watch: Option<DataMessage> = None;
    let mut pending_request: Option<FrontendRequest> = None;
    let mut pending_cancel: Option<ControlMessage> = None;
    let mut outstanding = BTreeSet::new();
    let mut credits_initialized = false;
    let mut shutdown = false;
    let mut read_buf = [0u8; 8_192];

    loop {
        let _ =
            super::ui_diagnostics::sample_geometry("stdin", std::io::stdin().as_fd().as_raw_fd());
        let _ =
            super::ui_diagnostics::sample_geometry("stderr", std::io::stderr().as_fd().as_raw_fd());
        if urgent.shutdown.load(Ordering::Acquire) {
            shutdown = true;
        }
        let observed_progress = render_progress.load(Ordering::Acquire);
        if observed_progress > latest_progress {
            latest_progress = observed_progress;
        }
        if urgent.stop_admission.load(Ordering::Acquire)
            && let Ok(mut book) = credits.lock()
        {
            let _ = book.stop();
        }
        while pending_protected.front().is_some() {
            match events.try_send(WorkerEvent::Message(pending_protected.pop_front().unwrap())) {
                Ok(()) => {}
                Err(TrySendError::Full(WorkerEvent::Message(message))) => {
                    pending_protected.push_front(message);
                    break;
                }
                Err(TrySendError::Disconnected(_)) => {
                    urgent.fail(format_args!("frontend stopped receiving parent outcomes"));
                    shutdown = true;
                    break;
                }
            }
        }
        if let Some(message) = pending_watch.take() {
            match watches.try_send(message) {
                Ok(()) => {}
                Err(TrySendError::Full(message)) => pending_watch = Some(message),
                Err(TrySendError::Disconnected(_)) => {
                    urgent.fail(format_args!(
                        "frontend stopped receiving the pending watch page"
                    ));
                    shutdown = true;
                }
            }
        }
        let immediate_cancel = urgent
            .immediate_cancel
            .lock()
            .ok()
            .and_then(|mut cancel| cancel.take());
        if let Some(reason) = immediate_cancel {
            queue_frame(
                &mut control_out,
                &ControlMessage::Cancel { reason },
                MAX_CONTROL_FRAME,
            )?;
        }
        if urgent.ordered_eof.swap(false, Ordering::AcqRel) && pending_cancel.is_none() {
            pending_cancel = Some(ControlMessage::Cancel {
                reason: "frontend_eof".to_owned(),
            });
        }
        while let Ok(command) = controls.try_recv() {
            queue_frame(&mut control_out, &command, MAX_CONTROL_FRAME)?;
        }
        if pending_request.is_none() {
            match requests.try_recv() {
                Ok(request) => pending_request = Some(request),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {}
            }
        }
        if let Some(request) = pending_request.take() {
            let message = match request.payload {
                FrontendPayload::Line(line) => DataMessage::Request {
                    id: request.id,
                    line,
                },
                FrontendPayload::Rejected(reason) => DataMessage::InputRejected {
                    id: request.id,
                    reason,
                },
            };
            queue_frame(&mut data_out, &message, MAX_DATA_FRAME)?;
            outstanding.insert(request.id);
        }
        flush_control_outbox(
            &mut control,
            &mut control_out,
            &mut pending_progress,
            latest_progress,
            &mut sent_progress,
        )?;
        flush_outbox(&mut data, &mut data_out)?;
        if pending_cancel.is_some() && pending_request.is_none() && data_out.is_empty() {
            match requests.try_recv() {
                Ok(request) => pending_request = Some(request),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => {
                    queue_frame(
                        &mut control_out,
                        &pending_cancel.take().unwrap(),
                        MAX_CONTROL_FRAME,
                    )?;
                }
            }
        }

        match control.read(&mut read_buf) {
            Ok(0) if !shutdown => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "parent control socket closed",
                ));
            }
            Ok(count) => {
                for message in control_decoder
                    .push::<ControlMessage>(&read_buf[..count])
                    .map_err(|error| {
                        io::Error::new(io::ErrorKind::InvalidData, error.to_string())
                    })?
                {
                    match message {
                        ControlMessage::InitialCredits { count } if !credits_initialized => {
                            let repaint = credits
                                .lock()
                                .map_err(|_| io::Error::other("child credit book poisoned"))?
                                .initialize(count)?;
                            credits_initialized = true;
                            if let Some(repaint) = repaint {
                                repaint();
                            }
                        }
                        ControlMessage::PaintAck { id } if outstanding.remove(&id) => {
                            super::ui_diagnostics::critical(
                                "protected_paint_ack_accepted",
                                || serde_json::json!({"request_id": id.0}),
                            );
                            let repaint = {
                                let mut book = credits
                                    .lock()
                                    .map_err(|_| io::Error::other("child credit book poisoned"))?;
                                book.acknowledge(id)?;
                                book.repaint_after_unlock()
                            };
                            if let Some(repaint) = repaint {
                                repaint();
                            }
                        }
                        ControlMessage::PaintAck { .. } => {
                            return Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                "parent acknowledged an unknown frontend request",
                            ));
                        }
                        ControlMessage::Cancel { reason } => {
                            urgent.stop_admission.store(true, Ordering::Release);
                            if let Ok(mut book) = credits.lock() {
                                let _ = book.stop();
                            }
                            let _ = reason;
                        }
                        ControlMessage::StopAdmission => {
                            urgent.stop_admission.store(true, Ordering::Release);
                            if let Ok(mut book) = credits.lock() {
                                let _ = book.stop();
                            }
                        }
                        ControlMessage::Shutdown => {
                            urgent.stop_admission.store(true, Ordering::Release);
                            if let Ok(mut book) = credits.lock() {
                                let _ = book.stop();
                            }
                            shutdown = true;
                            urgent.shutdown.store(true, Ordering::Release);
                        }
                        ControlMessage::Fatal { reason } => {
                            urgent.fail(format_args!("{reason}"));
                            shutdown = true;
                        }
                        ControlMessage::Hello { .. }
                        | ControlMessage::InitialCredits { .. }
                        | ControlMessage::RenderProgress { .. }
                        | ControlMessage::WatchAck => {
                            return Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                "invalid control-channel message",
                            ));
                        }
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
        match data.read(&mut read_buf) {
            Ok(0) if !shutdown => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "parent data socket closed",
                ));
            }
            Ok(count) => {
                for message in data_decoder
                    .push::<DataMessage>(&read_buf[..count])
                    .map_err(|error| {
                        io::Error::new(io::ErrorKind::InvalidData, error.to_string())
                    })?
                {
                    match message {
                        DataMessage::Notice { text } if text.len() <= MAX_REPLY_TEXT => {
                            notices.try_send(text).map_err(|error| {
                                io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    format!("startup notice channel unavailable: {error}"),
                                )
                            })?;
                        }
                        DataMessage::Protected {
                            ref text,
                            ref scope_fence,
                            ..
                        } if text.len() <= MAX_REPLY_TEXT => {
                            if let Some(fence) = scope_fence.as_ref() {
                                if serde_json::to_vec(&message)
                                    .map_err(|error| {
                                        io::Error::new(
                                            io::ErrorKind::InvalidData,
                                            error.to_string(),
                                        )
                                    })?
                                    .len()
                                    > MAX_REPLY_TEXT
                                {
                                    return Err(io::Error::new(
                                        io::ErrorKind::InvalidData,
                                        "protected text and Scope fence exceed 16384 serialized bytes",
                                    ));
                                }
                                apply_scope_message(&scope, fence.clone())?;
                                repaint_scope(&credits)?;
                            }
                            if pending_protected.len() == RETAINED_OUTCOMES {
                                return Err(io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    "protected outcome retention exceeded 32",
                                ));
                            }
                            pending_protected.push_back(message);
                        }
                        DataMessage::WatchPage { ref text, .. } if text.len() <= MAX_REPLY_TEXT => {
                            if pending_watch.replace(message).is_some() {
                                return Err(io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    "parent sent a second watch page before watch ACK",
                                ));
                            }
                        }
                        DataMessage::ScopeUpdate { ref update } => {
                            if serde_json::to_vec(&message)
                                .map_err(|error| {
                                    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
                                })?
                                .len()
                                > MAX_REPLY_TEXT
                            {
                                return Err(io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    "Scope update exceeds 16384 serialized bytes",
                                ));
                            }
                            apply_scope_message(&scope, update.clone())?;
                            repaint_scope(&credits)?;
                        }
                        DataMessage::Snapshot { .. } => {
                            if serde_json::to_vec(&message)
                                .map_err(|error| {
                                    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
                                })?
                                .len()
                                > MAX_REPLY_TEXT
                            {
                                return Err(io::Error::new(
                                    io::ErrorKind::InvalidData,
                                    "completion snapshot exceeds 16384 serialized bytes",
                                ));
                            }
                            let mut slot = snapshot.lock().map_err(|_| {
                                io::Error::other("completion snapshot slot poisoned")
                            })?;
                            let newer = match (slot.as_ref(), &message) {
                                (
                                    Some(DataMessage::Snapshot {
                                        generation: old, ..
                                    }),
                                    DataMessage::Snapshot {
                                        generation: new, ..
                                    },
                                ) => new >= old,
                                (None, DataMessage::Snapshot { .. }) => true,
                                _ => false,
                            };
                            if newer {
                                *slot = Some(message);
                            }
                        }
                        _ => {
                            return Err(io::Error::new(
                                io::ErrorKind::InvalidData,
                                "unexpected or oversized parent data message",
                            ));
                        }
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
        if shutdown
            && pending_protected.is_empty()
            && pending_watch.is_none()
            && data_out.is_empty()
            && control_out.is_empty()
        {
            return Ok(());
        }
        thread::sleep(IPC_POLL);
    }
}

fn queue_frame<T: serde::Serialize>(
    outbox: &mut VecDeque<PendingFrame>,
    value: &T,
    maximum: usize,
) -> io::Result<()> {
    if outbox.len() >= RETAINED_OUTCOMES + 2 {
        return Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "child IPC outbox is full",
        ));
    }
    let frame = encode_frame(value, maximum)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    outbox.push_back(PendingFrame { frame, offset: 0 });
    Ok(())
}

fn flush_outbox(stream: &mut UnixStream, outbox: &mut VecDeque<PendingFrame>) -> io::Result<()> {
    let mut written = 0usize;
    while written < 64 * 1024 {
        let Some(front) = outbox.front_mut() else {
            break;
        };
        match stream.write(&front.frame[front.offset..]) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "child IPC write returned zero",
                ));
            }
            Ok(count) => {
                written += count;
                front.offset += count;
                if front.offset == front.frame.len() {
                    outbox.pop_front();
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn flush_control_outbox(
    stream: &mut UnixStream,
    control_out: &mut VecDeque<PendingFrame>,
    pending_progress: &mut Option<(PendingFrame, u64)>,
    latest_progress: u64,
    sent_progress: &mut u64,
) -> io::Result<()> {
    if pending_progress
        .as_ref()
        .is_some_and(|(frame, _)| frame.offset > 0)
    {
        let complete = flush_one_frame(stream, &mut pending_progress.as_mut().unwrap().0)?;
        if !complete {
            return Ok(());
        }
        *sent_progress = pending_progress.take().unwrap().1;
    }

    flush_outbox(stream, control_out)?;
    if !control_out.is_empty() || latest_progress <= *sent_progress {
        return Ok(());
    }

    let replace = pending_progress
        .as_ref()
        .is_none_or(|(_, epoch)| *epoch < latest_progress);
    if replace {
        let frame = encode_frame(
            &ControlMessage::RenderProgress {
                epoch: latest_progress,
            },
            MAX_CONTROL_FRAME,
        )
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
        *pending_progress = Some((PendingFrame { frame, offset: 0 }, latest_progress));
    }
    let complete = flush_one_frame(stream, &mut pending_progress.as_mut().unwrap().0)?;
    if complete {
        *sent_progress = pending_progress.take().unwrap().1;
    }
    Ok(())
}

fn flush_one_frame(stream: &mut UnixStream, frame: &mut PendingFrame) -> io::Result<bool> {
    let mut written = 0usize;
    while written < 64 * 1024 {
        match stream.write(&frame.frame[frame.offset..]) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "child IPC write returned zero",
                ));
            }
            Ok(count) => {
                written += count;
                frame.offset += count;
                if frame.offset == frame.frame.len() {
                    return Ok(true);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(frame.offset == frame.frame.len())
}

fn bounded_reason(reason: &str) -> String {
    bounded_text(reason, MAX_REASON)
}

pub(super) fn run_worker(
    directory: &Path,
    mode: FrontendMode,
    history_capacity: usize,
    history_file: Option<std::path::PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    run_worker_with_diagnostics(directory, mode, history_capacity, history_file, None)
}

pub(super) fn run_worker_with_diagnostics(
    directory: &Path,
    mode: FrontendMode,
    history_capacity: usize,
    history_file: Option<std::path::PathBuf>,
    diagnostics_directory: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(diagnostics_directory) = diagnostics_directory {
        super::ui_diagnostics::install(
            diagnostics_directory,
            super::ui_diagnostics::Role::EditorMain,
        )?;
    }
    let metadata = fs::metadata(directory)?;
    if !metadata.is_dir() {
        return Err("editor worker path is not a directory".into());
    }
    let mut io = ChildIo::connect(directory, mode, diagnostics_directory)?;
    let interrupt = Arc::clone(&io.urgent);
    if let Err(error) = ctrlc::try_set_handler(move || interrupt.interrupt()) {
        io.cancel("frontend_signal_setup_error");
        let _ = io.report_fatal(format_args!(
            "could not install frontend SIGINT handler: {error}"
        ));
        let worker_result = io.stop_and_join();
        return match worker_result {
            Ok(()) => Err(Box::new(error)),
            Err(worker) => Err(Box::new(io::Error::other(bounded_format(
                format_args!(
                    "could not install frontend SIGINT handler: {error}; IPC cleanup failed: {worker}"
                ),
                MAX_REASON,
            )))),
        };
    }
    let frontend_result = match mode {
        FrontendMode::Tty => run_tty(&mut io, history_capacity, history_file),
        FrontendMode::Pipe => run_pipe(&mut io),
    };
    if let Err(error) = &frontend_result {
        io.cancel("frontend_error");
        if io.urgent.failure().is_none()
            && let Err(report_error) = io.report_fatal(format_args!("{error}"))
        {
            let _ = report_error;
        }
    }
    let worker_result = io.stop_and_join();
    let unresolved = io
        .credits
        .lock()
        .map_or(RETAINED_OUTCOMES, |credits| credits.unresolved());
    let worker_result = match (worker_result, unresolved) {
        (Ok(()), 0) => Ok(()),
        (Ok(()), count) => Err(io::Error::other(bounded_format(
            format_args!("{count} submitted request IDs had unknown delivery at frontend shutdown"),
            MAX_REASON,
        ))),
        (Err(error), 0) => Err(error),
        (Err(error), count) => Err(io::Error::other(bounded_format(
            format_args!(
                "{error}; {count} submitted request IDs had unknown delivery at frontend shutdown"
            ),
            MAX_REASON,
        ))),
    };
    match (frontend_result, worker_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) => Err(error),
        (Ok(()), Err(error)) => Err(Box::new(error)),
        (Err(frontend), Err(worker)) => Err(Box::new(io::Error::other(bounded_format(
            format_args!("{frontend}; IPC worker cleanup failed: {worker}"),
            MAX_REASON,
        )))),
    }
}

fn run_pipe(ipc: &mut ChildIo) -> Result<(), Box<dyn std::error::Error>> {
    let stdin = std::io::stdin();
    let mut stdout = io::stderr().lock();
    let mut input_eof = false;
    let mut admission_stopped = false;
    let mut end_sent = false;
    let mut pending_payload = None;
    let mut ack_pending = VecDeque::new();
    let mut watch_ack_pending = false;
    let mut parser = PipeInput::new();
    let mut scope_revision = 0u64;
    loop {
        if let Some((revision, panel)) = current_scope_panel(&ipc.scope)?
            && revision > scope_revision
        {
            writeln!(stdout, "{panel}")?;
            stdout.flush()?;
            scope_revision = revision;
        }
        while let Ok(text) = ipc.notices.try_recv() {
            writeln!(stdout, "{text}")?;
            stdout.flush()?;
        }
        while let Ok(event) = ipc.events.try_recv() {
            match event {
                WorkerEvent::Message(message) => match message {
                    DataMessage::Notice { .. } => {
                        return Err("startup notice entered the protected outcome queue".into());
                    }
                    DataMessage::Protected { id, text, .. } => {
                        if let Some((revision, panel)) = current_scope_panel(&ipc.scope)?
                            && revision > scope_revision
                        {
                            writeln!(stdout, "{panel}")?;
                            stdout.flush()?;
                            scope_revision = revision;
                        }
                        if text.len() > MAX_REPLY_TEXT {
                            return Err("protected reply exceeds 16384 bytes".into());
                        }
                        writeln!(stdout, "{text}")?;
                        stdout.flush()?;
                        ack_pending.push_back(id);
                    }
                    DataMessage::Request { .. }
                    | DataMessage::InputRejected { .. }
                    | DataMessage::Ready { .. }
                    | DataMessage::WatchPage { .. }
                    | DataMessage::Snapshot { .. }
                    | DataMessage::ScopeUpdate { .. } => {
                        return Err(
                            "unexpected parent data message in protected outcome queue".into()
                        );
                    }
                },
            }
        }
        while let Ok(message) = ipc.watches.try_recv() {
            match message {
                DataMessage::WatchPage { text, .. } => {
                    writeln!(stdout, "{text}")?;
                    stdout.flush()?;
                    watch_ack_pending = true;
                }
                _ => return Err("unexpected parent data message in watch queue".into()),
            }
        }
        if let Ok(mut slot) = ipc.snapshot.lock() {
            let _ = slot.take();
        }
        if let Some(message) = ipc.urgent.failure() {
            return Err(message.into());
        }
        if ipc.urgent.stop_admission.load(Ordering::Acquire) {
            admission_stopped = true;
            pending_payload = None;
            parser.discard_unsubmitted();
        }
        while let Some(id) = ack_pending.front().copied() {
            match ipc.controls.try_send(ControlMessage::PaintAck { id }) {
                Ok(()) => {
                    super::ui_diagnostics::critical(
                        "protected_paint_ack_queued",
                        || serde_json::json!({"request_id": id.0}),
                    );
                    ack_pending.pop_front();
                }
                Err(TrySendError::Full(_)) => break,
                Err(TrySendError::Disconnected(_)) => {
                    return Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "child IPC worker stopped before paint ACK",
                    )
                    .into());
                }
            }
        }
        if watch_ack_pending {
            match ipc.controls.try_send(ControlMessage::WatchAck) {
                Ok(()) => watch_ack_pending = false,
                Err(TrySendError::Full(_)) => {}
                Err(TrySendError::Disconnected(_)) => {
                    return Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "child IPC worker stopped before watch ACK",
                    )
                    .into());
                }
            }
        }
        if let Some(payload) = pending_payload.take() {
            match ipc.try_submit(payload)? {
                Admission::Submitted => {}
                Admission::Full(payload) | Admission::NotReady(payload) => {
                    pending_payload = Some(payload)
                }
                Admission::Stopped(_) => admission_stopped = true,
            }
        }
        if !admission_stopped
            && pending_payload.is_none()
            && let Some(payload) = parser.next_line()
        {
            match ipc.try_submit(payload)? {
                Admission::Submitted => {}
                Admission::Full(payload) | Admission::NotReady(payload) => {
                    pending_payload = Some(payload)
                }
                Admission::Stopped(_) => admission_stopped = true,
            }
        }
        if !admission_stopped && pending_payload.is_none() && input_eof && !end_sent {
            if let Some(payload) = parser.final_line() {
                pending_payload = Some(payload);
            } else {
                ipc.cancel("frontend_eof");
                end_sent = true;
            }
        }
        if !admission_stopped && pending_payload.is_none() && !input_eof && parser.chunk_consumed()
        {
            let mut fds = [PollFd::new(
                stdin.as_fd(),
                PollFlags::POLLIN | PollFlags::POLLHUP,
            )];
            match poll(&mut fds, PollTimeout::from(20u16)) {
                Ok(_)
                    if fds[0].revents().is_some_and(|flags| {
                        flags.intersects(PollFlags::POLLIN | PollFlags::POLLHUP)
                    }) =>
                {
                    match (&stdin).read(&mut parser.chunk) {
                        Ok(0) => {
                            input_eof = true;
                            parser.eof = true;
                        }
                        Ok(count) => {
                            parser.length = count;
                            parser.cursor = 0;
                        }
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                        Err(error) => {
                            ipc.cancel(&format!("frontend_read_error: {error}"));
                            return Err(error.into());
                        }
                    }
                }
                Ok(_) => {}
                Err(nix::errno::Errno::EINTR) => {}
                Err(error) => {
                    return Err(io::Error::other(format!("stdin poll failed: {error}")).into());
                }
            }
        }
        if let Err(error) = ipc.publish_renderer_progress() {
            return Err(error.into());
        }
        if ipc.urgent.shutdown.load(Ordering::Acquire)
            && ack_pending.is_empty()
            && !watch_ack_pending
            && pending_payload.is_none()
        {
            return Ok(());
        }
    }
}

fn finish_pipe_line(line: &mut Vec<u8>, oversized: &mut bool) -> FrontendPayload {
    let payload = if *oversized {
        FrontendPayload::Rejected("input line exceeds 8192 bytes".to_owned())
    } else {
        let bytes = line.strip_suffix(b"\r").unwrap_or(line);
        match std::str::from_utf8(bytes) {
            Ok(value) => FrontendPayload::Line(value.to_owned()),
            Err(_) => FrontendPayload::Rejected("input line is not valid UTF-8".to_owned()),
        }
    };
    line.clear();
    *oversized = false;
    payload
}

struct PipeInput {
    chunk: [u8; LINE_READ],
    length: usize,
    cursor: usize,
    line: Vec<u8>,
    oversized: bool,
    eof: bool,
    final_line_sent: bool,
}

impl PipeInput {
    fn new() -> Self {
        Self {
            chunk: [0; LINE_READ],
            length: 0,
            cursor: 0,
            line: Vec::with_capacity(MAX_INPUT_LINE),
            oversized: false,
            eof: false,
            final_line_sent: false,
        }
    }

    fn chunk_consumed(&self) -> bool {
        self.cursor == self.length
    }

    fn next_line(&mut self) -> Option<FrontendPayload> {
        while self.cursor < self.length {
            let byte = self.chunk[self.cursor];
            self.cursor += 1;
            if byte == b'\n' {
                return Some(finish_pipe_line(&mut self.line, &mut self.oversized));
            }
            if !self.oversized {
                if self.line.len() == MAX_INPUT_LINE {
                    self.line.clear();
                    self.oversized = true;
                } else {
                    self.line.push(byte);
                }
            }
        }
        None
    }

    fn final_line(&mut self) -> Option<FrontendPayload> {
        if !self.eof || self.final_line_sent {
            return None;
        }
        self.final_line_sent = true;
        if self.line.is_empty() && !self.oversized {
            None
        } else {
            Some(finish_pipe_line(&mut self.line, &mut self.oversized))
        }
    }

    fn discard_unsubmitted(&mut self) {
        self.cursor = self.length;
        self.line.clear();
        self.oversized = false;
        self.final_line_sent = true;
    }
}

#[derive(Default)]
struct ChildScopeSlot {
    latest: Option<ScopeUpdate>,
    highest_image_id: u64,
}

fn apply_scope_message(slot: &Arc<Mutex<ChildScopeSlot>>, update: ScopeUpdate) -> io::Result<bool> {
    let revision = update.revision;
    let image_id = update.image.as_ref().map(|image| image.id);
    super::ui_diagnostics::critical("scope_received", || {
        serde_json::json!({
            "revision": revision,
            "image_id": image_id,
            "captured_sample": update.image.as_ref().map(|image| image.captured_sample),
            "captured_epoch": update.image.as_ref().map(|image| image.captured_epoch),
            "current_epoch": update.current_epoch,
            "first_record": update.image.as_ref().map(|image| image.first_record),
            "current_first_record": update.current_first_record,
            "mode": update.mode,
            "boundary_reason": update.boundary_reason,
            "body": update.image.as_ref().map(|image| image.body.as_str()),
        })
    });
    let mut slot = slot
        .lock()
        .map_err(|_| io::Error::other("Scope update slot poisoned"))?;
    let previous_revision = slot.latest.as_ref().map(|current| current.revision);
    let result = apply_scope_update(&mut slot, update);
    drop(slot);
    super::ui_diagnostics::critical("scope_apply_result", || {
        serde_json::json!({
            "revision": revision,
            "image_id": image_id,
            "result": match &result {
                Ok(true) => "accepted",
                Ok(false) if previous_revision.is_some_and(|previous| revision < previous) => "stale",
                Ok(false) => "duplicate",
                Err(_) => "rejected",
            },
            "reason": result.as_ref().err().map(ToString::to_string),
        })
    });
    result
}

fn apply_scope_update(slot: &mut ChildScopeSlot, update: ScopeUpdate) -> io::Result<bool> {
    match (update.mode, update.image.as_ref()) {
        (ScopeMode::Off, None) | (ScopeMode::Live, _) | (ScopeMode::Frozen, Some(_)) => {}
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid Scope mode/image combination",
            ));
        }
    }
    if let Some(image) = update.image.as_ref() {
        image
            .validate()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let panel = format_scope_panel(&update).expect("non-off Scope update has a panel");
        let lines = panel.lines().count();
        if lines > 83
            || panel.len() > 12_800
            || panel
                .lines()
                .any(|line| line.len() > 80 || !line.is_ascii())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Scope pane exceeds its total geometry",
            ));
        }
    }
    if let Some(current) = slot.latest.as_ref() {
        if update.revision < current.revision {
            return Ok(false);
        }
        if update.revision == current.revision {
            if update == *current {
                return Ok(false);
            }
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "conflicting Scope updates share a revision",
            ));
        }
    }
    if let Some(image) = update.image.as_ref() {
        if image.id < slot.highest_image_id {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Scope image identifier regressed",
            ));
        }
        if image.id == slot.highest_image_id {
            let same_image = slot
                .latest
                .as_ref()
                .and_then(|current| current.image.as_ref())
                == Some(image);
            if !same_image {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "conflicting Scope image identifier",
                ));
            }
        } else {
            slot.highest_image_id = image.id;
        }
    }
    slot.latest = Some(update);
    Ok(true)
}

fn format_scope_panel(update: &ScopeUpdate) -> Option<String> {
    if update.mode == ScopeMode::Off {
        return None;
    }
    let image = update.image.as_ref();
    let mode = match update.mode {
        ScopeMode::Off => "off",
        ScopeMode::Live => "live",
        ScopeMode::Frozen => "frozen",
    };
    let stale = image.is_some_and(|image| image.captured_epoch != update.current_epoch);
    let image_id = image.map_or(0, |image| image.id);
    let captured_sample = image.map_or(0, |image| image.captured_sample);
    let captured_epoch = image.map_or(update.current_epoch, |image| image.captured_epoch);
    let mut panel = format!(
        "scope mode={mode} revision={} image_id={image_id}\nsample={captured_sample} captured_epoch={captured_epoch}\nepoch={} cut={} why={} stale={stale}\n",
        update.revision,
        update.current_epoch,
        update.current_first_record,
        update.boundary_reason.as_str(),
    );
    if let Some(image) = image {
        panel.push_str(&image.body);
    } else {
        panel.push_str("Scope awaiting capture\n");
    }
    Some(panel)
}

fn current_scope_panel(scope: &Arc<Mutex<ChildScopeSlot>>) -> io::Result<Option<(u64, String)>> {
    let slot = scope
        .lock()
        .map_err(|_| io::Error::other("Scope update slot poisoned"))?;
    Ok(slot.latest.as_ref().map(|update| {
        let panel = format_scope_panel(update)
            .unwrap_or_else(|| format!("scope mode=off revision={}", update.revision));
        (update.revision, panel)
    }))
}

fn repaint_scope(credits: &Arc<Mutex<ChildCreditBook>>) -> io::Result<()> {
    let repaint = credits
        .lock()
        .map_err(|_| io::Error::other("child credit book poisoned"))?
        .repaint_after_unlock();
    super::ui_diagnostics::event("scope_repaint_requested", || serde_json::json!({}));
    if let Some(repaint) = repaint {
        repaint();
    }
    Ok(())
}

struct TtyCallback {
    sender: mpsc::SyncSender<String>,
    requests: SyncSender<FrontendRequest>,
    events: Receiver<WorkerEvent>,
    watches: Receiver<DataMessage>,
    notices: Receiver<String>,
    pending_notice: Option<String>,
    controls: SyncSender<ControlMessage>,
    credits: Arc<Mutex<ChildCreditBook>>,
    urgent: Arc<UrgentState>,
    progress: RendererProgress,
    pending_line: Arc<Mutex<Option<String>>>,
    pending_protected: VecDeque<DataMessage>,
    pending_watch: Option<DataMessage>,
    watch_ack_pending: bool,
    previous_ids: Vec<FrontendRequestId>,
    failed: bool,
    completion_state: Arc<Mutex<CompletionSnapshot>>,
    snapshot_slot: Arc<Mutex<Option<DataMessage>>>,
}

impl TtyCallback {
    fn idle(&mut self) {
        if self.failed {
            return;
        }
        let initialized = match self.credits.lock() {
            Ok(credits) => credits.initialized,
            Err(_) => {
                self.urgent.fail(format_args!(
                    "child credit book poisoned during renderer progress"
                ));
                self.failed = true;
                return;
            }
        };
        let healthy =
            !self.urgent.shutdown.load(Ordering::Acquire) && self.urgent.failure().is_none();
        if let Err(error) = self.progress.publish(Instant::now(), initialized, healthy) {
            self.urgent.fail(format_args!("{error}"));
            self.failed = true;
            return;
        }
        if self.urgent.stop_admission.load(Ordering::Acquire)
            && let Ok(mut credits) = self.credits.lock()
            && let Some(repaint) = credits.stop()
        {
            repaint();
        }
        if let Ok(mut pending) = self.pending_line.lock()
            && let Some(line) = pending.take()
        {
            match try_submit_locked(&self.credits, &self.requests, FrontendPayload::Line(line)) {
                Ok(Admission::Submitted) => {}
                Ok(Admission::Full(
                    FrontendPayload::Line(line) | FrontendPayload::Rejected(line),
                )) => *pending = Some(line),
                Ok(Admission::NotReady(
                    FrontendPayload::Line(line) | FrontendPayload::Rejected(line),
                )) => *pending = Some(line),
                Ok(Admission::Stopped(_)) => self
                    .urgent
                    .fail(format_args!("editor stopped with an unsubmitted line")),
                Err(error) => self.urgent.fail(format_args!("{error}")),
            }
        }
        if self.urgent.failure().is_some() || self.urgent.shutdown.load(Ordering::Acquire) {
            self.failed = true;
        }
        if self.pending_notice.is_none() {
            self.pending_notice = self.notices.try_recv().ok();
        }
        if let Some(text) = self.pending_notice.take() {
            match self.sender.try_send(text.clone()) {
                Ok(()) => {}
                Err(TrySendError::Full(_)) => self.pending_notice = Some(text),
                Err(TrySendError::Disconnected(_)) => {
                    self.failed = true;
                    return;
                }
            }
        }
        while let Some(id) = self.previous_ids.first().copied() {
            match self.controls.try_send(ControlMessage::PaintAck { id }) {
                Ok(()) => {
                    super::ui_diagnostics::critical(
                        "protected_paint_ack_queued",
                        || serde_json::json!({"request_id": id.0}),
                    );
                    self.previous_ids.remove(0);
                }
                Err(TrySendError::Full(_)) => return,
                Err(TrySendError::Disconnected(_)) => {
                    self.urgent
                        .fail(format_args!("child IPC worker stopped before paint ACK"));
                    self.failed = true;
                    return;
                }
            }
        }
        if self.watch_ack_pending {
            match self.controls.try_send(ControlMessage::WatchAck) {
                Ok(()) => self.watch_ack_pending = false,
                Err(TrySendError::Full(_)) => return,
                Err(TrySendError::Disconnected(_)) => {
                    self.urgent
                        .fail(format_args!("child IPC worker stopped before watch ACK"));
                    self.failed = true;
                    return;
                }
            }
        }
        while let Ok(event) = self.events.try_recv() {
            match event {
                WorkerEvent::Message(message @ DataMessage::Protected { .. }) => {
                    if self.pending_protected.len() < RETAINED_OUTCOMES {
                        self.pending_protected.push_back(message);
                    } else {
                        self.failed = true;
                        return;
                    }
                }
                WorkerEvent::Message(
                    DataMessage::Ready { .. }
                    | DataMessage::Request { .. }
                    | DataMessage::InputRejected { .. }
                    | DataMessage::Notice { .. }
                    | DataMessage::WatchPage { .. }
                    | DataMessage::Snapshot { .. }
                    | DataMessage::ScopeUpdate { .. },
                ) => self.failed = true,
            }
        }
        if let Ok(mut slot) = self.snapshot_slot.lock()
            && let Some(DataMessage::Snapshot {
                generation,
                commands,
                modules,
                cables,
                notes,
                truncated,
            }) = slot.take()
            && let Ok(mut snapshot) = self.completion_state.lock()
            && generation >= snapshot.generation
        {
            *snapshot = CompletionSnapshot {
                generation,
                commands,
                modules,
                cables,
                notes,
                truncated,
            };
        }
        while let Ok(message) = self.watches.try_recv() {
            self.pending_watch = Some(match self.pending_watch.take() {
                Some(previous) => merge_watch_pages(previous, message),
                None => message,
            });
        }
        if let Some(message) = self.pending_protected.pop_front() {
            let retry = message.clone();
            if let DataMessage::Protected { id, text, .. } = message {
                let rendered = nonempty_reply(text);
                match self.sender.try_send(rendered) {
                    Ok(()) if id.0 != 0 => self.previous_ids.push(id),
                    Ok(()) => {}
                    Err(TrySendError::Full(_)) => {
                        self.pending_protected.push_front(retry);
                    }
                    Err(TrySendError::Disconnected(_)) => self.failed = true,
                }
            }
        }
        if let Some(message) = self.pending_watch.take() {
            let retry = message.clone();
            let rendered = match message {
                DataMessage::WatchPage { text, omitted, .. } => match omitted {
                    Some((from, through)) => format!(
                        "watch omitted seq=[{from},{through}); inspect state with status, cables, or label get; use watch off/on to resume\n{text}"
                    ),
                    None => text,
                },
                _ => String::new(),
            };
            if !rendered.is_empty() {
                match self.sender.try_send(rendered.clone()) {
                    Ok(()) => self.watch_ack_pending = true,
                    Err(TrySendError::Full(_)) => {
                        self.pending_watch = Some(retry);
                    }
                    Err(TrySendError::Disconnected(_)) => self.failed = true,
                }
            }
        }
    }
}

fn merge_watch_pages(previous: DataMessage, latest: DataMessage) -> DataMessage {
    match (previous, latest) {
        (
            DataMessage::WatchPage {
                from: old_from,
                through: old_through,
                omitted: old_omitted,
                ..
            },
            DataMessage::WatchPage {
                from,
                through,
                omitted,
                text,
            },
        ) => {
            if old_from == 0 && old_through == 0 && old_omitted.is_none() {
                return DataMessage::WatchPage {
                    from,
                    through,
                    omitted,
                    text,
                };
            }
            let mut gap_start = old_omitted.map_or(old_from, |(start, _)| start);
            let mut gap_end = old_through.max(from);
            if let Some((start, end)) = omitted {
                gap_start = gap_start.min(start);
                gap_end = gap_end.max(end);
            }
            DataMessage::WatchPage {
                from,
                through,
                omitted: Some((gap_start, gap_end)),
                text,
            }
        }
        (_, latest) => latest,
    }
}

fn nonempty_reply(text: String) -> String {
    if text.trim().is_empty() {
        "rack-live: command completed".to_owned()
    } else {
        text
    }
}

fn run_tty(
    io: &mut ChildIo,
    history_capacity: usize,
    history_file: Option<std::path::PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let printer = ExternalPrinter::<String>::new(2);
    let sender = printer.sender();
    let (shutdown_tx, shutdown_rx) = mpsc::sync_channel(1);
    let break_signal = Arc::new(AtomicBool::new(false));
    let pending_line = Arc::new(Mutex::new(None));
    let completion_state = Arc::new(Mutex::new(CompletionSnapshot::default()));
    let credits = Arc::clone(&io.credits);
    let urgent = Arc::clone(&io.urgent);
    let callback = Arc::new(Mutex::new(TtyCallback {
        sender,
        requests: io.requests.clone(),
        events: std::mem::replace(&mut io.events, mpsc::sync_channel(IO_QUEUE).1),
        watches: std::mem::replace(&mut io.watches, mpsc::sync_channel(1).1),
        notices: std::mem::replace(&mut io.notices, mpsc::sync_channel(1).1),
        pending_notice: None,
        controls: io.controls.clone(),
        credits: Arc::clone(&credits),
        urgent: Arc::clone(&urgent),
        progress: RendererProgress::new(Arc::clone(&io.render_progress.latest)),
        pending_line: Arc::clone(&pending_line),
        pending_protected: VecDeque::with_capacity(RETAINED_OUTCOMES),
        pending_watch: None,
        watch_ack_pending: false,
        previous_ids: Vec::new(),
        failed: false,
        completion_state: Arc::clone(&completion_state),
        snapshot_slot: Arc::clone(&io.snapshot),
    }));
    let idle_callback = Arc::clone(&callback);
    let callback_break_signal = Arc::clone(&break_signal);
    let callback_tx = shutdown_tx.clone();
    let mut keybindings = default_emacs_keybindings();
    keybindings.add_binding(
        KeyModifiers::NONE,
        KeyCode::Tab,
        ReedlineEvent::UntilFound(vec![
            ReedlineEvent::Menu("completion_menu".to_owned()),
            ReedlineEvent::MenuNext,
        ]),
    );
    let history = match history_file.as_ref() {
        Some(path) => {
            FileBackedHistory::with_file(history_capacity, path.clone()).map_err(|source| {
                Box::new(HistoryFileError {
                    operation: "open",
                    path: path.clone(),
                    source: Box::new(source),
                }) as Box<dyn std::error::Error>
            })?
        }
        None => FileBackedHistory::new(history_capacity)?,
    };
    let editor = Reedline::create()
        .with_completer(Box::new(LiveCompleter(completion_state)))
        .with_menu(ReedlineMenu::EngineCompleter(Box::new(
            ColumnarMenu::default()
                .with_name("completion_menu")
                .with_input_mode(InputMode::FullBuffer),
        )))
        .with_edit_mode(Box::new(CreditAwareEmacs {
            inner: Emacs::new(keybindings),
            credits: Arc::clone(&credits),
        }))
        .with_history(Box::new(history))
        .use_bracketed_paste(false)
        .use_kitty_keyboard_enhancement(false)
        .with_mouse_click(reedline::MouseClickMode::Disabled)
        .with_break_signal(Arc::clone(&break_signal))
        .with_external_printer(printer)
        .with_poll_interval(EDITOR_POLL)
        .with_idle_callback(Box::new(move || {
            if let Ok(mut callback) = idle_callback.lock() {
                callback.idle();
                if callback.failed {
                    if !callback.urgent.shutdown.load(Ordering::Acquire) {
                        callback.urgent.fail(format_args!(
                            "TTY callback failed while servicing frontend output"
                        ));
                    }
                    let _ = callback_tx.try_send(());
                    callback_break_signal.store(true, Ordering::Release);
                }
            }
        }));
    let mut editor = editor;
    let repaint = editor.repaint_signal();
    let repaint: Arc<dyn Fn() + Send + Sync> = Arc::new(move || repaint.request_repaint());
    if let Ok(mut credits) = credits.lock() {
        credits.install_repaint(repaint);
    }
    let edit_result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let mut ending = false;
        let prompt = CreditPrompt {
            base: DefaultPrompt::new(DefaultPromptSegment::Empty, DefaultPromptSegment::Empty),
            credits: Arc::clone(&credits),
            scope: Arc::clone(&io.scope),
        };
        loop {
            if shutdown_rx.try_recv().is_ok() {
                ending = true;
            }
            if urgent.shutdown.load(Ordering::Acquire) {
                break_signal.store(true, Ordering::Release);
            }
            if break_signal.load(Ordering::Acquire) {
                break;
            }
            match editor.read_line(&prompt) {
                Ok(Signal::Success(line))
                    if !ending && !urgent.stop_admission.load(Ordering::Acquire) =>
                {
                    match io.try_submit(FrontendPayload::Line(line))? {
                        Admission::Submitted => {}
                        Admission::Full(FrontendPayload::Line(line))
                        | Admission::NotReady(FrontendPayload::Line(line)) => {
                            let mut pending = pending_line
                                .lock()
                                .map_err(|_| io::Error::other("pending editor line poisoned"))?;
                            if pending.replace(line).is_some() {
                                return Err("editor held more than one unsubmitted line".into());
                            }
                        }
                        Admission::Stopped(FrontendPayload::Line(_)) => {
                            return Err(
                                "editor stopped before a completed command could be admitted"
                                    .into(),
                            );
                        }
                        Admission::Full(_) | Admission::NotReady(_) | Admission::Stopped(_) => {
                            return Err("editor returned a non-line command payload".into());
                        }
                    }
                }
                Ok(Signal::CtrlC(_))
                    if !ending && !urgent.stop_admission.load(Ordering::Acquire) =>
                {
                    io.cancel("frontend_ctrl_c");
                    ending = true;
                }
                Ok(Signal::CtrlD) if !ending && !urgent.stop_admission.load(Ordering::Acquire) => {
                    io.cancel("frontend_eof");
                    ending = true;
                }
                Ok(Signal::ExternalBreak(_)) if urgent.shutdown.load(Ordering::Acquire) => break,
                Ok(Signal::ExternalBreak(_)) => {
                    return Err(
                        "unexpected Reedline external break; staged outcomes are unpainted".into(),
                    );
                }
                Ok(Signal::Success(_)) | Ok(Signal::CtrlC(_)) | Ok(Signal::CtrlD) => {}
                Ok(_) => return Err("unsupported Reedline signal".into()),
                Err(error) => {
                    io.cancel(&format!("editor_error: {error}"));
                    return Err(Box::new(error));
                }
            }
            let _ = shutdown_rx.try_recv();
        }
        if let Some(message) = urgent.failure() {
            return Err(message.into());
        }
        Ok(())
    })();
    let sync_result = editor.sync_history().map_err(|source| {
        if let Some(path) = history_file.as_ref() {
            Box::new(HistoryFileError {
                operation: "sync",
                path: path.clone(),
                source: Box::new(source),
            }) as Box<dyn std::error::Error>
        } else {
            Box::new(source) as Box<dyn std::error::Error>
        }
    });
    match (edit_result, sync_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(primary), Ok(())) => Err(primary),
        (Ok(()), Err(sync)) => Err(sync),
        (Err(primary), Err(sync)) => Err(Box::new(EditorAndHistorySyncError { primary, sync })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reedline::{History, HistoryItem, HistoryItemId};

    #[test]
    fn scope_child_slot_ignores_stale_and_rejects_equal_conflicts() {
        let image = |id, body: &str| super::super::scope_live::ScopeImage {
            id,
            captured_sample: id * 10,
            captured_epoch: 0,
            first_record: 0,
            capture_ordinal: id * 10,
            body: body.to_owned(),
        };
        let update = |revision, mode, image| ScopeUpdate {
            revision,
            mode,
            image,
            current_epoch: 0,
            current_first_record: 0,
            boundary_reason: super::super::scope_live::ScopeBoundaryReason::Initial,
        };
        let mut slot = ChildScopeSlot::default();
        let live_a = update(1, ScopeMode::Live, Some(image(1, "live-A\n")));
        assert!(apply_scope_update(&mut slot, live_a.clone()).unwrap());
        let frozen_f = update(2, ScopeMode::Frozen, Some(image(2, "frozen-F\n")));
        assert!(apply_scope_update(&mut slot, frozen_f.clone()).unwrap());
        let off = ScopeUpdate {
            revision: 3,
            mode: ScopeMode::Off,
            image: None,
            current_epoch: 0,
            current_first_record: 7,
            boundary_reason: super::super::scope_live::ScopeBoundaryReason::Reset,
        };
        assert!(apply_scope_update(&mut slot, off.clone()).unwrap());
        assert_eq!(slot.latest, Some(off.clone()));
        assert!(!apply_scope_update(&mut slot, off).unwrap());

        let resumed_b = update(4, ScopeMode::Live, Some(image(3, "live-B\n")));
        assert!(apply_scope_update(&mut slot, resumed_b.clone()).unwrap());
        assert!(!apply_scope_update(&mut slot, live_a).unwrap());
        assert!(!apply_scope_update(&mut slot, frozen_f).unwrap());
        assert!(!apply_scope_update(&mut slot, resumed_b.clone()).unwrap());
        let conflict = update(4, ScopeMode::Live, Some(image(3, "conflicting-B\n")));
        assert!(apply_scope_update(&mut slot, conflict).is_err());
        let current = slot.latest.as_ref().unwrap();
        assert_eq!(current.mode, ScopeMode::Live);
        assert_eq!(current.image.as_ref().unwrap().id, 3);
        assert_eq!(current.image.as_ref().unwrap().body, "live-B\n");
    }

    #[test]
    fn actual_scope_apply_helper_logs_accepted_duplicate_stale_conflict_and_invalid_shape() {
        use std::os::unix::fs::PermissionsExt;

        let directory = std::env::temp_dir().join(format!(
            "rack-live-ui-diagnostics-scope-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir(&directory).unwrap();
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).unwrap();
        super::super::ui_diagnostics::install(
            &directory,
            super::super::ui_diagnostics::Role::EditorIpc,
        )
        .unwrap();

        let update = |revision, id, body: String| ScopeUpdate {
            revision,
            mode: ScopeMode::Live,
            image: Some(super::super::scope_live::ScopeImage {
                id,
                captured_sample: id * 100,
                captured_epoch: 0,
                first_record: 0,
                capture_ordinal: id,
                body,
            }),
            current_epoch: 0,
            current_first_record: 0,
            boundary_reason: super::super::scope_live::ScopeBoundaryReason::Initial,
        };
        let slot = Arc::new(Mutex::new(ChildScopeSlot::default()));
        let accepted = update(4, 4, "accepted body\n".to_owned());
        assert!(apply_scope_message(&slot, accepted.clone()).unwrap());
        assert!(!apply_scope_message(&slot, accepted.clone()).unwrap());
        assert!(!apply_scope_message(&slot, update(3, 3, "stale body\n".to_owned())).unwrap());
        assert!(apply_scope_message(&slot, update(4, 4, "conflicting body\n".to_owned())).is_err());
        assert!(
            apply_scope_message(
                &slot,
                update(
                    5,
                    5,
                    "x".repeat(super::super::scope_live::MAX_FRAME_BYTES + 1),
                ),
            )
            .is_err()
        );
        assert_eq!(slot.lock().unwrap().latest, Some(accepted));
        assert!(super::super::ui_diagnostics::finish().is_none());

        let records = std::fs::read_to_string(directory.join("editor-ipc.jsonl")).unwrap();
        let outcomes = records
            .lines()
            .filter_map(|line| {
                let value: serde_json::Value = serde_json::from_str(line).unwrap();
                (value["event"] == "scope_apply_result").then(|| value["payload"].clone())
            })
            .collect::<Vec<_>>();
        assert_eq!(outcomes.len(), 5);
        assert_eq!(outcomes[0]["result"], "accepted");
        assert_eq!(outcomes[1]["result"], "duplicate");
        assert_eq!(outcomes[2]["result"], "stale");
        assert_eq!(outcomes[3]["result"], "rejected");
        assert_eq!(outcomes[4]["result"], "rejected");
        assert!(
            outcomes[3]["reason"]
                .as_str()
                .unwrap()
                .contains("conflicting Scope updates")
        );
        assert!(
            outcomes[4]["reason"]
                .as_str()
                .unwrap()
                .contains("exceeds byte limit")
        );
        std::fs::remove_file(directory.join("editor-ipc.jsonl")).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }

    #[test]
    fn scope_panel_geometry_includes_three_max_width_metadata_lines() {
        use super::super::protocol::DataMessage;
        use super::super::scope_live::{ScopeBoundaryReason, ScopeImage};

        let body = (0..80)
            .map(|_| "x".repeat(80))
            .collect::<Vec<_>>()
            .join("\n");
        let update = ScopeUpdate {
            revision: u64::MAX,
            mode: ScopeMode::Live,
            image: Some(ScopeImage {
                id: u64::MAX,
                captured_sample: u64::MAX,
                captured_epoch: u64::MAX,
                first_record: u64::MAX,
                capture_ordinal: u64::MAX,
                body,
            }),
            current_epoch: u64::MAX,
            current_first_record: u64::MAX,
            boundary_reason: ScopeBoundaryReason::Remove,
        };
        let panel = format_scope_panel(&update).unwrap();
        let lines = panel.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 83);
        assert!(lines.iter().all(|line| line.is_ascii() && line.len() <= 80));
        assert!(panel.len() <= 12_800);
        assert!(
            lines[2].contains("epoch=18446744073709551615 cut=18446744073709551615 why=remove")
        );
        let serialized = serde_json::to_vec(&DataMessage::ScopeUpdate {
            update: update.clone(),
        })
        .unwrap();
        assert!(serialized.len() <= super::super::protocol::MAX_REPLY_TEXT);
        let mut slot = ChildScopeSlot::default();
        assert!(apply_scope_update(&mut slot, update).unwrap());
    }

    #[test]
    fn renderer_progress_is_credit_gated_rate_limited_and_renderer_owned() {
        let latest = Arc::new(AtomicU64::new(0));
        let start = Instant::now();
        let mut progress = RendererProgress::new(Arc::clone(&latest));
        assert_eq!(
            latest.load(Ordering::Acquire),
            0,
            "worker setup is not a pulse"
        );

        progress.publish(start, false, true).unwrap();
        assert_eq!(
            latest.load(Ordering::Acquire),
            0,
            "initial credits gate progress"
        );
        progress.publish(start, true, true).unwrap();
        assert_eq!(latest.load(Ordering::Acquire), 1);
        progress
            .publish(start + Duration::from_millis(99), true, true)
            .unwrap();
        assert_eq!(
            latest.load(Ordering::Acquire),
            1,
            "cadence is at most 10 Hz"
        );
        progress
            .publish(start + RENDER_PROGRESS_INTERVAL, true, true)
            .unwrap();
        assert_eq!(latest.load(Ordering::Acquire), 2);
        progress
            .publish(start + Duration::from_millis(200), true, false)
            .unwrap();
        assert_eq!(
            latest.load(Ordering::Acquire),
            2,
            "shutdown/failure suppresses pulses"
        );

        let mut exhausted = RendererProgress {
            latest: Arc::clone(&latest),
            last_published: u64::MAX,
            last_at: None,
        };
        assert!(
            exhausted
                .publish(start + Duration::from_millis(300), true, true)
                .is_err()
        );
        assert_eq!(
            latest.load(Ordering::Acquire),
            2,
            "exhaustion does not wrap or publish"
        );
    }

    #[test]
    fn progress_frames_coalesce_but_started_frame_finishes_before_control() {
        let (mut stream, mut peer) = UnixStream::pair().unwrap();
        stream.set_nonblocking(true).unwrap();
        peer.set_nonblocking(true).unwrap();
        let first = encode_frame(
            &ControlMessage::RenderProgress { epoch: 1 },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        let prefix = 3;
        stream.write_all(&first[..prefix]).unwrap();
        let mut pending_progress = Some((
            PendingFrame {
                frame: first,
                offset: prefix,
            },
            1,
        ));
        let cancel = encode_frame(
            &ControlMessage::Cancel {
                reason: "urgent".to_owned(),
            },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        let mut control_out = VecDeque::from([PendingFrame {
            frame: cancel,
            offset: 0,
        }]);
        let mut sent = 0;
        flush_control_outbox(
            &mut stream,
            &mut control_out,
            &mut pending_progress,
            7,
            &mut sent,
        )
        .unwrap();
        assert_eq!(sent, 7);

        let mut wire = Vec::new();
        let mut bytes = [0u8; 256];
        loop {
            match peer.read(&mut bytes) {
                Ok(0) => break,
                Ok(count) => wire.extend_from_slice(&bytes[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("peer read failed: {error}"),
            }
        }
        let messages = FrameDecoder::new(MAX_CONTROL_FRAME)
            .push::<ControlMessage>(&wire)
            .unwrap();
        assert_eq!(
            messages,
            vec![
                ControlMessage::RenderProgress { epoch: 1 },
                ControlMessage::Cancel {
                    reason: "urgent".to_owned()
                },
                ControlMessage::RenderProgress { epoch: 7 },
            ]
        );
    }

    #[test]
    fn child_credit_reservation_is_nonblocking_and_does_not_advance_on_full() {
        let (requests, received) = mpsc::sync_channel(1);
        requests
            .try_send(FrontendRequest {
                id: FrontendRequestId(99),
                payload: FrontendPayload::Line("occupy bounded request queue".to_owned()),
            })
            .unwrap();
        let mut book = ChildCreditBook::default();
        book.initialize(RETAINED_OUTCOMES as u8).unwrap();
        assert!(
            matches!(book.try_submit(&requests, FrontendPayload::Line("held".to_owned())).unwrap(), Admission::Full(FrontendPayload::Line(line)) if line == "held")
        );
        assert_eq!(book.next_id, 0);
        assert!(book.active.is_empty());
        received.try_recv().unwrap();
        assert!(matches!(
            book.try_submit(&requests, FrontendPayload::Line("first".to_owned()))
                .unwrap(),
            Admission::Submitted
        ));
        assert!(
            matches!(received.try_recv().unwrap(), FrontendRequest { id: FrontendRequestId(1), payload: FrontendPayload::Line(line) } if line == "first")
        );
        for index in 2..=RETAINED_OUTCOMES as u64 {
            assert!(matches!(
                book.try_submit(&requests, FrontendPayload::Line(format!("command-{index}")))
                    .unwrap(),
                Admission::Submitted
            ));
            assert_eq!(received.try_recv().unwrap().id, FrontendRequestId(index));
        }
        assert!(
            matches!(book.try_submit(&requests, FrontendPayload::Line("thirty-third".to_owned())).unwrap(), Admission::Full(FrontendPayload::Line(line)) if line == "thirty-third")
        );
        assert_eq!(book.next_id, 32);
        assert_eq!(book.active.len(), 32);
        book.acknowledge(FrontendRequestId(1)).unwrap();
        assert!(book.acknowledge(FrontendRequestId(1)).is_err());
        assert!(matches!(
            book.try_submit(&requests, FrontendPayload::Line("thirty-third".to_owned()))
                .unwrap(),
            Admission::Submitted
        ));
        assert_eq!(received.try_recv().unwrap().id, FrontendRequestId(33));
    }

    #[test]
    fn busy_emacs_gate_suppresses_only_nested_submit_events() {
        let event = ReedlineEvent::UntilFound(vec![
            ReedlineEvent::MenuAccept,
            ReedlineEvent::Multiple(vec![ReedlineEvent::SubmitOrNewline, ReedlineEvent::Enter]),
        ]);
        let gated = gate_submit_event(event, true);
        assert_eq!(
            gated,
            ReedlineEvent::UntilFound(vec![
                ReedlineEvent::MenuAccept,
                ReedlineEvent::Multiple(vec![ReedlineEvent::None, ReedlineEvent::None]),
            ])
        );
        assert_eq!(
            gate_submit_event(ReedlineEvent::CtrlC, true),
            ReedlineEvent::CtrlC
        );
        assert_eq!(
            gate_submit_event(ReedlineEvent::Submit, false),
            ReedlineEvent::Submit
        );
    }

    #[test]
    fn pipe_chunk_suffix_resumes_after_the_thirty_third_line_is_backpressured() {
        let bytes = b"help\nstatus\n".repeat(32);
        assert_eq!(bytes.len(), 384);
        let mut parser = PipeInput::new();
        parser.chunk[..bytes.len()].copy_from_slice(&bytes);
        parser.length = bytes.len();
        let (requests, received) = mpsc::sync_channel(RETAINED_OUTCOMES);
        let mut book = ChildCreditBook::default();
        book.initialize(RETAINED_OUTCOMES as u8).unwrap();
        let mut accepted = Vec::new();
        let mut held = None;

        while let Some(payload) = parser.next_line() {
            let line = match payload {
                FrontendPayload::Line(line) => line,
                _ => panic!("unexpected rejection"),
            };
            match book
                .try_submit(&requests, FrontendPayload::Line(line.clone()))
                .unwrap()
            {
                Admission::Submitted => {
                    let request = received.try_recv().unwrap();
                    assert_eq!(request.id, FrontendRequestId(accepted.len() as u64 + 1));
                    accepted.push(line);
                }
                Admission::Full(FrontendPayload::Line(line)) => {
                    held = Some(line);
                    break;
                }
                other => panic!("unexpected admission result: {other:?}"),
            }
        }
        assert_eq!(accepted.len(), RETAINED_OUTCOMES);
        assert_eq!(held.as_deref(), Some("help"));
        assert!(
            parser.cursor < parser.length,
            "the unread suffix must remain in the same input chunk"
        );

        book.acknowledge(FrontendRequestId(1)).unwrap();
        let held = held.take().unwrap();
        assert!(matches!(
            book.try_submit(&requests, FrontendPayload::Line(held.clone()))
                .unwrap(),
            Admission::Submitted
        ));
        assert_eq!(received.try_recv().unwrap().id, FrontendRequestId(33));
        accepted.push(held);
        while let Some(payload) = parser.next_line() {
            let FrontendPayload::Line(line) = payload else {
                panic!("unexpected rejection")
            };
            while book.active.len() == RETAINED_OUTCOMES {
                let oldest = *book.active.first().unwrap();
                book.acknowledge(oldest).unwrap();
            }
            assert!(matches!(
                book.try_submit(&requests, FrontendPayload::Line(line.clone()))
                    .unwrap(),
                Admission::Submitted
            ));
            let request = received.try_recv().unwrap();
            assert_eq!(request.payload, FrontendPayload::Line(line.clone()));
            accepted.push(line);
        }
        assert_eq!(accepted.len(), 64);
        for (index, line) in accepted.iter().enumerate() {
            assert_eq!(line, if index % 2 == 0 { "help" } else { "status" });
        }
        assert!(parser.chunk_consumed());
    }

    #[test]
    fn watch_coalescing_reports_the_exact_discarded_sequence_interval() {
        let first = DataMessage::WatchPage {
            from: 12,
            through: 20,
            omitted: None,
            text: "seq=12..19".to_owned(),
        };
        let second = DataMessage::WatchPage {
            from: 20,
            through: 24,
            omitted: None,
            text: "seq=20..23".to_owned(),
        };
        let merged = merge_watch_pages(first, second);
        assert!(
            matches!(merged, DataMessage::WatchPage { from: 20, through: 24, omitted: Some((12, 20)), ref text } if text == "seq=20..23")
        );

        let prior_gap = DataMessage::WatchPage {
            from: 40,
            through: 45,
            omitted: Some((30, 40)),
            text: "current".to_owned(),
        };
        let latest_gap = DataMessage::WatchPage {
            from: 48,
            through: 52,
            omitted: Some((45, 48)),
            text: "newest".to_owned(),
        };
        let merged = merge_watch_pages(prior_gap, latest_gap);
        assert!(matches!(
            merged,
            DataMessage::WatchPage {
                omitted: Some((30, 48)),
                ..
            }
        ));
    }

    #[test]
    fn owned_completion_snapshot_supplies_command_module_and_parameter_candidates() {
        let snapshot = Arc::new(Mutex::new(CompletionSnapshot {
            generation: 4,
            commands: vec!["get".to_owned(), "quit".to_owned()],
            modules: vec![super::super::protocol::ModuleRow {
                name: "tm_main".to_owned(),
                kind: "turing_machine".to_owned(),
                parameters: vec!["inversion_probability".to_owned()],
                inputs: vec!["clock".to_owned()],
                outputs: vec!["gate".to_owned()],
                scope_ports: vec!["gate".to_owned()],
            }],
            cables: Vec::new(),
            notes: Vec::new(),
            truncated: false,
        }));
        let mut completer = LiveCompleter(Arc::clone(&snapshot));
        let commands = completer.complete("qu", 2).suggestions().to_vec();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].value, "quit");
        let modules = completer.complete("get tm", 6).suggestions().to_vec();
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].value, "tm_main");
        let parameters = completer
            .complete("get tm_main inv", 15)
            .suggestions()
            .to_vec();
        assert_eq!(parameters.len(), 1);
        assert_eq!(parameters[0].value, "inversion_probability");
        assert_eq!(parameters[0].span.start, 12);
    }

    #[test]
    fn configured_history_keeps_newest_thousand_entries_in_memory() {
        let mut history = FileBackedHistory::new(HISTORY_CAPACITY).unwrap();
        for index in 0..=HISTORY_CAPACITY {
            history
                .save(HistoryItem::from_command_line(format!("command-{index}")))
                .unwrap();
        }
        assert_eq!(history.count_all().unwrap(), HISTORY_CAPACITY as i64);
        assert_eq!(
            history.load(HistoryItemId(0)).unwrap().command_line,
            "command-1"
        );
        assert_eq!(
            history
                .load(HistoryItemId((HISTORY_CAPACITY - 1) as i64))
                .unwrap()
                .command_line,
            format!("command-{HISTORY_CAPACITY}")
        );
        // The consumed Reedline constructor is `new(capacity)` (in-memory);
        // the editor never calls `with_file`, so these entries have no path to persist to.
    }
}
