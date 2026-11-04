use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use reedline::{ColumnarMenu, CompletionResult, Completer, DefaultPrompt, Emacs, ExternalPrinter, FileBackedHistory, KeyCode, KeyModifiers, MenuBuilder, Reedline, ReedlineEvent, ReedlineMenu, Signal, Span, Suggestion, default_emacs_keybindings};

use super::protocol::{
    ControlMessage, DataMessage, FrontendMode, FrontendRequestId, FrameDecoder, MAX_CONTROL_FRAME,
    MAX_DATA_FRAME, MAX_INPUT_LINE, MAX_REPLY_TEXT, PROTOCOL_VERSION, RETAINED_OUTCOMES,
    encode_frame,
};

const IPC_POLL: Duration = Duration::from_millis(10);
const EDITOR_POLL: Duration = Duration::from_millis(20);
const IO_QUEUE: usize = RETAINED_OUTCOMES;
const LINE_READ: usize = 512;

#[derive(Clone, Default)]
struct CompletionSnapshot {
    generation: u64,
    commands: Vec<String>,
    modules: Vec<String>,
    parameters: Vec<String>,
    truncated: bool,
}

struct LiveCompleter(Arc<Mutex<CompletionSnapshot>>);

impl Completer for LiveCompleter {
    fn complete(&mut self, line: &str, pos: usize) -> CompletionResult {
        let Some(prefix) = line.get(..pos) else { return CompletionResult::fresh(Vec::new()) };
        let start = prefix.rfind(char::is_whitespace).map_or(0, |index| index + 1);
        let token = &prefix[start..];
        let prior: Vec<_> = prefix[..start].split_whitespace().collect();
        let snapshot = self.0.lock().map_or_else(|_| CompletionSnapshot::default(), |snapshot| snapshot.clone());
        let candidates = match prior.as_slice() {
            [] => snapshot.commands.clone(),
            ["remove"] | ["get"] | ["set"] => snapshot.modules.clone(),
            ["get", module] | ["set", module] => {
                let parameter_prefix = format!("{module}.");
                snapshot.parameters.iter()
                    .filter_map(|candidate| candidate.strip_prefix(&parameter_prefix))
                    .map(str::to_owned)
                    .collect()
            }
            _ => snapshot.commands.clone(),
        };
        let suggestions = candidates.iter().filter(|candidate| candidate.starts_with(token)).take(64).map(|value| Suggestion {
            value: value.clone(),
            span: Span { start, end: pos },
            description: snapshot.truncated.then(|| "completion snapshot is truncated; use get or status to inspect current values".to_owned()),
            append_whitespace: true,
            ..Suggestion::default()
        }).collect::<Vec<_>>();
        CompletionResult::fresh(suggestions)
    }
}

enum WorkerEvent {
    Message(DataMessage),
    StopAdmission,
    Shutdown,
    Failure(String),
}

struct ChildIo {
    requests: SyncSender<Result<String, String>>,
    controls: SyncSender<ControlMessage>,
    events: Receiver<WorkerEvent>,
    notices: Receiver<String>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl ChildIo {
    fn connect(directory: &Path, mode: FrontendMode) -> io::Result<Self> {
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

        let (request_tx, request_rx) = mpsc::sync_channel(1);
        let (control_tx, control_rx) = mpsc::sync_channel(64);
        let (event_tx, event_rx) = mpsc::sync_channel(IO_QUEUE);
        let (notice_tx, notice_rx) = mpsc::sync_channel(1);
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let handle = thread::Builder::new()
            .name("rack-live-child-ipc".to_owned())
            .spawn(move || {
                if let Err(error) = io_worker(
                    data,
                    control,
                    request_rx,
                    control_rx,
                    event_tx.clone(),
                    notice_tx,
                    worker_stop,
                ) {
                    let _ = event_tx.try_send(WorkerEvent::Failure(error.to_string()));
                }
            })?;
        Ok(Self {
            requests: request_tx,
            controls: control_tx,
            events: event_rx,
            notices: notice_rx,
            stop,
            handle: Some(handle),
        })
    }

    fn submit(&self, line: String) -> io::Result<()> {
        if line.len() > MAX_INPUT_LINE {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "input line exceeds 8192 bytes"));
        }
        self.requests
            .send(Ok(line))
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "child IPC worker stopped"))
    }

    fn reject(&self, reason: &str) -> io::Result<()> {
        self.requests
            .send(Err(bounded_reason(reason)))
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "child IPC worker stopped"))
    }

    fn cancel(&self, reason: &str) -> io::Result<()> {
        self.controls
            .send(ControlMessage::Cancel { reason: bounded_reason(reason) })
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "child IPC worker stopped"))
    }

    fn stop_and_join(&mut self) -> io::Result<()> {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            handle
                .join()
                .map_err(|_| io::Error::other("child IPC worker panicked"))?;
        }
        Ok(())
    }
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
    requests: Receiver<Result<String, String>>,
    controls: Receiver<ControlMessage>,
    events: SyncSender<WorkerEvent>,
    notices: SyncSender<String>,
    stop: Arc<AtomicBool>,
) -> io::Result<()> {
    let mut data_decoder = FrameDecoder::new(MAX_DATA_FRAME);
    let mut control_decoder = FrameDecoder::new(MAX_CONTROL_FRAME);
    let mut data_out = VecDeque::<PendingFrame>::new();
    let mut control_out = VecDeque::<PendingFrame>::new();
    let mut pending_ui = VecDeque::<DataMessage>::with_capacity(IO_QUEUE);
    let mut pending_request: Option<Result<String, String>> = None;
    let mut pending_cancel: Option<ControlMessage> = None;
    let mut credits = 0usize;
    let mut next_id = 1u64;
    let mut outstanding = BTreeSet::new();
    let mut credits_initialized = false;
    let mut shutdown = false;
    let mut shutdown_sent = false;
    let mut frontend_cancelled = false;
    let mut read_buf = [0u8; 8_192];

    loop {
        if stop.load(Ordering::Acquire) {
            shutdown = true;
        }
        while pending_ui.front().is_some() {
            match events.try_send(WorkerEvent::Message(pending_ui.pop_front().unwrap())) {
                Ok(()) => {}
                Err(TrySendError::Full(event)) => {
                    if let WorkerEvent::Message(message) = event {
                        pending_ui.push_front(message);
                    }
                    break;
                }
                Err(TrySendError::Disconnected(_)) => {
                    stop.store(true, Ordering::Release);
                    shutdown = true;
                    break;
                }
            }
        }
        while let Ok(command) = controls.try_recv() {
            if let ControlMessage::Cancel { ref reason } = command {
                if reason == "frontend_eof" {
                    pending_cancel = Some(command);
                } else {
                    frontend_cancelled = true;
                    pending_request = None;
                    while requests.try_recv().is_ok() {}
                    queue_frame(&mut control_out, &command, MAX_CONTROL_FRAME)?;
                }
            } else {
                queue_frame(&mut control_out, &command, MAX_CONTROL_FRAME)?;
            }
        }
        if pending_request.is_none() && credits > 0 && !frontend_cancelled {
            match requests.try_recv() {
                Ok(line) => pending_request = Some(line),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {}
            }
        }
        if let Some(line) = pending_request.take() {
            if credits > 0 {
                let id = FrontendRequestId(next_id);
                next_id = next_id.checked_add(1).ok_or_else(|| io::Error::other("frontend request identifier exhausted"))?;
                let message = match line {
                    Ok(line) => DataMessage::Request { id, line },
                    Err(reason) => DataMessage::InputRejected { id, reason },
                };
                queue_frame(&mut data_out, &message, MAX_DATA_FRAME)?;
                credits -= 1;
                outstanding.insert(id);
            } else {
                pending_request = Some(line);
            }
        }
        flush_outbox(&mut control, &mut control_out)?;
        flush_outbox(&mut data, &mut data_out)?;
        if pending_cancel.is_some() && pending_request.is_none() && data_out.is_empty() {
            match requests.try_recv() {
                Ok(line) => pending_request = Some(line),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => {
                    queue_frame(&mut control_out, &pending_cancel.take().unwrap(), MAX_CONTROL_FRAME)?;
                }
            }
        }

        match control.read(&mut read_buf) {
            Ok(0) if !shutdown => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "parent control socket closed")),
            Ok(count) => {
                for message in control_decoder
                    .push::<ControlMessage>(&read_buf[..count])
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?
                {
                    match message {
                        ControlMessage::InitialCredits { count } if !credits_initialized && usize::from(count) == RETAINED_OUTCOMES => {
                            credits = usize::from(count);
                            credits_initialized = true;
                        }
                        ControlMessage::PaintAck { id } if outstanding.remove(&id) => {
                            credits += 1;
                            if credits > RETAINED_OUTCOMES {
                                return Err(io::Error::new(io::ErrorKind::InvalidData, "parent over-issued frontend credit"));
                            }
                        }
                        ControlMessage::PaintAck { .. } => return Err(io::Error::new(io::ErrorKind::InvalidData, "parent acknowledged an unknown frontend request")),
                        ControlMessage::Cancel { reason } => {
                            pending_request = None;
                            let _ = reason;
                        }
                        ControlMessage::StopAdmission => {
                            frontend_cancelled = true;
                            pending_request = None;
                            while requests.try_recv().is_ok() {}
                            events.send(WorkerEvent::StopAdmission).map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "UI event receiver stopped"))?;
                        }
                        ControlMessage::Shutdown | ControlMessage::Fatal { .. } => {
                            shutdown = true;
                            if !shutdown_sent {
                                events.send(WorkerEvent::Shutdown).map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "UI event receiver stopped"))?;
                                shutdown_sent = true;
                            }
                        }
                        ControlMessage::Hello { .. } | ControlMessage::InitialCredits { .. } => return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid control-channel message")),
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
        match data.read(&mut read_buf) {
            Ok(0) if !shutdown => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "parent data socket closed")),
            Ok(count) => {
                for message in data_decoder
                    .push::<DataMessage>(&read_buf[..count])
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?
                {
                    match message {
                    DataMessage::Notice { text } if text.len() <= MAX_REPLY_TEXT => {
                        notices.try_send(text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("startup notice channel unavailable: {error}")))?;
                    }
                    DataMessage::Protected { ref text, .. } if text.len() <= MAX_REPLY_TEXT => pending_ui.push_back(message),
                    DataMessage::InputRejected { ref reason, .. } if reason.len() <= 1024 => pending_ui.push_back(message),
                        DataMessage::WatchPage { ref text, .. } if text.len() <= MAX_REPLY_TEXT => pending_ui.push_back(message),
                        DataMessage::Snapshot { ref commands, ref modules, ref parameters, .. }
                            if commands.len() <= 64 && modules.len() <= 32 && parameters.len() <= 64
                                && commands.iter().chain(modules).chain(parameters).map(String::len).sum::<usize>() <= MAX_REPLY_TEXT => pending_ui.push_back(message),
                    _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "unexpected or oversized parent data message")),
                    }
                    if pending_ui.len() > IO_QUEUE {
                        return Err(io::Error::new(io::ErrorKind::InvalidData, "child UI retention queue exceeded capacity"));
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
        if shutdown && pending_ui.is_empty() && data_out.is_empty() && control_out.is_empty() {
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
        return Err(io::Error::new(io::ErrorKind::WouldBlock, "child IPC outbox is full"));
    }
    let frame = encode_frame(value, maximum)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    outbox.push_back(PendingFrame { frame, offset: 0 });
    Ok(())
}

fn flush_outbox(stream: &mut UnixStream, outbox: &mut VecDeque<PendingFrame>) -> io::Result<()> {
    let mut written = 0usize;
    while written < 64 * 1024 {
        let Some(front) = outbox.front_mut() else { break };
        match stream.write(&front.frame[front.offset..]) {
            Ok(0) => return Err(io::Error::new(io::ErrorKind::WriteZero, "child IPC write returned zero")),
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

fn bounded_reason(reason: &str) -> String {
    reason.chars().take(1024).collect()
}

pub(super) fn run_worker(directory: &Path, mode: FrontendMode) -> Result<(), Box<dyn std::error::Error>> {
    let metadata = fs::metadata(directory)?;
    if !metadata.is_dir() {
        return Err("editor worker path is not a directory".into());
    }
    let mut io = ChildIo::connect(directory, mode)?;
    match mode {
        FrontendMode::Tty => run_tty(&mut io),
        FrontendMode::Pipe => run_pipe(&mut io),
    }
}

fn run_pipe(ipc: &mut ChildIo) -> Result<(), Box<dyn std::error::Error>> {
    let mut line = Vec::with_capacity(MAX_INPUT_LINE);
    let mut oversized = false;
    let stdin = std::io::stdin();
    let mut stdout = io::stderr().lock();
    let mut ended = false;
    let mut ack_pending = VecDeque::new();
    let mut input = [0; LINE_READ];
    loop {
        while let Ok(text) = ipc.notices.try_recv() {
            writeln!(stdout, "{text}")?;
            stdout.flush()?;
        }
        while let Ok(event) = ipc.events.try_recv() {
            match event {
                WorkerEvent::Message(message) => match message {
                    DataMessage::Notice { .. } => return Err("startup notice entered the protected outcome queue".into()),
                    DataMessage::Protected { id, text, .. } => {
                        if text.len() > MAX_REPLY_TEXT {
                            return Err("protected reply exceeds 16384 bytes".into());
                        }
                        writeln!(stdout, "{text}")?;
                        stdout.flush()?;
                        if id.0 != 0 {
                            ack_pending.push_back(id);
                        }
                    }
                    DataMessage::WatchPage { text, .. } => {
                        writeln!(stdout, "{text}")?;
                        stdout.flush()?;
                    }
                    DataMessage::Snapshot { .. } => {}
                    DataMessage::Request { .. } | DataMessage::InputRejected { .. } | DataMessage::Ready { .. } => return Err("unexpected parent data message".into()),
                },
                WorkerEvent::Failure(message) => return Err(message.into()),
                WorkerEvent::Shutdown => {
                    while let Some(id) = ack_pending.pop_front() {
                        ipc.controls.send(ControlMessage::PaintAck { id })?;
                    }
                    ipc.stop_and_join()?;
                    return Ok(());
                }
                WorkerEvent::StopAdmission => ended = true,
            }
        }
        while let Some(id) = ack_pending.pop_front() {
            ipc.controls.send(ControlMessage::PaintAck { id })?;
        }
        if ended {
            thread::sleep(EDITOR_POLL);
            continue;
        }
        let mut fds = [PollFd::new(stdin.as_fd(), PollFlags::POLLIN | PollFlags::POLLHUP)];
        if poll(&mut fds, PollTimeout::from(20u16)).is_err() {
            continue;
        }
        if fds[0].revents().is_some_and(|flags| flags.intersects(PollFlags::POLLIN | PollFlags::POLLHUP)) {
            match (&stdin).read(&mut input) {
                Ok(0) => {
                    if !line.is_empty() || oversized {
                        submit_line(ipc, &mut line, &mut oversized)?;
                    }
                    ipc.cancel("frontend_eof")?;
                    ended = true;
                }
                Ok(count) => {
                    for byte in &input[..count] {
                        if *byte == b'\n' {
                            submit_line(ipc, &mut line, &mut oversized)?;
                        } else if !oversized {
                            if line.len() == MAX_INPUT_LINE {
                                line.clear();
                                oversized = true;
                            } else {
                                line.push(*byte);
                            }
                        }
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => {
                    ipc.cancel(&format!("frontend_read_error: {error}"))?;
                    ended = true;
                }
            }
        }
    }
}

fn submit_line(io: &ChildIo, line: &mut Vec<u8>, oversized: &mut bool) -> io::Result<()> {
    if *oversized {
        io.reject("input line exceeds 8192 bytes")?;
    } else {
        let bytes = line.strip_suffix(b"\r").unwrap_or(line);
        match std::str::from_utf8(bytes) {
            Ok(value) => io.submit(value.to_owned())?,
            Err(_) => io.reject("input line is not valid UTF-8")?,
        }
    }
    line.clear();
    *oversized = false;
    Ok(())
}

struct TtyCallback {
    sender: mpsc::SyncSender<String>,
    events: Receiver<WorkerEvent>,
    notices: Receiver<String>,
    pending_notice: Option<String>,
    controls: SyncSender<ControlMessage>,
    pending_protected: VecDeque<DataMessage>,
    pending_watch: Option<DataMessage>,
    previous_ids: Vec<FrontendRequestId>,
    failed: bool,
    shutdown: Arc<AtomicBool>,
    stop_admission: Arc<AtomicBool>,
    completion_state: Arc<Mutex<CompletionSnapshot>>,
}

impl TtyCallback {
    fn idle(&mut self) {
        if self.failed { return; }
        if self.pending_notice.is_none() {
            self.pending_notice = self.notices.try_recv().ok();
        }
        if let Some(text) = self.pending_notice.take() {
            match self.sender.try_send(text.clone()) {
                Ok(()) => {}
                Err(TrySendError::Full(_)) => self.pending_notice = Some(text),
                Err(TrySendError::Disconnected(_)) => { self.failed = true; return; }
            }
        }
        while let Some(id) = self.previous_ids.first().copied() {
            if self.controls.try_send(ControlMessage::PaintAck { id }).is_err() { return; }
            self.previous_ids.remove(0);
        }
        while let Ok(event) = self.events.try_recv() {
            match event {
                WorkerEvent::Message(message @ DataMessage::Protected { .. }) => {
                    if self.pending_protected.len() < RETAINED_OUTCOMES { self.pending_protected.push_back(message); }
                    else { self.failed = true; return; }
                }
                WorkerEvent::Message(message @ DataMessage::WatchPage { .. }) => {
                    self.pending_watch = Some(match self.pending_watch.take() {
                        Some(previous) => merge_watch_pages(previous, message),
                        None => message,
                    });
                }
                WorkerEvent::Message(DataMessage::Snapshot { generation, commands, modules, parameters, truncated }) => {
                    if let Ok(mut snapshot) = self.completion_state.lock() {
                        if generation >= snapshot.generation {
                            *snapshot = CompletionSnapshot { generation, commands, modules, parameters, truncated };
                        }
                    }
                }
                WorkerEvent::Message(DataMessage::Ready { .. } | DataMessage::Request { .. } | DataMessage::InputRejected { .. } | DataMessage::Notice { .. }) => self.failed = true,
                WorkerEvent::Failure(_) => self.failed = true,
                WorkerEvent::Shutdown => {
                    self.shutdown.store(true, Ordering::Release);
                    self.failed = true;
                }
                WorkerEvent::StopAdmission => self.stop_admission.store(true, Ordering::Release),
            }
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
                    Some((from, through)) => format!("watch omitted seq=[{from},{through}); inspect state with status, cables, or label get; use watch off/on to resume\n{text}"),
                    None => text,
                },
                _ => String::new(),
            };
            if !rendered.is_empty() {
                match self.sender.try_send(rendered.clone()) {
                    Ok(()) => {}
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
        (DataMessage::WatchPage { from: old_from, through: old_through, omitted: old_omitted, .. }, DataMessage::WatchPage { from, through, omitted, text }) => {
            if old_from == 0 && old_through == 0 && old_omitted.is_none() {
                return DataMessage::WatchPage { from, through, omitted, text };
            }
            let mut gap_start = old_omitted.map_or(old_from, |(start, _)| start);
            let mut gap_end = old_through.max(from);
            if let Some((start, end)) = omitted {
                gap_start = gap_start.min(start);
                gap_end = gap_end.max(end);
            }
            DataMessage::WatchPage { from, through, omitted: Some((gap_start, gap_end)), text }
        }
        (_, latest) => latest,
    }
}

fn nonempty_reply(text: String) -> String {
    if text.trim().is_empty() { "rack-live: command completed".to_owned() } else { text }
}

fn run_tty(io: &mut ChildIo) -> Result<(), Box<dyn std::error::Error>> {
    let printer = ExternalPrinter::<String>::new(2);
    let sender = printer.sender();
    let (shutdown_tx, shutdown_rx) = mpsc::sync_channel(1);
    let break_signal = Arc::new(AtomicBool::new(false));
    let shutdown_requested = Arc::new(AtomicBool::new(false));
    let stop_admission = Arc::new(AtomicBool::new(false));
    let completion_state = Arc::new(Mutex::new(CompletionSnapshot::default()));
    let signal = Arc::clone(&break_signal);
    let mut callback = TtyCallback {
        sender,
        events: std::mem::replace(&mut io.events, mpsc::sync_channel(IO_QUEUE).1),
        notices: std::mem::replace(&mut io.notices, mpsc::sync_channel(1).1),
        pending_notice: None,
        controls: io.controls.clone(),
        pending_protected: VecDeque::with_capacity(RETAINED_OUTCOMES),
        pending_watch: None,
        previous_ids: Vec::new(),
        failed: false,
        shutdown: Arc::clone(&shutdown_requested),
        stop_admission: Arc::clone(&stop_admission),
        completion_state: Arc::clone(&completion_state),
    };
    let callback_tx = shutdown_tx.clone();
    let mut keybindings = default_emacs_keybindings();
    keybindings.add_binding(KeyModifiers::NONE, KeyCode::Tab, ReedlineEvent::UntilFound(vec![
        ReedlineEvent::Menu("completion_menu".to_owned()),
        ReedlineEvent::MenuNext,
    ]));
    let editor = Reedline::create()
        .with_completer(Box::new(LiveCompleter(completion_state)))
        .with_menu(ReedlineMenu::EngineCompleter(Box::new(ColumnarMenu::default().with_name("completion_menu"))))
        .with_edit_mode(Box::new(Emacs::new(keybindings)))
        .with_history(Box::new(FileBackedHistory::new(1000)?))
        .use_bracketed_paste(false)
        .use_kitty_keyboard_enhancement(false)
        .with_mouse_click(reedline::MouseClickMode::Disabled)
        .with_break_signal(Arc::clone(&break_signal))
        .with_external_printer(printer)
        .with_poll_interval(EDITOR_POLL)
        .with_idle_callback(Box::new(move || {
            callback.idle();
            if callback.failed {
                let _ = callback_tx.try_send(());
                signal.store(true, Ordering::Release);
            }
        }));
    let mut editor = editor;
    let mut ending = false;
    let prompt = DefaultPrompt::default();
    loop {
        if shutdown_rx.try_recv().is_ok() {
            ending = true;
        }
        if break_signal.load(Ordering::Acquire) {
            break;
        }
        match editor.read_line(&prompt) {
            Ok(Signal::Success(line)) if !ending && !stop_admission.load(Ordering::Acquire) => io.submit(line)?,
            Ok(Signal::CtrlC) if !ending && !stop_admission.load(Ordering::Acquire) => {
                io.cancel("frontend_ctrl_c")?;
                ending = true;
            }
            Ok(Signal::CtrlD) if !ending && !stop_admission.load(Ordering::Acquire) => {
                io.cancel("frontend_eof")?;
                ending = true;
            }
            Ok(Signal::ExternalBreak(_)) if ending || shutdown_requested.load(Ordering::Acquire) => break,
            Ok(Signal::ExternalBreak(_)) => return Err("unexpected Reedline external break".into()),
            Ok(Signal::Success(_)) | Ok(Signal::CtrlC) | Ok(Signal::CtrlD) => {}
            Ok(_) => return Err("unsupported Reedline signal".into()),
            Err(error) => {
                let _ = io.cancel(&format!("editor_error: {error}"));
                return Err(Box::new(error));
            }
        }
        let _ = shutdown_rx.try_recv();
    }
    io.stop_and_join()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watch_coalescing_reports_the_exact_discarded_sequence_interval() {
        let first = DataMessage::WatchPage { from: 12, through: 20, omitted: None, text: "seq=12..19".to_owned() };
        let second = DataMessage::WatchPage { from: 20, through: 24, omitted: None, text: "seq=20..23".to_owned() };
        let merged = merge_watch_pages(first, second);
        assert!(matches!(merged, DataMessage::WatchPage { from: 20, through: 24, omitted: Some((12, 20)), ref text } if text == "seq=20..23"));

        let prior_gap = DataMessage::WatchPage { from: 40, through: 45, omitted: Some((30, 40)), text: "current".to_owned() };
        let latest_gap = DataMessage::WatchPage { from: 48, through: 52, omitted: Some((45, 48)), text: "newest".to_owned() };
        let merged = merge_watch_pages(prior_gap, latest_gap);
        assert!(matches!(merged, DataMessage::WatchPage { omitted: Some((30, 48)), .. }));
    }

    #[test]
    fn owned_completion_snapshot_supplies_command_module_and_parameter_candidates() {
        let snapshot = Arc::new(Mutex::new(CompletionSnapshot {
            generation: 4,
            commands: vec!["get".to_owned(), "quit".to_owned()],
            modules: vec!["tm_main".to_owned()],
            parameters: vec!["tm_main.inversion_probability".to_owned()],
            truncated: false,
        }));
        let mut completer = LiveCompleter(Arc::clone(&snapshot));
        let commands = completer.complete("qu", 2).suggestions().to_vec();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].value, "quit");
        let modules = completer.complete("get tm", 6).suggestions().to_vec();
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].value, "tm_main");
        let parameters = completer.complete("get tm_main inv", 15).suggestions().to_vec();
        assert_eq!(parameters.len(), 1);
        assert_eq!(parameters[0].value, "inversion_probability");
        assert_eq!(parameters[0].span.start, 12);
    }
}
