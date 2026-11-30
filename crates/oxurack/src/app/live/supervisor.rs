use std::collections::VecDeque;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::termios::{self, FlushArg, SetArg, Termios};

use super::protocol::{
    ControlMessage, DataMessage, FrameDecoder, FrontendMode, FrontendRequestId, MAX_CONTROL_FRAME,
    MAX_DATA_FRAME, PROTOCOL_VERSION, RETAINED_OUTCOMES, encode_frame,
};

const STARTUP_LIMIT: Duration = Duration::from_secs(3);
const GRACEFUL_LIMIT: Duration = Duration::from_millis(1_000);
const KILL_REAP_LIMIT: Duration = Duration::from_millis(500);
#[cfg(test)]
const DATA_ENVELOPE_LIMIT: usize = RETAINED_OUTCOMES + 5;
const DATA_INBOX_LIMIT: usize = RETAINED_OUTCOMES + 4;
const CONTROL_OUTBOX_LIMIT: usize = 64;
const READ_BYTES_PER_TURN: usize = 64 * 1024;
const CONTROL_FRAMES_PER_TURN: usize = 64;

#[derive(Debug)]
pub(super) struct UiTurnBudget {
    data_left: usize,
    control_read_left: usize,
    control_write_left: usize,
    control_frames_left: usize,
}

impl UiTurnBudget {
    pub(super) fn new() -> Self {
        Self {
            data_left: READ_BYTES_PER_TURN,
            control_read_left: READ_BYTES_PER_TURN,
            control_write_left: READ_BYTES_PER_TURN,
            control_frames_left: CONTROL_FRAMES_PER_TURN,
        }
    }

    pub(super) fn exhausted(&self) -> bool {
        self.data_left == 0
            || self.control_read_left == 0
            || self.control_write_left == 0
            || self.control_frames_left == 0
    }

    #[cfg(test)]
    pub(super) fn exhaust_for_test(&mut self) {
        self.data_left = 0;
    }
}

#[derive(Debug)]
pub(super) struct SupervisorFailure {
    pub(super) stage: &'static str,
    pub(super) message: String,
}

impl std::fmt::Display for SupervisorFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.stage, self.message)
    }
}

impl std::error::Error for SupervisorFailure {}

#[derive(Debug)]
pub(super) enum SpawnFailure {
    BeforeChild(SupervisorFailure),
    AfterChild(SupervisorFailure),
}

impl std::fmt::Display for SpawnFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BeforeChild(error) | Self::AfterChild(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for SpawnFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BeforeChild(error) | Self::AfterChild(error) => Some(error),
        }
    }
}

#[derive(Debug)]
struct SocketPump<T> {
    stream: UnixStream,
    decoder: FrameDecoder,
    maximum: usize,
    receive_limit: usize,
    protected_limit: usize,
    incoming: VecDeque<T>,
    protected_outgoing: VecDeque<PendingFrame>,
    pending_watch: Option<PendingFrame>,
    pending_snapshot: Option<PendingFrame>,
    pending_scope: Option<PendingFrame>,
    pending_notice: Option<PendingFrame>,
    active_non_protected: Option<PendingFrame>,
    completed_tags: VecDeque<FrontendRequestId>,
}

#[derive(Debug)]
struct PendingFrame {
    frame: Vec<u8>,
    offset: usize,
    tag: Option<FrontendRequestId>,
    diagnostic_scope: Option<serde_json::Value>,
}

fn write_pending(
    stream: &mut UnixStream,
    pending: &mut PendingFrame,
    budget: usize,
) -> io::Result<usize> {
    let remaining = pending.frame.len() - pending.offset;
    let count_limit = remaining.min(budget);
    loop {
        match stream.write(&pending.frame[pending.offset..pending.offset + count_limit]) {
            Ok(count) => {
                pending.offset += count;
                return Ok(count);
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}

#[derive(Clone, Copy)]
enum OutgoingClass {
    Protected,
    Watch,
    Snapshot,
    Scope,
    Notice,
}

impl<T> SocketPump<T>
where
    T: for<'de> serde::Deserialize<'de> + serde::Serialize,
{
    fn new(
        stream: UnixStream,
        maximum: usize,
        receive_limit: usize,
        protected_limit: usize,
    ) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        Ok(Self {
            stream,
            decoder: FrameDecoder::new(maximum),
            maximum,
            receive_limit,
            protected_limit,
            incoming: VecDeque::new(),
            protected_outgoing: VecDeque::new(),
            pending_watch: None,
            pending_snapshot: None,
            pending_scope: None,
            pending_notice: None,
            active_non_protected: None,
            completed_tags: VecDeque::new(),
        })
    }

    fn enqueue(
        &mut self,
        value: &T,
        tag: Option<FrontendRequestId>,
    ) -> Result<(), SupervisorFailure> {
        self.enqueue_class(value, tag, OutgoingClass::Protected)
    }

    fn enqueue_class(
        &mut self,
        value: &T,
        tag: Option<FrontendRequestId>,
        class: OutgoingClass,
    ) -> Result<(), SupervisorFailure> {
        if matches!(class, OutgoingClass::Protected)
            && self.protected_outgoing.len() >= self.protected_limit
        {
            return Err(SupervisorFailure {
                stage: "IPC queue",
                message: "bounded protected socket outbox is full".to_owned(),
            });
        }
        let frame = encode_frame(value, self.maximum).map_err(|error| SupervisorFailure {
            stage: "IPC encode",
            message: error.to_string(),
        })?;
        let pending = PendingFrame {
            frame,
            offset: 0,
            tag,
            diagnostic_scope: None,
        };
        match class {
            OutgoingClass::Protected => self.protected_outgoing.push_back(pending),
            OutgoingClass::Watch => {
                if self.pending_watch.is_some() {
                    return Err(SupervisorFailure {
                        stage: "IPC queue",
                        message: "a watch page is already pending publication".to_owned(),
                    });
                }
                self.pending_watch = Some(pending);
            }
            OutgoingClass::Snapshot => self.pending_snapshot = Some(pending),
            OutgoingClass::Scope => self.pending_scope = Some(pending),
            OutgoingClass::Notice => self.pending_notice = Some(pending),
        }
        Ok(())
    }

    fn pump_write(&mut self, budget: usize) -> io::Result<usize> {
        let mut written = 0;
        while written < budget {
            if self.active_non_protected.is_some() {
                let count = match write_pending(
                    &mut self.stream,
                    self.active_non_protected.as_mut().expect("checked above"),
                    budget - written,
                ) {
                    Ok(count) => count,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) => return Err(error),
                };
                if count == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "IPC write returned zero",
                    ));
                }
                written += count;
                if self
                    .active_non_protected
                    .as_ref()
                    .is_some_and(|frame| frame.offset == frame.frame.len())
                    && let Some(frame) = self.active_non_protected.take()
                {
                    if let Some(scope) = frame.diagnostic_scope {
                        super::ui_diagnostics::critical("scope_wire_frame_completed", || scope);
                    }
                    if let Some(tag) = frame.tag {
                        self.completed_tags.push_back(tag);
                    }
                }
                if self
                    .active_non_protected
                    .as_ref()
                    .is_none_or(|frame| frame.offset == frame.frame.len())
                {
                    self.active_non_protected = None;
                }
                continue;
            }
            if !self.protected_outgoing.is_empty() {
                let count = match write_pending(
                    &mut self.stream,
                    self.protected_outgoing.front_mut().expect("checked above"),
                    budget - written,
                ) {
                    Ok(count) => count,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) => return Err(error),
                };
                if count == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "IPC write returned zero",
                    ));
                }
                written += count;
                if self
                    .protected_outgoing
                    .front()
                    .is_some_and(|frame| frame.offset == frame.frame.len())
                    && let Some(frame) = self.protected_outgoing.pop_front()
                {
                    if let Some(scope) = frame.diagnostic_scope {
                        super::ui_diagnostics::critical("scope_wire_frame_completed", || scope);
                    }
                    if let Some(tag) = frame.tag {
                        self.completed_tags.push_back(tag);
                    }
                }
                continue;
            }
            {
                self.active_non_protected = self
                    .pending_watch
                    .take()
                    .or_else(|| self.pending_snapshot.take())
                    .or_else(|| self.pending_scope.take())
                    .or_else(|| self.pending_notice.take());
            }
            if self.active_non_protected.is_none() {
                break;
            }
        }
        Ok(written)
    }

    fn pump_read(&mut self, budget: usize) -> io::Result<(usize, bool)> {
        let mut read_total = 0;
        let mut bytes = [0u8; 8_192];
        while read_total < budget {
            let count_limit = bytes.len().min(budget - read_total);
            match self.stream.read(&mut bytes[..count_limit]) {
                Ok(0) => {
                    self.decoder.finish().map_err(frame_io_error)?;
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "IPC peer closed",
                    ));
                }
                Ok(count) => {
                    read_total += count;
                    let decoded: Vec<T> =
                        self.decoder.push(&bytes[..count]).map_err(frame_io_error)?;
                    if self.incoming.len() + decoded.len() > self.receive_limit {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "IPC receive queue is full",
                        ));
                    }
                    self.incoming.extend(decoded);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Ok((read_total, true));
                }
                Err(error) => return Err(error),
            }
        }
        Ok((read_total, false))
    }

    fn pop(&mut self) -> Option<T> {
        self.incoming.pop_front()
    }

    fn pending(&self) -> usize {
        self.incoming.len()
    }

    #[cfg(test)]
    fn outgoing_envelopes(&self) -> usize {
        self.protected_outgoing.len()
            + usize::from(self.pending_watch.is_some())
            + usize::from(self.pending_snapshot.is_some())
            + usize::from(self.pending_scope.is_some())
            + usize::from(self.pending_notice.is_some())
            + usize::from(self.active_non_protected.is_some())
    }

    fn take_completed_tags(&mut self) -> impl Iterator<Item = FrontendRequestId> + '_ {
        self.completed_tags.drain(..)
    }
}

fn frame_io_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

fn valid_handshake(
    version: u16,
    process_id: u32,
    mode: FrontendMode,
    expected_process_id: u32,
    expected_mode: FrontendMode,
) -> bool {
    version == PROTOCOL_VERSION && process_id == expected_process_id && mode == expected_mode
}

pub(super) enum ParentEvent {
    Request {
        id: FrontendRequestId,
        line: String,
    },
    InputRejected {
        id: FrontendRequestId,
        reason: String,
    },
    PaintAck(FrontendRequestId),
    RenderProgress(u64),
    WatchAck,
    FrontendEof,
    Cancel(String),
    Shutdown,
    Fatal(String),
}

pub(super) struct TerminalGuard {
    saved: Termios,
    restored: bool,
}

impl TerminalGuard {
    pub(super) fn capture() -> Result<Self, SupervisorFailure> {
        let saved = match termios::tcgetattr(io::stdin()) {
            Ok(saved) => saved,
            Err(error) => {
                super::ui_diagnostics::critical(
                    "termios_baseline_observed",
                    || serde_json::json!({"result": "failed", "error_kind": error.to_string()}),
                );
                return Err(SupervisorFailure {
                    stage: "terminal baseline",
                    message: error.to_string(),
                });
            }
        };
        super::ui_diagnostics::event("termios_baseline_observed", || {
            serde_json::json!({
                "input_flags": format!("{:?}", saved.input_flags),
                "output_flags": format!("{:?}", saved.output_flags),
                "control_flags": format!("{:?}", saved.control_flags),
                "local_flags": format!("{:?}", saved.local_flags),
            })
        });
        Ok(Self {
            saved,
            restored: false,
        })
    }

    pub(super) fn restore_and_verify(&mut self) -> Result<(), SupervisorFailure> {
        let mut errors = Vec::new();
        if let Err(error) = termios::tcsetattr(io::stdin(), SetArg::TCSANOW, &self.saved) {
            errors.push(format!("initial terminal restore: {error}"));
        }
        if let Err(error) = termios::tcflush(io::stdin(), FlushArg::TCIFLUSH) {
            errors.push(format!("canceled terminal input flush: {error}"));
        }
        if let Err(error) = termios::tcsetattr(io::stdin(), SetArg::TCSANOW, &self.saved) {
            errors.push(format!("terminal restore after input flush: {error}"));
        }
        match termios::tcgetattr(io::stdin()) {
            Ok(actual) if actual == self.saved => {}
            Ok(_) => {
                errors.push("full termios state differs from the captured baseline".to_owned())
            }
            Err(error) => errors.push(format!("terminal verify: {error}")),
        }
        if errors.is_empty() {
            self.restored = true;
            super::ui_diagnostics::critical(
                "termios_restore_verify",
                || serde_json::json!({"result": "verified"}),
            );
            Ok(())
        } else {
            let detail = errors.join("; ");
            super::ui_diagnostics::critical(
                "termios_restore_verify",
                || serde_json::json!({"result": "failed", "detail": detail}),
            );
            Err(SupervisorFailure {
                stage: "terminal restore/verify",
                message: detail,
            })
        }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if !self.restored {
            let _ = self.restore_and_verify();
        }
    }
}

pub(super) struct ChildSupervisor {
    child: Child,
    data: SocketPump<DataMessage>,
    control: SocketPump<ControlMessage>,
    directory: PathBuf,
    terminal: Option<TerminalGuard>,
    child_exit: Option<ExitStatus>,
    forced_kill: bool,
    graceful: bool,
    paths_removed: bool,
    deferred_controls: VecDeque<ParentEvent>,
    published_ids: VecDeque<FrontendRequestId>,
    eof_control_seen: bool,
    eof_data_drained: bool,
}

impl ChildSupervisor {
    #[cfg(test)]
    pub(super) fn test_with_peer()
    -> Result<(Self, UnixStream, UnixStream, std::process::ChildStdin), Box<dyn std::error::Error>>
    {
        let directory = create_private_directory()?;
        fs::write(directory.join("d"), b"")?;
        fs::write(directory.join("c"), b"")?;
        let (data, peer_data) = UnixStream::pair()?;
        let (control, peer_control) = UnixStream::pair()?;
        let mut child = Command::new("sh")
            .arg("-c")
            .arg("read token")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let child_stdin = child.stdin.take().ok_or("test child stdin was not piped")?;
        let mut supervisor = Self {
            child,
            data: SocketPump::new(data, MAX_DATA_FRAME, DATA_INBOX_LIMIT, RETAINED_OUTCOMES)?,
            control: SocketPump::new(
                control,
                MAX_CONTROL_FRAME,
                CONTROL_OUTBOX_LIMIT,
                CONTROL_OUTBOX_LIMIT,
            )?,
            directory,
            terminal: None,
            child_exit: None,
            forced_kill: false,
            graceful: false,
            paths_removed: false,
            deferred_controls: VecDeque::new(),
            published_ids: VecDeque::new(),
            eof_control_seen: false,
            eof_data_drained: false,
        };
        supervisor.send_control(ControlMessage::InitialCredits {
            count: RETAINED_OUTCOMES as u8,
        })?;
        Ok((supervisor, peer_data, peer_control, child_stdin))
    }

    #[cfg(test)]
    #[expect(
        dead_code,
        reason = "preserves the existing uninstrumented spawn call surface for tests and future local callers"
    )]
    pub(super) fn spawn(
        mode: FrontendMode,
        history_capacity: usize,
        history_file: Option<PathBuf>,
    ) -> Result<Self, SpawnFailure> {
        Self::spawn_with_diagnostics(mode, history_capacity, history_file, None)
    }

    pub(super) fn spawn_with_diagnostics(
        mode: FrontendMode,
        history_capacity: usize,
        history_file: Option<PathBuf>,
        diagnostics_directory: Option<&Path>,
    ) -> Result<Self, SpawnFailure> {
        let mut child_started = false;
        let result = (|| -> Result<Self, SupervisorFailure> {
            let directory = create_private_directory()?;
            let data_path = directory.join("d");
            let control_path = directory.join("c");
            let data_listener = match UnixListener::bind(&data_path) {
                Ok(listener) => listener,
                Err(error) => {
                    remove_private_directory(&directory);
                    return Err(failure("data socket bind", error));
                }
            };
            let control_listener = match UnixListener::bind(&control_path) {
                Ok(listener) => listener,
                Err(error) => {
                    remove_private_directory(&directory);
                    return Err(failure("control socket bind", error));
                }
            };
            if let Err(error) = data_listener.set_nonblocking(true) {
                remove_private_directory(&directory);
                return Err(failure("data socket", error));
            }
            if let Err(error) = control_listener.set_nonblocking(true) {
                remove_private_directory(&directory);
                return Err(failure("control socket", error));
            }
            let terminal = if mode == FrontendMode::Tty {
                match TerminalGuard::capture() {
                    Ok(terminal) => Some(terminal),
                    Err(error) => {
                        remove_private_directory(&directory);
                        return Err(error);
                    }
                }
            } else {
                None
            };
            let executable = match std::env::current_exe() {
                Ok(executable) => executable,
                Err(error) => {
                    remove_private_directory(&directory);
                    return Err(failure("current executable", error));
                }
            };
            let mut command = Command::new(executable);
            command
                .arg("--editor-worker")
                .arg(&directory)
                .arg("--editor-mode")
                .arg(match mode {
                    FrontendMode::Tty => "tty",
                    FrontendMode::Pipe => "pipe",
                })
                .arg("--history-capacity")
                .arg(history_capacity.to_string())
                .args(
                    history_file
                        .as_ref()
                        .map(|path| ["--history-file", path.to_str().unwrap_or("")])
                        .into_iter()
                        .flatten(),
                )
                .stdin(Stdio::inherit())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit());
            if let Some(directory) = diagnostics_directory {
                command.arg("--ui-diagnostics-worker-dir").arg(directory);
            }
            if mode == FrontendMode::Tty {
                command.env("TERM", "dumb");
            }
            let mut child = match command.spawn() {
                Ok(child) => child,
                Err(error) => {
                    remove_private_directory(&directory);
                    return Err(failure("editor spawn", error));
                }
            };
            child_started = true;
            let deadline = Instant::now() + STARTUP_LIMIT;
            let mut data_stream = None;
            let mut control_stream = None;
            while Instant::now() < deadline && (data_stream.is_none() || control_stream.is_none()) {
                if data_stream.is_none() {
                    match data_listener.accept() {
                        Ok((stream, _)) => data_stream = Some(stream),
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                        Err(error) => {
                            return fail_child("data accept", error, &mut child, &directory);
                        }
                    }
                }
                if control_stream.is_none() {
                    match control_listener.accept() {
                        Ok((stream, _)) => control_stream = Some(stream),
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                        Err(error) => {
                            return fail_child("control accept", error, &mut child, &directory);
                        }
                    }
                }
                if data_stream.is_none() || control_stream.is_none() {
                    thread::sleep(Duration::from_millis(5));
                }
            }
            let Some(data_stream) = data_stream else {
                return fail_child(
                    "startup deadline",
                    "child did not connect data socket",
                    &mut child,
                    &directory,
                );
            };
            let Some(control_stream) = control_stream else {
                return fail_child(
                    "startup deadline",
                    "child did not connect control socket",
                    &mut child,
                    &directory,
                );
            };
            let data = match SocketPump::new(
                data_stream,
                MAX_DATA_FRAME,
                DATA_INBOX_LIMIT,
                RETAINED_OUTCOMES,
            ) {
                Ok(pump) => pump,
                Err(error) => {
                    return fail_child("data socket setup", error, &mut child, &directory);
                }
            };
            let control = match SocketPump::new(
                control_stream,
                MAX_CONTROL_FRAME,
                CONTROL_OUTBOX_LIMIT,
                CONTROL_OUTBOX_LIMIT,
            ) {
                Ok(pump) => pump,
                Err(error) => {
                    return fail_child("control socket setup", error, &mut child, &directory);
                }
            };
            let mut supervisor = Self {
                child,
                data,
                control,
                directory,
                terminal,
                child_exit: None,
                forced_kill: false,
                graceful: false,
                paths_removed: false,
                deferred_controls: VecDeque::new(),
                published_ids: VecDeque::new(),
                eof_control_seen: false,
                eof_data_drained: false,
            };
            let mut data_ready = false;
            let mut control_ready = false;
            while Instant::now() < deadline && (!data_ready || !control_ready) {
                supervisor.handshake_step(&mut data_ready, &mut control_ready, mode)?;
                if !data_ready || !control_ready {
                    thread::sleep(Duration::from_millis(2));
                }
            }
            if !data_ready || !control_ready {
                return Err(SupervisorFailure {
                    stage: "editor handshake",
                    message: "child handshake deadline exceeded".to_owned(),
                });
            }
            supervisor.send_control(ControlMessage::InitialCredits {
                count: RETAINED_OUTCOMES as u8,
            })?;
            Ok(supervisor)
        })();
        result.map_err(|error| {
            if child_started {
                SpawnFailure::AfterChild(error)
            } else {
                SpawnFailure::BeforeChild(error)
            }
        })
    }

    fn handshake_step(
        &mut self,
        data_ready: &mut bool,
        control_ready: &mut bool,
        mode: FrontendMode,
    ) -> Result<(), SupervisorFailure> {
        self.pump_control()?;
        self.pump_data()?;
        if !*data_ready && let Some(message) = self.data.pop() {
            match message {
                DataMessage::Ready {
                    version,
                    process_id,
                    mode: child_mode,
                } if valid_handshake(version, process_id, child_mode, self.child.id(), mode) => {
                    *data_ready = true
                }
                _ => {
                    return Err(SupervisorFailure {
                        stage: "editor handshake",
                        message: "invalid data-channel identity/version/mode".to_owned(),
                    });
                }
            }
        }
        if !*control_ready && let Some(message) = self.control.pop() {
            match message {
                ControlMessage::Hello {
                    version,
                    process_id,
                    mode: child_mode,
                } if valid_handshake(version, process_id, child_mode, self.child.id(), mode) => {
                    *control_ready = true
                }
                _ => {
                    return Err(SupervisorFailure {
                        stage: "editor handshake",
                        message: "invalid control-channel identity/version/mode".to_owned(),
                    });
                }
            }
        }
        Ok(())
    }

    pub(super) fn send_data(&mut self, message: &DataMessage) -> Result<(), SupervisorFailure> {
        match message {
            DataMessage::Protected {
                scope_fence: Some(_),
                ..
            }
            | DataMessage::ScopeUpdate { .. }
                if serde_json::to_vec(message)
                    .is_ok_and(|bytes| bytes.len() > super::protocol::MAX_REPLY_TEXT) =>
            {
                return Err(SupervisorFailure {
                    stage: "IPC encode",
                    message: "Scope update exceeds the combined 16384-byte serialized limit"
                        .to_owned(),
                });
            }
            _ => {}
        }
        let (tag, class) = match message {
            DataMessage::Protected { id, .. } => (Some(*id), OutgoingClass::Protected),
            DataMessage::WatchPage { .. } => (None, OutgoingClass::Watch),
            DataMessage::Snapshot { .. } => (None, OutgoingClass::Snapshot),
            DataMessage::ScopeUpdate { .. } => (None, OutgoingClass::Scope),
            DataMessage::Notice { .. } => (None, OutgoingClass::Notice),
            DataMessage::Ready { .. }
            | DataMessage::Request { .. }
            | DataMessage::InputRejected { .. } => {
                return Err(SupervisorFailure {
                    stage: "IPC queue",
                    message: "child-only data message cannot be sent by the parent".to_owned(),
                });
            }
        };
        let scope_update = match message {
            DataMessage::ScopeUpdate { update } => Some((update, "scope_update")),
            DataMessage::Protected {
                scope_fence: Some(update),
                ..
            } => Some((update, "protected_fence")),
            _ => None,
        };
        let had_pending_scope = self.data.pending_scope.is_some();
        let replaced_scope = if super::ui_diagnostics::active() {
            self.data
                .pending_scope
                .as_ref()
                .and_then(|frame| frame.diagnostic_scope.clone())
        } else {
            None
        };
        if let Some((update, carrier)) = scope_update {
            super::ui_diagnostics::critical("scope_enqueue_desired", || {
                serde_json::json!({
                    "carrier": carrier,
                    "revision": update.revision,
                    "image_id": update.image.as_ref().map(|image| image.id),
                    "captured_sample": update.image.as_ref().map(|image| image.captured_sample),
                    "captured_epoch": update.image.as_ref().map(|image| image.captured_epoch),
                    "current_epoch": update.current_epoch,
                    "first_record": update.image.as_ref().map(|image| image.first_record),
                    "current_first_record": update.current_first_record,
                    "mode": update.mode,
                    "boundary_reason": update.boundary_reason,
                    "body": update.image.as_ref().map(|image| image.body.as_str()),
                    "replaces": replaced_scope.clone(),
                })
            });
        }
        let result = self.data.enqueue_class(message, tag, class);
        if let Some((update, carrier)) = scope_update {
            if result.is_ok() && super::ui_diagnostics::active() {
                let metadata = serde_json::json!({
                    "carrier": carrier,
                    "revision": update.revision,
                    "image_id": update.image.as_ref().map(|image| image.id),
                    "captured_sample": update.image.as_ref().map(|image| image.captured_sample),
                    "current_epoch": update.current_epoch,
                    "current_first_record": update.current_first_record,
                });
                match class {
                    OutgoingClass::Scope => {
                        if let Some(frame) = self.data.pending_scope.as_mut() {
                            frame.diagnostic_scope = Some(metadata);
                        }
                    }
                    OutgoingClass::Protected => {
                        if let Some(frame) = self.data.protected_outgoing.back_mut() {
                            frame.diagnostic_scope = Some(metadata);
                        }
                    }
                    _ => {}
                }
                if carrier == "scope_update" && had_pending_scope {
                    super::ui_diagnostics::event("scope_pending_coalesced", || {
                        serde_json::json!({
                            "replacement_revision": update.revision,
                            "replaced_revision": replaced_scope.as_ref().and_then(|value| value.get("revision")).cloned(),
                            "replaced_image_id": replaced_scope.as_ref().and_then(|value| value.get("image_id")).cloned(),
                        })
                    });
                }
            }
            super::ui_diagnostics::event("scope_enqueue_result", || {
                serde_json::json!({
                    "revision": update.revision,
                    "result": if result.is_err() {
                        "rejected"
                    } else if carrier == "scope_update" && had_pending_scope {
                        "coalesced"
                    } else {
                        "enqueued"
                    },
                })
            });
        }
        result
    }

    pub(super) fn send_control(
        &mut self,
        message: ControlMessage,
    ) -> Result<(), SupervisorFailure> {
        self.control.enqueue(&message, None)
    }

    pub(super) fn pump_control(&mut self) -> Result<(), SupervisorFailure> {
        self.pump_control_with_budget(&mut UiTurnBudget::new())
    }

    fn pump_control_with_budget(
        &mut self,
        budget: &mut UiTurnBudget,
    ) -> Result<(), SupervisorFailure> {
        let written = self
            .control
            .pump_write(budget.control_write_left)
            .map_err(|error| failure("control write", error))?;
        budget.control_write_left -= written;
        let (read, _) = self
            .control
            .pump_read(budget.control_read_left)
            .map_err(|error| failure("control read", error))?;
        budget.control_read_left -= read;
        Ok(())
    }

    pub(super) fn pump_data(&mut self) -> Result<bool, SupervisorFailure> {
        let mut budget = READ_BYTES_PER_TURN;
        self.pump_data_with_budget(&mut budget)
    }

    fn pump_data_with_budget(&mut self, budget: &mut usize) -> Result<bool, SupervisorFailure> {
        let written = self
            .data
            .pump_write(*budget)
            .map_err(|error| failure("data write", error))?;
        *budget -= written;
        self.published_ids.extend(self.data.take_completed_tags());
        let (read, drained) = self
            .data
            .pump_read(*budget)
            .map_err(|error| failure("data read", error))?;
        *budget -= read;
        if self.eof_control_seen && drained {
            self.eof_data_drained = true;
        }
        Ok(drained)
    }

    pub(super) fn take_published_ids(&mut self) -> Vec<FrontendRequestId> {
        self.published_ids.drain(..).collect()
    }

    #[cfg(test)]
    pub(super) fn take_events(
        &mut self,
        max_requests: usize,
    ) -> Result<Vec<ParentEvent>, SupervisorFailure> {
        self.take_events_with_budget(max_requests, &mut UiTurnBudget::new())
    }

    pub(super) fn take_events_with_budget(
        &mut self,
        max_requests: usize,
        budget: &mut UiTurnBudget,
    ) -> Result<Vec<ParentEvent>, SupervisorFailure> {
        if budget.exhausted() {
            return Ok(Vec::new());
        }
        use std::os::fd::AsRawFd;
        let _ = super::ui_diagnostics::sample_geometry("stdin", io::stdin().as_raw_fd());
        let _ = super::ui_diagnostics::sample_geometry("stderr", io::stderr().as_raw_fd());
        self.pump_control_with_budget(budget)?;
        self.pump_data_with_budget(&mut budget.data_left)?;
        let mut control_events = Vec::new();
        while budget.control_frames_left > 0 {
            let Some(message) = self.control.pop() else {
                break;
            };
            budget.control_frames_left -= 1;
            control_events.push(match message {
                ControlMessage::PaintAck { id } => {
                    super::ui_diagnostics::critical(
                        "protected_paint_ack_received",
                        || serde_json::json!({"request_id": id.0}),
                    );
                    ParentEvent::PaintAck(id)
                }
                ControlMessage::RenderProgress { epoch } => {
                    super::ui_diagnostics::critical(
                        "renderer_progress_received",
                        || serde_json::json!({"progress_epoch": epoch}),
                    );
                    ParentEvent::RenderProgress(epoch)
                }
                ControlMessage::WatchAck => ParentEvent::WatchAck,
                ControlMessage::Cancel { reason } if reason == "frontend_eof" => {
                    ParentEvent::FrontendEof
                }
                ControlMessage::Cancel { reason } => ParentEvent::Cancel(reason),
                ControlMessage::StopAdmission => {
                    return Err(SupervisorFailure {
                        stage: "control protocol",
                        message: "child sent a parent-only stop-admission command".to_owned(),
                    });
                }
                ControlMessage::Shutdown => ParentEvent::Shutdown,
                ControlMessage::Fatal { reason } => ParentEvent::Fatal(reason),
                ControlMessage::Hello { .. } | ControlMessage::InitialCredits { .. } => {
                    return Err(SupervisorFailure {
                        stage: "control protocol",
                        message: "unexpected handshake message after startup".to_owned(),
                    });
                }
            });
        }
        if !budget.exhausted() {
            self.pump_data_with_budget(&mut budget.data_left)?;
        }
        let mut events = Vec::new();
        for _ in 0..max_requests {
            if budget.exhausted() {
                break;
            }
            let Some(message) = self.data.pop() else {
                break;
            };
            match message {
                DataMessage::Request { id, line } => {
                    if line.len() > super::protocol::MAX_INPUT_LINE {
                        return Err(SupervisorFailure {
                            stage: "data protocol",
                            message: "request line exceeds 8192 bytes".to_owned(),
                        });
                    }
                    events.push(ParentEvent::Request { id, line });
                }
                DataMessage::InputRejected { id, reason } => {
                    if reason.len() > super::protocol::MAX_REASON {
                        return Err(SupervisorFailure {
                            stage: "data protocol",
                            message: "rejection reason exceeds 1024 bytes".to_owned(),
                        });
                    }
                    events.push(ParentEvent::InputRejected { id, reason });
                }
                _ => {
                    return Err(SupervisorFailure {
                        stage: "data protocol",
                        message: "unexpected child data message".to_owned(),
                    });
                }
            }
        }
        let mut urgent = Vec::new();
        let mut before_requests = Vec::new();
        let mut trailing = Vec::new();
        for event in control_events {
            match &event {
                ParentEvent::FrontendEof => {
                    self.eof_control_seen = true;
                    if self.eof_data_drained && self.data.pending() == 0 {
                        trailing.push(event);
                        continue;
                    }
                    if self.deferred_controls.len() >= CONTROL_OUTBOX_LIMIT {
                        return Err(SupervisorFailure {
                            stage: "control retention",
                            message: "deferred control queue exceeded capacity".to_owned(),
                        });
                    }
                    self.deferred_controls.push_back(event);
                }
                ParentEvent::Cancel(reason) if reason != "frontend_eof" => urgent.push(event),
                ParentEvent::Fatal(_) | ParentEvent::Shutdown => urgent.push(event),
                _ => before_requests.push(event),
            }
        }
        let mut ordered = urgent;
        ordered.extend(before_requests);
        ordered.extend(events);
        ordered.extend(trailing);
        events = ordered;
        if self.eof_control_seen && self.eof_data_drained && self.data.pending() == 0 {
            events.extend(self.deferred_controls.drain(..));
        }
        Ok(events)
    }

    pub(super) fn child_status(&mut self) -> Result<Option<ExitStatus>, SupervisorFailure> {
        if self.child_exit.is_none() {
            self.child_exit = self
                .child
                .try_wait()
                .map_err(|error| failure("child status", error))?;
            if let Some(status) = self.child_exit {
                super::ui_diagnostics::critical("editor_child_exit_observed", || {
                    serde_json::json!({
                        "success": status.success(),
                        "code": status.code(),
                        "signal": status.signal(),
                        "forced_kill": self.forced_kill,
                    })
                });
            }
        }
        Ok(self.child_exit)
    }

    pub(super) fn reap_summary(&self) -> String {
        match self.child_exit {
            Some(status) => format!(
                "forced_kill={} helper_success={} helper_code={:?} helper_signal={:?}",
                self.forced_kill,
                status.success(),
                status.code(),
                status.signal()
            ),
            None => format!("forced_kill={} helper_status=unreaped", self.forced_kill),
        }
    }

    pub(super) fn forced_kill(&self) -> bool {
        self.forced_kill
    }

    pub(super) fn graceful_shutdown(&mut self) -> Result<bool, SupervisorFailure> {
        self.send_control(ControlMessage::Shutdown)?;
        let deadline = Instant::now() + GRACEFUL_LIMIT;
        while Instant::now() < deadline {
            if self.child_status()?.is_some() {
                self.graceful = true;
                self.cleanup_after_reap()?;
                return Ok(true);
            }
            let _ = self.control.pump_write(READ_BYTES_PER_TURN);
            if let Err(error) = self.pump_data() {
                if error.stage == "data read"
                    && error.message == "IPC peer closed"
                    && self.wait_for_exit(KILL_REAP_LIMIT)?
                {
                    self.graceful = true;
                    self.cleanup_after_reap()?;
                    return Ok(true);
                }
                return Err(error);
            }
            if let Err(error) = self.pump_control() {
                if error.stage == "control read"
                    && error.message == "IPC peer closed"
                    && self.wait_for_exit(KILL_REAP_LIMIT)?
                {
                    self.graceful = true;
                    self.cleanup_after_reap()?;
                    return Ok(true);
                }
                return Err(error);
            }
            if self.child_status()?.is_some() {
                self.graceful = true;
                self.cleanup_after_reap()?;
                return Ok(true);
            }
            thread::sleep(Duration::from_millis(5));
        }
        self.force_reap()?;
        Ok(false)
    }

    pub(super) fn force_reap(&mut self) -> Result<(), SupervisorFailure> {
        if self.child_exit.is_none() {
            let (status, killed) = kill_and_reap_bounded(&mut self.child)
                .map_err(|error| failure("child recovery", error))?;
            self.child_exit = status;
            self.forced_kill |= killed;
        }
        if self.child_exit.is_none() {
            return Err(SupervisorFailure {
                stage: "child reap",
                message: "child remained unreaped after kill deadline".to_owned(),
            });
        }
        self.cleanup_after_reap()
    }

    fn wait_for_exit(&mut self, limit: Duration) -> Result<bool, SupervisorFailure> {
        let deadline = Instant::now() + limit;
        while Instant::now() < deadline {
            if self.child_status()?.is_some() {
                return Ok(true);
            }
            thread::sleep(Duration::from_millis(2));
        }
        Ok(self.child_status()?.is_some())
    }

    fn restore_terminal(&mut self) -> Result<(), SupervisorFailure> {
        if let Some(terminal) = &mut self.terminal {
            terminal.restore_and_verify()?;
        }
        Ok(())
    }

    fn remove_owned_paths(&mut self) -> Result<(), SupervisorFailure> {
        if self.child_exit.is_none() {
            return Err(SupervisorFailure {
                stage: "owned directory cleanup",
                message: "cannot remove IPC paths before actual child reap".to_owned(),
            });
        }
        if self.paths_removed {
            return Ok(());
        }
        let mut errors = Vec::new();
        if let Err(error) = fs::remove_file(self.directory.join("d")) {
            errors.push(format!("remove data socket: {error}"));
        }
        if let Err(error) = fs::remove_file(self.directory.join("c")) {
            errors.push(format!("remove control socket: {error}"));
        }
        if let Err(error) = fs::remove_dir(&self.directory) {
            errors.push(format!("remove private directory: {error}"));
        }
        if !errors.is_empty() {
            return Err(SupervisorFailure {
                stage: "owned path cleanup",
                message: errors.join("; "),
            });
        }
        self.paths_removed = true;
        #[cfg(debug_assertions)]
        if std::env::var("OXURACK_RACK_LIVE_TEST_POST_REAP_MS")
            .ok()
            .as_deref()
            == Some("150")
        {
            thread::sleep(Duration::from_millis(150));
        }
        Ok(())
    }

    fn cleanup_after_reap(&mut self) -> Result<(), SupervisorFailure> {
        let terminal = self.restore_terminal();
        let paths = self.remove_owned_paths();
        match (terminal, paths) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(error), Ok(())) => Err(error),
            (Ok(()), Err(error)) => Err(error),
            (Err(terminal), Err(paths)) => Err(SupervisorFailure {
                stage: "editor cleanup after reap",
                message: format!("{}; {}", terminal, paths),
            }),
        }
    }
}

impl Drop for ChildSupervisor {
    fn drop(&mut self) {
        if self.child_exit.is_none()
            && let Ok((status, killed)) = kill_and_reap_bounded(&mut self.child)
        {
            self.child_exit = status;
            self.forced_kill |= killed;
        }
        if self.child_exit.is_some() {
            let _ = self.cleanup_after_reap();
        }
    }
}

fn create_private_directory() -> Result<PathBuf, SupervisorFailure> {
    let directory = tempfile::Builder::new()
        .prefix("oxurack-ui-")
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")
        .map_err(|error| {
            failure(
                "private directory",
                format!("failed to create editor IPC directory under /tmp: {error}"),
            )
        })?;
    if directory.path().as_os_str().len() > 70 {
        return Err(SupervisorFailure {
            stage: "private directory",
            message: "editor IPC directory path under /tmp exceeds safe limit".to_owned(),
        });
    }
    Ok(directory.keep())
}

fn remove_private_directory(directory: &Path) {
    let _ = fs::remove_file(directory.join("d"));
    let _ = fs::remove_file(directory.join("c"));
    let _ = fs::remove_dir(directory);
}

fn failure(stage: &'static str, error: impl std::fmt::Display) -> SupervisorFailure {
    SupervisorFailure {
        stage,
        message: error.to_string(),
    }
}

fn kill_and_reap_bounded(child: &mut Child) -> io::Result<(Option<ExitStatus>, bool)> {
    if let Some(status) = child.try_wait()? {
        return Ok((Some(status), false));
    }
    child.kill()?;
    let deadline = Instant::now() + KILL_REAP_LIMIT;
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait()? {
            return Ok((Some(status), true));
        }
        thread::sleep(Duration::from_millis(5));
    }
    Ok((child.try_wait()?, true))
}

fn fail_child<T>(
    stage: &'static str,
    error: impl std::fmt::Display,
    child: &mut Child,
    directory: &Path,
) -> Result<T, SupervisorFailure> {
    match kill_and_reap_bounded(child) {
        Ok((Some(_), _)) => {
            remove_private_directory(directory);
            Err(failure(stage, error))
        }
        Ok((None, _)) => Err(SupervisorFailure {
            stage,
            message: format!(
                "{error}; helper remained unreaped after bounded kill deadline; owned directory retained"
            ),
        }),
        Err(reap_error) => Err(SupervisorFailure {
            stage,
            message: format!(
                "{error}; helper kill/reap failed: {reap_error}; owned directory retained"
            ),
        }),
    }
}

impl From<FrontendMode> for &'static str {
    fn from(mode: FrontendMode) -> Self {
        match mode {
            FrontendMode::Tty => "tty",
            FrontendMode::Pipe => "pipe",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;

    fn write_data_message(peer: &mut UnixStream, message: &DataMessage) {
        peer.write_all(&encode_frame(message, MAX_DATA_FRAME).unwrap())
            .unwrap();
    }

    fn write_control_message(peer: &mut UnixStream, message: &ControlMessage) {
        peer.write_all(&encode_frame(message, MAX_CONTROL_FRAME).unwrap())
            .unwrap();
    }

    fn drain_test_initial_credits(peer: &mut UnixStream) {
        let mut header = [0; 4];
        peer.read_exact(&mut header).unwrap();
        let length = u32::from_be_bytes(header) as usize;
        assert!(length > 0 && length <= MAX_CONTROL_FRAME);
        let mut payload = vec![0; length];
        peer.read_exact(&mut payload).unwrap();
        let message: ControlMessage = serde_json::from_slice(&payload).unwrap();
        assert_eq!(
            message,
            ControlMessage::InitialCredits {
                count: RETAINED_OUTCOMES as u8
            }
        );
    }

    fn assert_frontend_eof(supervisor: &mut ChildSupervisor) {
        assert!(supervisor.take_events(8).unwrap().is_empty());
        let events = supervisor.take_events(8).unwrap();
        assert!(matches!(events.as_slice(), [ParentEvent::FrontendEof]));
    }

    #[test]
    fn send_data_keeps_scope_diagnostics_metadata_absent_when_recording_is_off() {
        use super::super::protocol::{ExecutionDisposition, ReplyStatus};
        use super::super::scope_live::{ScopeBoundaryReason, ScopeImage, ScopeMode, ScopeUpdate};

        let (mut supervisor, mut peer_data, _peer_control, child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        peer_data.set_nonblocking(true).unwrap();
        let update = |revision, id, mode| ScopeUpdate {
            revision,
            mode,
            image: Some(ScopeImage {
                id,
                captured_sample: id * 100,
                captured_epoch: 1,
                first_record: 0,
                capture_ordinal: id,
                body: format!("image-{id}\n"),
            }),
            current_epoch: 1,
            current_first_record: 0,
            boundary_reason: ScopeBoundaryReason::Select,
        };

        supervisor
            .send_data(&DataMessage::ScopeUpdate {
                update: update(1, 1, ScopeMode::Live),
            })
            .unwrap();
        assert!(
            supervisor
                .data
                .pending_scope
                .as_ref()
                .is_some_and(|frame| frame.diagnostic_scope.is_none())
        );
        supervisor
            .send_data(&DataMessage::Protected {
                id: FrontendRequestId(1),
                status: ReplyStatus::Ok,
                disposition: ExecutionDisposition::Completed,
                text: "freeze".to_owned(),
                scope_fence: Some(update(2, 2, ScopeMode::Frozen)),
            })
            .unwrap();
        assert!(
            supervisor
                .data
                .protected_outgoing
                .back()
                .is_some_and(|frame| frame.diagnostic_scope.is_none())
        );
        supervisor
            .send_data(&DataMessage::ScopeUpdate {
                update: update(3, 3, ScopeMode::Live),
            })
            .unwrap();
        assert!(
            supervisor
                .data
                .pending_scope
                .as_ref()
                .is_some_and(|frame| frame.diagnostic_scope.is_none())
        );

        supervisor.data.pump_write(READ_BYTES_PER_TURN).unwrap();
        let mut wire = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match peer_data.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => wire.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("peer read failed: {error}"),
            }
        }
        let messages = FrameDecoder::new(MAX_DATA_FRAME).push(&wire).unwrap();
        assert!(matches!(
            messages.as_slice(),
            [
                DataMessage::Protected {
                    scope_fence: Some(ScopeUpdate { revision: 2, .. }),
                    ..
                },
                DataMessage::ScopeUpdate {
                    update: ScopeUpdate { revision: 3, .. }
                }
            ]
        ));
        drop(child_stdin);
    }

    #[test]
    fn private_directory_uses_short_owned_unique_name() {
        let first = create_private_directory().unwrap();
        let second = create_private_directory().unwrap();
        assert_ne!(first, second);
        for directory in [&first, &second] {
            assert_eq!(directory.parent(), Some(Path::new("/tmp")));
            assert!(
                directory
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("oxurack-ui-")
            );
            assert!(directory.as_os_str().len() <= 70);
        }
        let metadata = fs::metadata(&first).unwrap();
        assert_eq!(metadata.permissions().mode() & 0o777, 0o700);
        fs::remove_dir(first).unwrap();
        fs::remove_dir(second).unwrap();
    }

    #[test]
    fn production_handshake_predicate_accepts_only_expected_identity_version_and_mode() {
        assert!(valid_handshake(
            PROTOCOL_VERSION,
            42,
            FrontendMode::Tty,
            42,
            FrontendMode::Tty
        ));
        for version in [0, 1, PROTOCOL_VERSION + 1] {
            assert!(!valid_handshake(
                version,
                42,
                FrontendMode::Tty,
                42,
                FrontendMode::Tty
            ));
        }
        assert!(!valid_handshake(
            PROTOCOL_VERSION,
            43,
            FrontendMode::Tty,
            42,
            FrontendMode::Tty
        ));
        assert!(!valid_handshake(
            PROTOCOL_VERSION,
            42,
            FrontendMode::Pipe,
            42,
            FrontendMode::Tty
        ));
    }

    #[test]
    fn startup_queue_delivers_coalesced_eof_after_both_handshakes() {
        let (mut supervisor, mut peer_data, mut peer_control, _child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        let process_id = supervisor.child.id();
        let mode = FrontendMode::Pipe;
        write_data_message(
            &mut peer_data,
            &DataMessage::Ready {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
        );
        let hello = encode_frame(
            &ControlMessage::Hello {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        let cancel = encode_frame(
            &ControlMessage::Cancel {
                reason: "frontend_eof".to_owned(),
            },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        let mut coalesced = hello;
        coalesced.extend_from_slice(&cancel);
        peer_control.write_all(&coalesced).unwrap();

        let mut data_ready = false;
        let mut control_ready = false;
        let result = supervisor.handshake_step(&mut data_ready, &mut control_ready, mode);
        drain_test_initial_credits(&mut peer_control);
        result.unwrap();
        assert!(data_ready && control_ready);
        assert_eq!(supervisor.control.pending(), 1);
        assert_frontend_eof(&mut supervisor);
    }

    #[test]
    fn startup_queue_retains_eof_while_waiting_for_data_ready() {
        let (mut supervisor, mut peer_data, mut peer_control, _child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        let process_id = supervisor.child.id();
        let mode = FrontendMode::Pipe;
        let hello = encode_frame(
            &ControlMessage::Hello {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        let cancel = encode_frame(
            &ControlMessage::Cancel {
                reason: "frontend_eof".to_owned(),
            },
            MAX_CONTROL_FRAME,
        )
        .unwrap();
        let mut coalesced = hello;
        coalesced.extend_from_slice(&cancel);
        peer_control.write_all(&coalesced).unwrap();

        let mut data_ready = false;
        let mut control_ready = false;
        let result = supervisor.handshake_step(&mut data_ready, &mut control_ready, mode);
        drain_test_initial_credits(&mut peer_control);
        result.unwrap();
        assert!(!data_ready && control_ready);
        assert_eq!(supervisor.control.pending(), 1);

        supervisor
            .handshake_step(&mut data_ready, &mut control_ready, mode)
            .unwrap();
        assert!(!data_ready && control_ready);
        assert_eq!(supervisor.control.pending(), 1);
        write_data_message(
            &mut peer_data,
            &DataMessage::Ready {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
        );
        supervisor
            .handshake_step(&mut data_ready, &mut control_ready, mode)
            .unwrap();
        assert!(data_ready && control_ready);
        assert_eq!(supervisor.control.pending(), 1);
        assert_frontend_eof(&mut supervisor);
    }

    #[test]
    fn startup_consumers_reject_wrong_identity_version_and_mode_on_both_channels() {
        let mode = FrontendMode::Pipe;
        for (version, process_id_delta, child_mode) in [
            (PROTOCOL_VERSION + 1, 0, mode),
            (PROTOCOL_VERSION, 1, mode),
            (PROTOCOL_VERSION, 0, FrontendMode::Tty),
        ] {
            let (mut supervisor, mut peer_data, mut peer_control, _child_stdin) =
                ChildSupervisor::test_with_peer().unwrap();
            let process_id = supervisor.child.id();
            write_data_message(
                &mut peer_data,
                &DataMessage::Ready {
                    version,
                    process_id: process_id + process_id_delta,
                    mode: child_mode,
                },
            );
            let mut data_ready = false;
            let mut control_ready = false;
            let error = supervisor
                .handshake_step(&mut data_ready, &mut control_ready, mode)
                .unwrap_err();
            drain_test_initial_credits(&mut peer_control);
            assert_eq!(error.stage, "editor handshake");
            assert_eq!(error.message, "invalid data-channel identity/version/mode");
            assert!(!data_ready && !control_ready);
        }

        for (version, process_id_delta, child_mode) in [
            (PROTOCOL_VERSION + 1, 0, mode),
            (PROTOCOL_VERSION, 1, mode),
            (PROTOCOL_VERSION, 0, FrontendMode::Tty),
        ] {
            let (mut supervisor, _peer_data, mut peer_control, _child_stdin) =
                ChildSupervisor::test_with_peer().unwrap();
            let process_id = supervisor.child.id();
            write_control_message(
                &mut peer_control,
                &ControlMessage::Hello {
                    version,
                    process_id: process_id + process_id_delta,
                    mode: child_mode,
                },
            );
            let mut data_ready = false;
            let mut control_ready = false;
            let error = supervisor
                .handshake_step(&mut data_ready, &mut control_ready, mode)
                .unwrap_err();
            drain_test_initial_credits(&mut peer_control);
            assert_eq!(error.stage, "editor handshake");
            assert_eq!(
                error.message,
                "invalid control-channel identity/version/mode"
            );
            assert!(!data_ready && !control_ready);
        }
    }

    #[test]
    fn established_receive_path_rejects_duplicate_handshakes() {
        let (mut supervisor, mut peer_data, mut peer_control, _child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        let process_id = supervisor.child.id();
        let mode = FrontendMode::Pipe;
        write_data_message(
            &mut peer_data,
            &DataMessage::Ready {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
        );
        write_control_message(
            &mut peer_control,
            &ControlMessage::Hello {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
        );
        let mut data_ready = false;
        let mut control_ready = false;
        supervisor
            .handshake_step(&mut data_ready, &mut control_ready, mode)
            .unwrap();
        drain_test_initial_credits(&mut peer_control);
        assert!(data_ready && control_ready);

        write_control_message(
            &mut peer_control,
            &ControlMessage::Hello {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
        );
        let error = match supervisor.take_events(8) {
            Err(error) => error,
            Ok(_) => panic!("duplicate Hello was accepted after startup"),
        };
        assert_eq!(error.stage, "control protocol");
        assert_eq!(error.message, "unexpected handshake message after startup");

        write_data_message(
            &mut peer_data,
            &DataMessage::Ready {
                version: PROTOCOL_VERSION,
                process_id,
                mode,
            },
        );
        let error = match supervisor.take_events(8) {
            Err(error) => error,
            Ok(_) => panic!("duplicate Ready was accepted after startup"),
        };
        assert_eq!(error.stage, "data protocol");
        assert_eq!(error.message, "unexpected child data message");
    }

    #[test]
    fn forced_reap_records_the_actual_helper_kill_status() {
        let directory = create_private_directory().unwrap();
        fs::write(directory.join("d"), []).unwrap();
        fs::write(directory.join("c"), []).unwrap();
        let child = Command::new("sleep").arg("30").spawn().unwrap();
        let (data, _data_peer) = UnixStream::pair().unwrap();
        let (control, _control_peer) = UnixStream::pair().unwrap();
        let mut supervisor = ChildSupervisor {
            child,
            data: SocketPump::new(data, MAX_DATA_FRAME, DATA_INBOX_LIMIT, RETAINED_OUTCOMES)
                .unwrap(),
            control: SocketPump::new(
                control,
                MAX_CONTROL_FRAME,
                CONTROL_OUTBOX_LIMIT,
                CONTROL_OUTBOX_LIMIT,
            )
            .unwrap(),
            directory: directory.clone(),
            terminal: None,
            child_exit: None,
            forced_kill: false,
            graceful: false,
            paths_removed: false,
            deferred_controls: VecDeque::new(),
            published_ids: VecDeque::new(),
            eof_control_seen: false,
            eof_data_drained: false,
        };

        supervisor.force_reap().unwrap();
        assert!(supervisor.forced_kill);
        let status = supervisor.child_exit.unwrap();
        assert_eq!(status.signal(), Some(9));
        assert!(!status.success());
        assert!(supervisor.reap_summary().contains("forced_kill=true"));
        assert!(supervisor.reap_summary().contains("helper_signal=Some(9)"));
        assert!(!directory.exists());
    }

    #[test]
    fn typed_data_outbox_keeps_all_protected_and_only_latest_pending_snapshot() {
        let (stream, mut peer) = UnixStream::pair().unwrap();
        peer.set_nonblocking(true).unwrap();
        let mut pump =
            SocketPump::new(stream, MAX_DATA_FRAME, DATA_INBOX_LIMIT, RETAINED_OUTCOMES).unwrap();
        for raw_id in 1..=RETAINED_OUTCOMES as u64 {
            pump.enqueue_class(
                &DataMessage::Protected {
                    id: FrontendRequestId(raw_id),
                    status: super::super::protocol::ReplyStatus::Ok,
                    disposition: super::super::protocol::ExecutionDisposition::Completed,
                    text: format!("outcome {raw_id}"),
                    scope_fence: None,
                },
                Some(FrontendRequestId(raw_id)),
                OutgoingClass::Protected,
            )
            .unwrap();
        }
        for generation in 1..=3 {
            pump.enqueue_class(
                &DataMessage::Snapshot {
                    generation,
                    commands: vec![format!("command-{generation}")],
                    modules: Vec::new(),
                    cables: Vec::new(),
                    notes: Vec::new(),
                    truncated: false,
                },
                None,
                OutgoingClass::Snapshot,
            )
            .unwrap();
        }
        pump.enqueue_class(
            &DataMessage::WatchPage {
                from: 2,
                through: 3,
                omitted: None,
                text: "watch page".to_owned(),
            },
            None,
            OutgoingClass::Watch,
        )
        .unwrap();
        pump.enqueue_class(
            &DataMessage::Notice {
                text: "bounded startup".to_owned(),
            },
            None,
            OutgoingClass::Notice,
        )
        .unwrap();
        assert_eq!(pump.outgoing_envelopes(), RETAINED_OUTCOMES + 3);
        assert!(pump.outgoing_envelopes() <= DATA_ENVELOPE_LIMIT);
        let overflow = pump.enqueue_class(
            &DataMessage::Protected {
                id: FrontendRequestId(33),
                status: super::super::protocol::ReplyStatus::Ok,
                disposition: super::super::protocol::ExecutionDisposition::Completed,
                text: "must not enter".to_owned(),
                scope_fence: None,
            },
            Some(FrontendRequestId(33)),
            OutgoingClass::Protected,
        );
        assert!(overflow.is_err());

        pump.pump_write(READ_BYTES_PER_TURN).unwrap();
        let tags: Vec<_> = pump.take_completed_tags().collect();
        assert_eq!(
            tags,
            (1..=RETAINED_OUTCOMES as u64)
                .map(FrontendRequestId)
                .collect::<Vec<_>>()
        );
        let mut wire = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match peer.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => wire.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("peer read failed: {error}"),
            }
        }
        let messages: Vec<DataMessage> = FrameDecoder::new(MAX_DATA_FRAME).push(&wire).unwrap();
        let protected: Vec<_> = messages
            .iter()
            .filter_map(|message| match message {
                DataMessage::Protected { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(protected, tags);
        assert!(
            messages
                .iter()
                .any(|message| matches!(message, DataMessage::Snapshot { generation: 3, .. }))
        );
        assert!(!messages.iter().any(|message| matches!(
            message,
            DataMessage::Snapshot {
                generation: 1 | 2,
                ..
            }
        )));
    }

    #[test]
    fn partial_scope_frame_finishes_immutable_then_latest_scope_wins() {
        use super::super::scope_live::{ScopeImage, ScopeMode, ScopeUpdate};

        let (stream, mut peer) = UnixStream::pair().unwrap();
        peer.set_nonblocking(true).unwrap();
        let mut pump =
            SocketPump::new(stream, MAX_DATA_FRAME, DATA_INBOX_LIMIT, RETAINED_OUTCOMES).unwrap();
        let scope = |revision, id| DataMessage::ScopeUpdate {
            update: ScopeUpdate {
                revision,
                mode: ScopeMode::Live,
                image: Some(ScopeImage {
                    id,
                    captured_sample: id * 10,
                    captured_epoch: 0,
                    first_record: 0,
                    capture_ordinal: id * 10,
                    body: format!("frame={id}\n"),
                }),
                current_epoch: 0,
                current_first_record: 0,
                boundary_reason: super::super::scope_live::ScopeBoundaryReason::Initial,
            },
        };
        let off_fence = ScopeUpdate {
            revision: 2,
            mode: ScopeMode::Off,
            image: None,
            current_epoch: 0,
            current_first_record: 0,
            boundary_reason: super::super::scope_live::ScopeBoundaryReason::Reset,
        };
        pump.enqueue_class(&scope(1, 1), None, OutgoingClass::Scope)
            .unwrap();
        assert_eq!(
            pump.pump_write(1).unwrap(),
            1,
            "frame A begins but remains active"
        );
        pump.enqueue_class(
            &DataMessage::Protected {
                id: FrontendRequestId(1),
                status: super::super::protocol::ReplyStatus::Ok,
                disposition: super::super::protocol::ExecutionDisposition::Completed,
                text: "fenced command".to_owned(),
                scope_fence: Some(off_fence.clone()),
            },
            Some(FrontendRequestId(1)),
            OutgoingClass::Protected,
        )
        .unwrap();
        pump.enqueue_class(&scope(2, 2), None, OutgoingClass::Scope)
            .unwrap();
        pump.enqueue_class(&scope(3, 3), None, OutgoingClass::Scope)
            .unwrap();
        assert_eq!(pump.outgoing_envelopes(), 3);
        pump.pump_write(READ_BYTES_PER_TURN).unwrap();
        let mut wire = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match peer.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => wire.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("peer read failed: {error}"),
            }
        }
        let messages: Vec<DataMessage> = FrameDecoder::new(MAX_DATA_FRAME).push(&wire).unwrap();
        assert!(matches!(messages.as_slice(), [
            DataMessage::ScopeUpdate { update: ScopeUpdate { revision: 1, image: Some(ScopeImage { id: 1, body, .. }), .. } },
            DataMessage::Protected {
                id: FrontendRequestId(1),
                scope_fence: Some(ScopeUpdate {
                    revision: 2,
                    mode: ScopeMode::Off,
                    image: None,
                    current_epoch: 0,
                    current_first_record: 0,
                    boundary_reason: super::super::scope_live::ScopeBoundaryReason::Reset,
                }),
                ..
            },
            DataMessage::ScopeUpdate { update: ScopeUpdate { revision: 3, image: Some(ScopeImage { id: 3, body: latest, .. }), .. } },
        ] if body == "frame=1\n" && latest == "frame=3\n"));
        assert!(!messages.iter().any(|message| matches!(
            message,
            DataMessage::ScopeUpdate {
                update: ScopeUpdate { revision: 2, .. }
            }
        )));
        assert_eq!(
            pump.take_completed_tags().collect::<Vec<_>>(),
            vec![FrontendRequestId(1)]
        );
    }

    #[test]
    fn partial_snapshot_is_immutable_and_shared_data_budget_stops_second_pump() {
        use super::super::scope_live::{ScopeMode, ScopeUpdate};

        let (stream, mut peer) = UnixStream::pair().unwrap();
        peer.set_nonblocking(true).unwrap();
        let mut pump =
            SocketPump::new(stream, MAX_DATA_FRAME, DATA_INBOX_LIMIT, RETAINED_OUTCOMES).unwrap();
        let snapshot = |generation| DataMessage::Snapshot {
            generation,
            commands: vec![format!("command-{generation}")],
            modules: Vec::new(),
            cables: Vec::new(),
            notes: Vec::new(),
            truncated: false,
        };
        pump.enqueue_class(&snapshot(1), None, OutgoingClass::Snapshot)
            .unwrap();

        // Production shares this remaining count across each data write/read
        // operation and both calls in one owner turn.
        let mut remaining = 1;
        let written = pump.pump_write(remaining).unwrap();
        remaining -= written;
        assert_eq!(written, 1);
        assert_eq!(remaining, 0);
        for raw_id in 1..=RETAINED_OUTCOMES as u64 {
            pump.enqueue_class(
                &DataMessage::Protected {
                    id: FrontendRequestId(raw_id),
                    status: super::super::protocol::ReplyStatus::Ok,
                    disposition: super::super::protocol::ExecutionDisposition::Completed,
                    text: format!("outcome {raw_id}"),
                    scope_fence: None,
                },
                Some(FrontendRequestId(raw_id)),
                OutgoingClass::Protected,
            )
            .unwrap();
        }
        pump.enqueue_class(
            &DataMessage::WatchPage {
                from: 4,
                through: 5,
                omitted: None,
                text: "watch".to_owned(),
            },
            None,
            OutgoingClass::Watch,
        )
        .unwrap();
        pump.enqueue_class(&snapshot(2), None, OutgoingClass::Snapshot)
            .unwrap();
        pump.enqueue_class(
            &DataMessage::ScopeUpdate {
                update: ScopeUpdate {
                    revision: 1,
                    mode: ScopeMode::Off,
                    image: None,
                    current_epoch: 0,
                    current_first_record: 0,
                    boundary_reason: super::super::scope_live::ScopeBoundaryReason::Initial,
                },
            },
            None,
            OutgoingClass::Scope,
        )
        .unwrap();
        pump.enqueue_class(
            &DataMessage::Notice {
                text: "notice".to_owned(),
            },
            None,
            OutgoingClass::Notice,
        )
        .unwrap();
        assert_eq!(pump.outgoing_envelopes(), DATA_ENVELOPE_LIMIT);
        let overflow = pump.enqueue_class(
            &DataMessage::Protected {
                id: FrontendRequestId(33),
                status: super::super::protocol::ReplyStatus::Ok,
                disposition: super::super::protocol::ExecutionDisposition::Completed,
                text: "must not enter".to_owned(),
                scope_fence: None,
            },
            Some(FrontendRequestId(33)),
            OutgoingClass::Protected,
        );
        assert!(overflow.is_err());
        let (read, drained) = pump.pump_read(remaining).unwrap();
        remaining -= read;
        assert_eq!(read, 0);
        assert!(!drained);
        let second_call = pump.pump_write(remaining).unwrap();
        remaining -= second_call;
        assert_eq!(second_call, 0);
        assert_eq!(remaining, 0);

        pump.pump_write(READ_BYTES_PER_TURN).unwrap();
        let mut wire = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match peer.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => wire.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("peer read failed: {error}"),
            }
        }
        let tags: Vec<_> = pump.take_completed_tags().collect();
        assert_eq!(
            tags,
            (1..=RETAINED_OUTCOMES as u64)
                .map(FrontendRequestId)
                .collect::<Vec<_>>()
        );
        let messages: Vec<DataMessage> = FrameDecoder::new(MAX_DATA_FRAME).push(&wire).unwrap();
        assert!(matches!(
            messages.first(),
            Some(DataMessage::Snapshot { generation: 1, .. })
        ));
        let protected: Vec<_> = messages
            .iter()
            .filter_map(|message| match message {
                DataMessage::Protected { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            protected,
            (1..=RETAINED_OUTCOMES as u64)
                .map(FrontendRequestId)
                .collect::<Vec<_>>()
        );
        let snapshots: Vec<_> = messages
            .iter()
            .filter_map(|message| match message {
                DataMessage::Snapshot { generation, .. } => Some(*generation),
                _ => None,
            })
            .collect();
        assert_eq!(snapshots, vec![1, 2]);
        assert_eq!(
            messages
                .iter()
                .filter(|message| matches!(message, DataMessage::ScopeUpdate { .. }))
                .count(),
            1
        );
        assert_eq!(messages.len(), DATA_ENVELOPE_LIMIT);
    }

    #[test]
    fn supervised_data_turn_shares_budget_across_write_then_read() {
        use super::super::protocol::{ExecutionDisposition, ReplyStatus};

        let (mut supervisor, mut peer_data, _peer_control, mut child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        peer_data.set_nonblocking(true).unwrap();
        let id = FrontendRequestId(1);
        supervisor
            .send_data(&DataMessage::Protected {
                id,
                status: ReplyStatus::Ok,
                disposition: ExecutionDisposition::Completed,
                text: "bounded test outcome".to_owned(),
                scope_fence: None,
            })
            .unwrap();
        let incoming = encode_frame(
            &DataMessage::Request {
                id,
                line: "status".to_owned(),
            },
            MAX_DATA_FRAME,
        )
        .unwrap();
        peer_data.write_all(&incoming).unwrap();

        let mut budget = UiTurnBudget::new();
        budget.data_left = 1;
        supervisor
            .pump_data_with_budget(&mut budget.data_left)
            .unwrap();
        assert_eq!(budget.data_left, 0);
        assert!(supervisor.take_published_ids().is_empty());
        assert_eq!(
            supervisor.data.pending(),
            0,
            "the write used the shared turn budget before the read"
        );
        let mut outbound = [0u8; 8];
        assert_eq!(peer_data.read(&mut outbound).unwrap(), 1);

        supervisor
            .pump_data_with_budget(&mut budget.data_left)
            .unwrap();
        assert_eq!(budget.data_left, 0);
        assert_eq!(
            supervisor.data.pending(),
            0,
            "an exhausted second data pump made no progress"
        );
        assert_eq!(
            peer_data.read(&mut outbound).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );

        budget.data_left = READ_BYTES_PER_TURN;
        supervisor
            .pump_data_with_budget(&mut budget.data_left)
            .unwrap();
        assert!(budget.data_left < READ_BYTES_PER_TURN);
        assert_eq!(supervisor.take_published_ids(), vec![id]);
        assert!(
            matches!(supervisor.data.pop(), Some(DataMessage::Request { id: received, line }) if received == id && line == "status")
        );

        child_stdin.write_all(b"token\n").unwrap();
        drop(child_stdin);
        let deadline = Instant::now() + Duration::from_secs(1);
        while supervisor.child_status().unwrap().is_none() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(2));
        }
        supervisor.force_reap().unwrap();
        assert!(supervisor.child_exit.is_some());
    }

    #[test]
    fn owner_turn_budget_caps_nine_prepasses_and_stops_when_exhausted() {
        use super::super::protocol::{
            ExecutionDisposition, MAX_DATA_FRAME, MAX_REPLY_TEXT, ReplyStatus,
        };

        let (mut supervisor, mut peer_data, _peer_control, child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        peer_data.set_nonblocking(true).unwrap();
        let mut data_input_bytes = 0usize;
        for n in 1..=8 {
            supervisor
                .send_data(&DataMessage::Protected {
                    id: FrontendRequestId(n),
                    status: ReplyStatus::Ok,
                    disposition: ExecutionDisposition::Completed,
                    text: "x".repeat(MAX_REPLY_TEXT),
                    scope_fence: None,
                })
                .unwrap();
            let request = encode_frame(
                &DataMessage::Request {
                    id: FrontendRequestId(n),
                    line: "status".to_owned(),
                },
                MAX_DATA_FRAME,
            )
            .unwrap();
            data_input_bytes += request.len();
            peer_data.write_all(&request).unwrap();
        }
        let mut budget = UiTurnBudget::new();
        let mut prior = (
            budget.data_left,
            budget.control_read_left,
            budget.control_write_left,
            budget.control_frames_left,
        );
        let mut data_observed = 0usize;
        let mut data_bytes = [0u8; 8192];
        for call in 0..9 {
            let _ = supervisor.take_events_with_budget(0, &mut budget).unwrap();
            loop {
                match peer_data.read(&mut data_bytes) {
                    Ok(0) => break,
                    Ok(count) => data_observed += count,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) => panic!("data peer read failed: {error}"),
                }
            }
            let current = (
                budget.data_left,
                budget.control_read_left,
                budget.control_write_left,
                budget.control_frames_left,
            );
            assert!(
                current.0 <= prior.0
                    && current.1 <= prior.1
                    && current.2 <= prior.2
                    && current.3 <= prior.3,
                "budget increased across owner prepass {}: prior={prior:?}, current={current:?}",
                call + 1
            );
            assert!(data_observed <= READ_BYTES_PER_TURN);
            prior = current;
        }
        assert!(budget.exhausted());
        assert_eq!(
            budget.data_left, 0,
            "writes consume the shared read/write allowance"
        );
        assert_eq!(
            data_observed + data_input_bytes,
            READ_BYTES_PER_TURN,
            "the shared turn cap counts actual outgoing and incoming UI bytes"
        );
        assert_eq!(
            supervisor
                .take_events_with_budget(0, &mut budget)
                .unwrap()
                .len(),
            0,
            "an exhausted prepass must not make progress"
        );
        assert_eq!(
            supervisor.data.pending(),
            8,
            "decoded request frames remain retained until the next owner turn"
        );
        drop(child_stdin);
    }

    #[test]
    fn owner_turn_budget_caps_control_bytes_and_frames() {
        use super::super::protocol::{ControlMessage, MAX_CONTROL_FRAME, MAX_REASON};

        let (mut supervisor, _peer_data, mut peer_control, child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        peer_control.set_nonblocking(true).unwrap();
        for _ in 0..63 {
            supervisor
                .send_control(ControlMessage::Cancel {
                    reason: "c".repeat(MAX_REASON),
                })
                .unwrap();
        }
        for epoch in 1..=64 {
            peer_control
                .write_all(
                    &encode_frame(&ControlMessage::RenderProgress { epoch }, MAX_CONTROL_FRAME)
                        .unwrap(),
                )
                .unwrap();
        }

        let mut budget = UiTurnBudget::new();
        budget.control_write_left = 1;
        let events = supervisor.take_events_with_budget(0, &mut budget).unwrap();
        assert_eq!(
            events.len(),
            64,
            "the turn should account for the bounded 64-frame control batch"
        );
        assert_eq!(budget.control_frames_left, 0);
        assert_eq!(budget.control_write_left, 0);
        let mut outbound = 0usize;
        let mut bytes = [0u8; 8192];
        loop {
            match peer_control.read(&mut bytes) {
                Ok(0) => break,
                Ok(count) => outbound += count,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("control peer read failed: {error}"),
            }
        }
        assert_eq!(
            outbound, 1,
            "the control write must consume its actual byte allowance"
        );
        let remaining = (
            budget.data_left,
            budget.control_read_left,
            budget.control_write_left,
            budget.control_frames_left,
        );
        assert!(
            supervisor
                .take_events_with_budget(0, &mut budget)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            remaining,
            (
                budget.data_left,
                budget.control_read_left,
                budget.control_write_left,
                budget.control_frames_left,
            ),
            "a subsequent call with an exhausted turn budget must make no progress"
        );
        drop(child_stdin);
    }
}
