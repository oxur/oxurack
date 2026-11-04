use std::collections::VecDeque;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::termios::{self, SetArg, Termios};

use super::protocol::{
    ControlMessage, DataMessage, FrameDecoder, FrontendMode, FrontendRequestId, MAX_CONTROL_FRAME,
    MAX_DATA_FRAME, PROTOCOL_VERSION, RETAINED_OUTCOMES, encode_frame,
};

const STARTUP_LIMIT: Duration = Duration::from_secs(3);
const GRACEFUL_LIMIT: Duration = Duration::from_millis(1_000);
const KILL_REAP_LIMIT: Duration = Duration::from_millis(500);
const DATA_OUTBOX_LIMIT: usize = RETAINED_OUTCOMES + 2;
const CONTROL_OUTBOX_LIMIT: usize = 64;
const READ_BYTES_PER_TURN: usize = 64 * 1024;
const CONTROL_FRAMES_PER_TURN: usize = 64;

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);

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
struct SocketPump<T> {
    stream: UnixStream,
    decoder: FrameDecoder,
    maximum: usize,
    queue_limit: usize,
    incoming: VecDeque<T>,
    outgoing: VecDeque<(Vec<u8>, usize, Option<FrontendRequestId>)>,
    completed_tags: VecDeque<FrontendRequestId>,
}

impl<T> SocketPump<T>
where
    T: for<'de> serde::Deserialize<'de> + serde::Serialize,
{
    fn new(stream: UnixStream, maximum: usize, queue_limit: usize) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        Ok(Self {
            stream,
            decoder: FrameDecoder::new(maximum),
            maximum,
            queue_limit,
            incoming: VecDeque::new(),
            outgoing: VecDeque::new(),
            completed_tags: VecDeque::new(),
        })
    }

    fn enqueue(
        &mut self,
        value: &T,
        tag: Option<FrontendRequestId>,
    ) -> Result<(), SupervisorFailure> {
        if self.outgoing.len() >= self.queue_limit {
            return Err(SupervisorFailure {
                stage: "IPC queue",
                message: "bounded socket outbox is full".to_owned(),
            });
        }
        let frame = encode_frame(value, self.maximum).map_err(|error| SupervisorFailure {
            stage: "IPC encode",
            message: error.to_string(),
        })?;
        self.outgoing.push_back((frame, 0, tag));
        Ok(())
    }

    fn pump_write(&mut self) -> io::Result<usize> {
        let mut written = 0;
        while let Some((frame, offset, tag)) = self.outgoing.front_mut() {
            match self.stream.write(&frame[*offset..]) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "IPC write returned zero",
                    ));
                }
                Ok(count) => {
                    *offset += count;
                    written += count;
                    if *offset == frame.len() {
                        if let Some(tag) = tag.take() {
                            self.completed_tags.push_back(tag);
                        }
                        self.outgoing.pop_front();
                    }
                    if written >= READ_BYTES_PER_TURN {
                        break;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        Ok(written)
    }

    fn pump_read(&mut self) -> io::Result<(usize, bool)> {
        let mut read_total = 0;
        let mut bytes = [0u8; 8_192];
        while read_total < READ_BYTES_PER_TURN {
            match self.stream.read(&mut bytes) {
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
                    if self.incoming.len() + decoded.len() > self.queue_limit {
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

    fn take_completed_tags(&mut self) -> impl Iterator<Item = FrontendRequestId> + '_ {
        self.completed_tags.drain(..)
    }
}

fn frame_io_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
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
    WatchAck,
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
        let saved = termios::tcgetattr(io::stdin()).map_err(|error| SupervisorFailure {
            stage: "terminal baseline",
            message: error.to_string(),
        })?;
        Ok(Self {
            saved,
            restored: false,
        })
    }

    pub(super) fn restore_and_verify(&mut self) -> Result<(), SupervisorFailure> {
        termios::tcsetattr(io::stdin(), SetArg::TCSANOW, &self.saved).map_err(|error| {
            SupervisorFailure {
                stage: "terminal restore",
                message: error.to_string(),
            }
        })?;
        let actual = termios::tcgetattr(io::stdin()).map_err(|error| SupervisorFailure {
            stage: "terminal verify",
            message: error.to_string(),
        })?;
        if actual != self.saved {
            return Err(SupervisorFailure {
                stage: "terminal verify",
                message: "full termios state differs from the captured baseline".to_owned(),
            });
        }
        self.restored = true;
        Ok(())
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if !self.restored {
            let _ = termios::tcsetattr(io::stdin(), SetArg::TCSANOW, &self.saved);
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
    deferred_controls: VecDeque<ParentEvent>,
    published_ids: VecDeque<FrontendRequestId>,
    eof_control_seen: bool,
    eof_data_drained: bool,
}

impl ChildSupervisor {
    pub(super) fn spawn(mode: FrontendMode) -> Result<Self, SupervisorFailure> {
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
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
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
        let deadline = Instant::now() + STARTUP_LIMIT;
        let mut data_stream = None;
        let mut control_stream = None;
        while Instant::now() < deadline && (data_stream.is_none() || control_stream.is_none()) {
            if data_stream.is_none() {
                match data_listener.accept() {
                    Ok((stream, _)) => data_stream = Some(stream),
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                    Err(error) => return fail_child("data accept", error, &mut child, &directory),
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
        let data = match SocketPump::new(data_stream, MAX_DATA_FRAME, DATA_OUTBOX_LIMIT) {
            Ok(pump) => pump,
            Err(error) => return fail_child("data socket setup", error, &mut child, &directory),
        };
        let control = match SocketPump::new(control_stream, MAX_CONTROL_FRAME, CONTROL_OUTBOX_LIMIT)
        {
            Ok(pump) => pump,
            Err(error) => return fail_child("control socket setup", error, &mut child, &directory),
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
            deferred_controls: VecDeque::new(),
            published_ids: VecDeque::new(),
            eof_control_seen: false,
            eof_data_drained: false,
        };
        let handshake_deadline = Instant::now() + STARTUP_LIMIT;
        let mut data_ready = false;
        let mut control_ready = false;
        while Instant::now() < handshake_deadline && (!data_ready || !control_ready) {
            supervisor.pump_control()?;
            supervisor.pump_data()?;
            while let Some(message) = supervisor.data.pop() {
                match message {
                    DataMessage::Ready {
                        version,
                        process_id,
                        mode: child_mode,
                    } if version == PROTOCOL_VERSION
                        && process_id == supervisor.child.id()
                        && child_mode == mode =>
                    {
                        data_ready = true
                    }
                    _ => {
                        return Err(SupervisorFailure {
                            stage: "editor handshake",
                            message: "invalid data-channel identity/version/mode".to_owned(),
                        });
                    }
                }
            }
            while let Some(message) = supervisor.control.pop() {
                match message {
                    ControlMessage::Hello {
                        version,
                        process_id,
                        mode: child_mode,
                    } if version == PROTOCOL_VERSION
                        && process_id == supervisor.child.id()
                        && child_mode == mode =>
                    {
                        control_ready = true
                    }
                    _ => {
                        return Err(SupervisorFailure {
                            stage: "editor handshake",
                            message: "invalid control-channel identity/version/mode".to_owned(),
                        });
                    }
                }
            }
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
    }

    pub(super) fn send_data(&mut self, message: &DataMessage) -> Result<(), SupervisorFailure> {
        let tag = match message {
            DataMessage::Protected { id, .. } => Some(*id),
            _ => None,
        };
        self.data.enqueue(message, tag)
    }

    pub(super) fn send_control(
        &mut self,
        message: ControlMessage,
    ) -> Result<(), SupervisorFailure> {
        self.control.enqueue(&message, None)
    }

    pub(super) fn pump_control(&mut self) -> Result<(), SupervisorFailure> {
        self.control
            .pump_write()
            .map_err(|error| failure("control write", error))?;
        self.control
            .pump_read()
            .map_err(|error| failure("control read", error))?;
        Ok(())
    }

    pub(super) fn pump_data(&mut self) -> Result<bool, SupervisorFailure> {
        self.data
            .pump_write()
            .map_err(|error| failure("data write", error))?;
        self.published_ids.extend(self.data.take_completed_tags());
        let (_, drained) = self
            .data
            .pump_read()
            .map_err(|error| failure("data read", error))?;
        if self.eof_control_seen && drained {
            self.eof_data_drained = true;
        }
        Ok(drained)
    }

    pub(super) fn take_published_ids(&mut self) -> Vec<FrontendRequestId> {
        self.published_ids.drain(..).collect()
    }

    pub(super) fn take_events(
        &mut self,
        max_requests: usize,
    ) -> Result<Vec<ParentEvent>, SupervisorFailure> {
        self.pump_data()?;
        self.pump_control()?;
        let mut control_events = Vec::new();
        for _ in 0..CONTROL_FRAMES_PER_TURN {
            let Some(message) = self.control.pop() else {
                break;
            };
            control_events.push(match message {
                ControlMessage::PaintAck { id } => ParentEvent::PaintAck(id),
                ControlMessage::WatchAck => ParentEvent::WatchAck,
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
        self.pump_data()?;
        let mut events = Vec::new();
        for _ in 0..max_requests {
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
        let mut trailing = Vec::new();
        for event in control_events {
            match &event {
                ParentEvent::Cancel(reason) if reason == "frontend_eof" => {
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
                _ => trailing.push(event),
            }
        }
        events.splice(0..0, urgent);
        events.extend(trailing);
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
                self.restore_terminal()?;
                self.remove_owned_paths()?;
                return Ok(true);
            }
            let _ = self.control.pump_write();
            if let Err(error) = self.pump_data() {
                if error.stage == "data read"
                    && error.message == "IPC peer closed"
                    && self.wait_for_exit(KILL_REAP_LIMIT)?
                {
                    self.graceful = true;
                    self.restore_terminal()?;
                    self.remove_owned_paths()?;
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
                    self.restore_terminal()?;
                    self.remove_owned_paths()?;
                    return Ok(true);
                }
                return Err(error);
            }
            if self.child_status()?.is_some() {
                self.graceful = true;
                self.restore_terminal()?;
                self.remove_owned_paths()?;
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
        self.restore_terminal()?;
        self.remove_owned_paths()?;
        Ok(())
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
        fs::remove_file(self.directory.join("d"))
            .map_err(|error| failure("remove data socket", error))?;
        fs::remove_file(self.directory.join("c"))
            .map_err(|error| failure("remove control socket", error))?;
        fs::remove_dir(&self.directory)
            .map_err(|error| failure("remove private directory", error))?;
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
            let _ = self.restore_terminal();
            let _ = self.remove_owned_paths();
        }
    }
}

fn create_private_directory() -> Result<PathBuf, SupervisorFailure> {
    let nonce = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let path = PathBuf::from("/tmp").join(format!("oxurack-ui-{}-{nonce}", std::process::id()));
    if path.as_os_str().len() > 70 {
        return Err(SupervisorFailure {
            stage: "private directory",
            message: "Unix socket directory path exceeds safe limit".to_owned(),
        });
    }
    let mut builder = fs::DirBuilder::new();
    builder.mode(0o700);
    builder
        .create(&path)
        .map_err(|error| failure("private directory", error))?;
    Ok(path)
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

    #[test]
    fn private_directory_uses_short_owned_unique_name() {
        let first = create_private_directory().unwrap();
        let second = create_private_directory().unwrap();
        assert_ne!(first, second);
        assert!(first.as_os_str().len() < 80);
        let metadata = fs::metadata(&first).unwrap();
        assert_eq!(metadata.permissions().mode() & 0o777, 0o700);
        fs::remove_dir(first).unwrap();
        fs::remove_dir(second).unwrap();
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
            data: SocketPump::new(data, MAX_DATA_FRAME, DATA_OUTBOX_LIMIT).unwrap(),
            control: SocketPump::new(control, MAX_CONTROL_FRAME, CONTROL_OUTBOX_LIMIT).unwrap(),
            directory: directory.clone(),
            terminal: None,
            child_exit: None,
            forced_kill: false,
            graceful: false,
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
}
