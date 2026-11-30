use std::error::Error;
use std::io::Write;
use std::time::Instant;

use oxurack::MidiOutputEvent;

/// A private event-level seam. Synchronous writers keep the original line
/// format; the Unix helper sink reserves owned rows before any native send.
pub(super) trait TraceSink {
    fn reserve_batch(&mut self, count: usize) -> Result<(), Box<dyn Error>>;
    fn commit_reserved(&mut self, event: MidiOutputEvent) -> Result<(), Box<dyn Error>>;
    fn release_unused(&mut self);
    fn flush_batch(&mut self) -> Result<(), Box<dyn Error>>;

    fn service(&mut self, _now: Instant) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn begin_stop(&mut self, _now: Instant) {}

    fn is_drained(&self) -> bool {
        true
    }

    fn force_reap(&mut self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn record_generated(&mut self, _count: usize) {}
    fn record_native_attempt(&mut self) {}
    fn record_native_success(&mut self) {}
    fn record_native_unsent(&mut self, _count: usize) {}
    fn record_trace_omitted(&mut self, _count: usize) {}

    fn status(&self) -> String {
        String::new()
    }
}

impl<W: Write> TraceSink for W {
    fn reserve_batch(&mut self, _count: usize) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn commit_reserved(&mut self, event: MidiOutputEvent) -> Result<(), Box<dyn Error>> {
        let [status, data1, data2] = event.message.to_bytes();
        writeln!(
            self,
            "{}|{status:02X} {data1:02X} {data2:02X}",
            event.sample
        )?;
        Ok(())
    }

    fn release_unused(&mut self) {}

    fn flush_batch(&mut self) -> Result<(), Box<dyn Error>> {
        self.flush()?;
        Ok(())
    }
}

#[cfg(unix)]
mod unix {
    use std::collections::VecDeque;
    use std::error::Error;
    use std::fmt::Display;
    use std::fs;
    use std::io::{self, Read, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, ExitStatus, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    use oxurack::MidiOutputEvent;
    use serde::{Deserialize, Serialize};

    use super::TraceSink;

    const VERSION: u16 = 1;
    const MAX_FRAME: usize = 16_384;
    const MAX_CONTROL: usize = 4_096;
    const MAX_ROWS: usize = 64;
    const IPC_TURN: usize = 16_384;
    const STARTUP_LIMIT: Duration = Duration::from_secs(3);
    const DRAIN_LIMIT: Duration = Duration::from_millis(1_500);
    const GRACEFUL_LIMIT: Duration = Duration::from_millis(1_000);
    const KILL_LIMIT: Duration = Duration::from_millis(500);
    const STALL_LIMIT: Duration = Duration::from_millis(500);

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    struct TraceRow {
        id: u64,
        sample: u64,
        status: u8,
        data1: u8,
        data2: u8,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    enum ParentMessage {
        Batch { rows: Vec<TraceRow> },
        Shutdown,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    enum ChildMessage {
        Ready { version: u16, process_id: u32 },
        Ack { first: u64, last: u64 },
        Failure { message: String },
    }

    #[derive(Debug)]
    struct RetainedRow {
        row: TraceRow,
        committed_at: Instant,
    }

    #[derive(Debug)]
    struct PendingFrame {
        bytes: Vec<u8>,
        offset: usize,
        range: Option<(u64, u64, usize)>,
        shutdown: bool,
    }

    #[derive(Debug)]
    struct Core {
        capacity: usize,
        rows: VecDeque<RetainedRow>,
        reserved: usize,
        next_id: Option<u64>,
        inflight: Option<(u64, u64, usize)>,
        outgoing: Option<PendingFrame>,
        last_acked: u64,
        high_water: usize,
        generated: u64,
        native_attempted: u64,
        native_succeeded: u64,
        native_unsent: u64,
        trace_omitted: u64,
        committed_total: u64,
        acked_total: u64,
        failure: Option<String>,
        failure_reported: bool,
    }

    impl Core {
        fn new(capacity: usize) -> Self {
            Self {
                capacity,
                rows: VecDeque::with_capacity(capacity),
                reserved: 0,
                next_id: Some(1),
                inflight: None,
                outgoing: None,
                last_acked: 0,
                high_water: 0,
                generated: 0,
                native_attempted: 0,
                native_succeeded: 0,
                native_unsent: 0,
                trace_omitted: 0,
                committed_total: 0,
                acked_total: 0,
                failure: None,
                failure_reported: false,
            }
        }

        fn fail(&mut self, message: impl Into<String>) {
            if self.failure.is_none() {
                self.failure = Some(message.into());
            }
        }

        fn reserve(&mut self, count: usize) -> Result<(), String> {
            if count == 0 {
                return Ok(());
            }
            if let Some(failure) = &self.failure {
                return Err(format!("trace sink has failed: {failure}"));
            }
            if self.reserved != 0 {
                return Err("trace reservation already active".to_owned());
            }
            if self.rows.len().saturating_add(count) > self.capacity {
                return Err(format!(
                    "trace capacity {} rejects batch of {count} with {} unacknowledged rows",
                    self.capacity,
                    self.rows.len()
                ));
            }
            let last = self
                .next_id
                .ok_or_else(|| "trace sequence identifier exhausted".to_owned())?
                .checked_add((count - 1) as u64)
                .ok_or_else(|| "trace sequence identifier exhausted".to_owned())?;
            let _ = last;
            self.reserved = count;
            self.high_water = self.high_water.max(self.rows.len() + self.reserved);
            Ok(())
        }

        fn commit(&mut self, event: MidiOutputEvent) -> Result<(), String> {
            let [status, data1, data2] = event.message.to_bytes();
            self.commit_row(TraceRow {
                id: 0,
                sample: event.sample,
                status,
                data1,
                data2,
            })
        }

        fn commit_row(&mut self, mut row: TraceRow) -> Result<(), String> {
            if self.reserved == 0 {
                return Err("trace row committed without a reservation".to_owned());
            }
            let id = self
                .next_id
                .ok_or_else(|| "trace sequence identifier exhausted".to_owned())?;
            self.next_id = id.checked_add(1);
            row.id = id;
            self.rows.push_back(RetainedRow {
                row,
                committed_at: Instant::now(),
            });
            self.reserved -= 1;
            self.committed_total += 1;
            self.high_water = self.high_water.max(self.rows.len() + self.reserved);
            Ok(())
        }

        fn validate_ack(&mut self, first: u64, last: u64) -> Result<bool, String> {
            if first == 0 || first > last || last - first >= MAX_ROWS as u64 {
                return Err("trace ACK has an invalid range".to_owned());
            }
            if last <= self.last_acked {
                return Ok(false);
            }
            let Some((expected_first, expected_last, count)) = self.inflight else {
                return Err("trace ACK arrived with no in-flight batch".to_owned());
            };
            if (first, last) != (expected_first, expected_last)
                || count != (last - first + 1) as usize
            {
                return Err(format!(
                    "trace ACK range {first}..={last} does not match in-flight {expected_first}..={expected_last}"
                ));
            }
            for expected in first..=last {
                let Some(row) = self.rows.pop_front() else {
                    return Err("trace ACK exceeds retained queue".to_owned());
                };
                if row.row.id != expected {
                    return Err("trace retained sequence is not contiguous".to_owned());
                }
            }
            self.last_acked = last;
            self.acked_total += count as u64;
            self.inflight = None;
            Ok(true)
        }

        fn status(&self) -> String {
            let inflight = self.inflight.map_or(0, |(_, _, count)| count);
            format!(
                "trace capacity={} reserved={} committed_rows={} stdout_write_acked_rows={} queued_not_inflight_rows={} in_flight_unknown_rows={} high_water={} generated={} native_attempted={} native_succeeded={} native_unsent={} trace_omitted={}{}",
                self.capacity,
                self.reserved,
                self.committed_total,
                self.acked_total,
                self.rows.len().saturating_sub(inflight),
                inflight,
                self.high_water,
                self.generated,
                self.native_attempted,
                self.native_succeeded,
                self.native_unsent,
                self.trace_omitted,
                self.failure
                    .as_ref()
                    .map_or_else(String::new, |failure| format!(" failure={failure}")),
            )
        }

        fn oldest_age(&self, now: Instant) -> Option<Duration> {
            self.rows
                .front()
                .map(|row| now.saturating_duration_since(row.committed_at))
        }
    }

    pub struct ProcessTrace {
        core: Core,
        stream: UnixStream,
        decoder: super::super::protocol::FrameDecoder,
        child: Child,
        directory: PathBuf,
        outgoing_sent: usize,
        shutdown_requested: bool,
        shutdown_sent: bool,
        shutdown_sent_at: Option<Instant>,
        child_exit: Option<ExitStatus>,
        paths_removed: bool,
    }

    impl ProcessTrace {
        pub fn spawn(capacity: usize) -> Result<Self, Box<dyn Error>> {
            if !(1..=65_536).contains(&capacity) {
                return Err(format!("trace capacity must be in 1..=65536, got {capacity}").into());
            }
            let directory = create_private_directory()?;
            let socket_path = directory.join("t");
            let listener = match UnixListener::bind(&socket_path) {
                Ok(listener) => listener,
                Err(error) => {
                    return Err(startup_setup_failure(&directory, error));
                }
            };
            if let Err(error) = listener.set_nonblocking(true) {
                return Err(startup_setup_failure(&directory, error));
            }
            let executable = match std::env::current_exe() {
                Ok(executable) => executable,
                Err(error) => {
                    return Err(startup_setup_failure(&directory, error));
                }
            };
            let mut child = match Command::new(executable)
                .arg("--trace-worker")
                .arg(&directory)
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => child,
                Err(error) => {
                    return Err(startup_setup_failure(&directory, error));
                }
            };
            let deadline = Instant::now() + STARTUP_LIMIT;
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        if Instant::now() >= deadline {
                            return Err(startup_failure(
                                &mut child,
                                &directory,
                                "trace helper startup connection timed out",
                            ));
                        }
                        match child.try_wait() {
                            Ok(Some(status)) => {
                                return Err(startup_failure(
                                    &mut child,
                                    &directory,
                                    format!("trace helper exited during startup: {status}"),
                                ));
                            }
                            Err(error) => {
                                return Err(startup_failure(&mut child, &directory, error));
                            }
                            Ok(None) => {}
                        }
                        thread::sleep(Duration::from_millis(2));
                    }
                    Err(error) => {
                        return Err(startup_failure(&mut child, &directory, error));
                    }
                }
            };
            let mut decoder = super::super::protocol::FrameDecoder::new(MAX_CONTROL);
            if let Err(error) = stream.set_nonblocking(true) {
                return Err(startup_failure(&mut child, &directory, error));
            }
            let message = match read_startup_until(&mut stream, &mut decoder, deadline) {
                Ok(message) => message,
                Err(error) => return Err(startup_failure(&mut child, &directory, error)),
            };
            if let Err(error) = validate_ready(message, child.id()) {
                return Err(startup_failure(&mut child, &directory, error));
            }
            Ok(Self {
                core: Core::new(capacity),
                stream,
                decoder,
                child,
                directory,
                outgoing_sent: 0,
                shutdown_requested: false,
                shutdown_sent: false,
                shutdown_sent_at: None,
                child_exit: None,
                paths_removed: false,
            })
        }

        pub fn drain_deadline() -> Duration {
            DRAIN_LIMIT
        }

        fn schedule_batch(&mut self) -> Result<(), String> {
            if self.core.inflight.is_some()
                || self.core.rows.is_empty()
                || self.core.outgoing.is_some()
            {
                return Ok(());
            }
            let count = self.core.rows.len().min(MAX_ROWS);
            let first = self.core.rows.front().expect("nonempty trace queue").row.id;
            let last = self
                .core
                .rows
                .get(count - 1)
                .expect("bounded trace range")
                .row
                .id;
            let rows = self
                .core
                .rows
                .iter()
                .take(count)
                .map(|retained| retained.row)
                .collect::<Vec<_>>();
            let frame =
                super::super::protocol::encode_frame(&ParentMessage::Batch { rows }, MAX_FRAME)
                    .map_err(|error| error.to_string())?;
            self.core.outgoing = Some(PendingFrame {
                bytes: frame,
                offset: 0,
                range: Some((first, last, count)),
                shutdown: false,
            });
            self.outgoing_sent = 0;
            Ok(())
        }

        fn schedule_shutdown(&mut self) -> Result<(), String> {
            if self.shutdown_requested
                && self.core.rows.is_empty()
                && self.core.reserved == 0
                && self.core.inflight.is_none()
                && self.core.outgoing.is_none()
                && !self.shutdown_sent
            {
                let frame =
                    super::super::protocol::encode_frame(&ParentMessage::Shutdown, MAX_CONTROL)
                        .map_err(|error| error.to_string())?;
                self.core.outgoing = Some(PendingFrame {
                    bytes: frame,
                    offset: 0,
                    range: None,
                    shutdown: true,
                });
                self.outgoing_sent = 0;
            }
            Ok(())
        }

        fn process_message(&mut self, message: ChildMessage) -> Result<(), String> {
            match message {
                ChildMessage::Ack { first, last } => {
                    if self.core.validate_ack(first, last)? {
                        self.outgoing_sent = 0;
                    }
                    Ok(())
                }
                ChildMessage::Failure { message } if message.len() <= MAX_CONTROL => {
                    Err(format!("trace helper write failed: {message}"))
                }
                ChildMessage::Failure { .. } => {
                    Err("trace helper error exceeds 4096 bytes".to_owned())
                }
                ChildMessage::Ready { .. } => {
                    Err("unexpected trace helper handshake message".to_owned())
                }
            }
        }

        fn read_available(&mut self, budget: &mut usize) -> Result<(), String> {
            let mut buffer = [0_u8; 4096];
            while *budget > 0 {
                let limit = buffer.len().min(*budget);
                match self.stream.read(&mut buffer[..limit]) {
                    Ok(0) => {
                        self.decoder
                            .finish()
                            .map_err(|error| format!("trace IPC EOF: {error}"))?;
                        if self.shutdown_sent
                            && self.core.rows.is_empty()
                            && self.core.inflight.is_none()
                        {
                            return Ok(());
                        }
                        return Err("trace IPC peer closed before shutdown".to_owned());
                    }
                    Ok(count) => {
                        *budget -= count;
                        let messages: Vec<ChildMessage> = self
                            .decoder
                            .push(&buffer[..count])
                            .map_err(|error| format!("invalid trace IPC frame: {error}"))?;
                        for message in messages {
                            self.process_message(message)?;
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                    Err(error) => return Err(format!("trace IPC read failed: {error}")),
                }
            }
            Ok(())
        }

        fn write_available(&mut self, budget: &mut usize) -> Result<(), String> {
            while *budget > 0 {
                let Some(frame) = self.core.outgoing.as_mut() else {
                    return Ok(());
                };
                let available = frame.bytes.len().saturating_sub(frame.offset).min(*budget);
                if available == 0 {
                    return Ok(());
                }
                match self
                    .stream
                    .write(&frame.bytes[frame.offset..frame.offset + available])
                {
                    Ok(0) => return Err("trace IPC write returned zero".to_owned()),
                    Ok(count) => {
                        frame.offset += count;
                        *budget -= count;
                        self.outgoing_sent += count;
                        if frame.offset == frame.bytes.len() {
                            let completed =
                                self.core.outgoing.take().expect("outgoing frame exists");
                            if completed.shutdown {
                                self.shutdown_sent = true;
                                self.shutdown_sent_at = Some(Instant::now());
                            }
                            if completed.range.is_some() {
                                self.core.inflight = completed.range;
                            }
                            return Ok(());
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                    Err(error) => return Err(format!("trace IPC write failed: {error}")),
                }
            }
            Ok(())
        }

        fn observe_exit(&mut self) -> Result<(), String> {
            if self.child_exit.is_none() {
                self.child_exit = self
                    .child
                    .try_wait()
                    .map_err(|error| format!("trace helper status failed: {error}"))?;
            }
            if let Some(status) = self.child_exit {
                if self.shutdown_sent
                    && status.success()
                    && self.core.rows.is_empty()
                    && self.core.inflight.is_none()
                {
                    self.remove_owned_directory()
                        .map_err(|error| format!("trace helper path cleanup failed: {error}"))?;
                    return Ok(());
                }
                return Err(format!("trace helper exited before clean drain: {status}"));
            }
            if self.shutdown_sent_at.is_some_and(|started| {
                Instant::now().saturating_duration_since(started) >= GRACEFUL_LIMIT
            }) {
                return Err("trace helper exceeded the 1000ms graceful shutdown bound".to_owned());
            }
            Ok(())
        }

        fn remove_owned_directory(&mut self) -> io::Result<()> {
            if self.child_exit.is_none() {
                return Err(io::Error::other(
                    "cannot remove trace IPC path before actual child reap",
                ));
            }
            if self.paths_removed {
                return Ok(());
            }
            fs::remove_file(self.directory.join("t"))?;
            fs::remove_dir(&self.directory)?;
            self.paths_removed = true;
            Ok(())
        }

        pub(super) fn deadline_expired(&self, now: Instant) -> bool {
            self.core
                .oldest_age(now)
                .is_some_and(|age| age >= STALL_LIMIT)
        }
    }

    impl TraceSink for ProcessTrace {
        fn reserve_batch(&mut self, count: usize) -> Result<(), Box<dyn Error>> {
            self.core
                .reserve(count)
                .map_err(io::Error::other)
                .map_err(Into::into)
        }

        fn commit_reserved(&mut self, event: MidiOutputEvent) -> Result<(), Box<dyn Error>> {
            self.core
                .commit(event)
                .map_err(io::Error::other)
                .map_err(Into::into)
        }

        fn release_unused(&mut self) {
            self.core.reserved = 0;
        }

        fn flush_batch(&mut self) -> Result<(), Box<dyn Error>> {
            Ok(())
        }

        fn service(&mut self, now: Instant) -> Result<(), Box<dyn Error>> {
            let mut budget = IPC_TURN;
            let mut read_budget = budget.min(8_192);
            if let Err(message) = self.read_available(&mut read_budget) {
                self.core.fail(message);
            }
            budget -= IPC_TURN.min(8_192) - read_budget;
            if let Err(message) = self.observe_exit() {
                self.core.fail(message);
            }
            if self.core.failure.is_none() && self.deadline_expired(now) {
                self.core.fail(
                    "oldest committed trace row exceeded 500ms observed-service deadline"
                        .to_owned(),
                );
            }
            if self.core.failure.is_none() || self.shutdown_requested {
                if let Err(message) = self.schedule_batch() {
                    self.core.fail(message);
                }
                if let Err(message) = self.schedule_shutdown() {
                    self.core.fail(message);
                }
                if let Err(message) = self.write_available(&mut budget) {
                    self.core.fail(message);
                }
            }
            if let Some(failure) = &self.core.failure
                && !self.core.failure_reported
            {
                self.core.failure_reported = true;
                return Err(io::Error::other(failure.clone()).into());
            }
            Ok(())
        }

        fn begin_stop(&mut self, _now: Instant) {
            self.shutdown_requested = true;
        }

        fn is_drained(&self) -> bool {
            self.core.rows.is_empty()
                && self.core.reserved == 0
                && self.core.inflight.is_none()
                && self.shutdown_sent
                && self.child_exit.is_some_and(|status| status.success())
                && self.paths_removed
                && self.core.failure.is_none()
        }

        fn force_reap(&mut self) -> Result<(), Box<dyn Error>> {
            if self.child_exit.is_none() {
                if self.child.try_wait()?.is_none() {
                    self.child.kill()?;
                    let deadline = Instant::now() + KILL_LIMIT;
                    while Instant::now() < deadline {
                        if let Some(status) = self.child.try_wait()? {
                            self.child_exit = Some(status);
                            break;
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                    if self.child_exit.is_none() {
                        self.child_exit = self.child.try_wait()?;
                    }
                } else {
                    self.child_exit = self.child.try_wait()?;
                }
            }
            let Some(status) = self.child_exit else {
                return Err("trace helper remained unreaped after 500ms kill bound".into());
            };
            self.remove_owned_directory()?;
            Err(format!("forced trace helper recovery; {status}").into())
        }

        fn record_generated(&mut self, count: usize) {
            self.core.generated = self.core.generated.saturating_add(count as u64);
        }

        fn record_native_attempt(&mut self) {
            self.core.native_attempted = self.core.native_attempted.saturating_add(1);
        }

        fn record_native_success(&mut self) {
            self.core.native_succeeded = self.core.native_succeeded.saturating_add(1);
        }

        fn record_native_unsent(&mut self, count: usize) {
            self.core.native_unsent = self.core.native_unsent.saturating_add(count as u64);
        }

        fn record_trace_omitted(&mut self, count: usize) {
            self.core.trace_omitted = self.core.trace_omitted.saturating_add(count as u64);
        }

        fn status(&self) -> String {
            let in_flight = self.core.inflight.map_or(0, |(_, _, count)| count);
            let written_unacked = if self.core.inflight.is_some() && self.core.outgoing.is_none() {
                in_flight
            } else {
                0
            };
            format!(
                "{} last_ipc_frame_bytes_sent={} batch_frame_written_without_stdout_ACK_rows={} shutdown_sent={} helper_exit={:?} paths_removed={}",
                self.core.status(),
                self.outgoing_sent,
                written_unacked,
                self.shutdown_sent,
                self.child_exit,
                self.paths_removed
            )
        }
    }

    impl Drop for ProcessTrace {
        fn drop(&mut self) {
            if self.child_exit.is_none() {
                let _ = terminate_and_reap(&mut self.child);
                self.child_exit = self.child.try_wait().ok().flatten();
            }
            if self.child_exit.is_some() {
                let _ = self.remove_owned_directory();
            }
        }
    }

    fn read_startup_until(
        stream: &mut UnixStream,
        decoder: &mut super::super::protocol::FrameDecoder,
        deadline: Instant,
    ) -> Result<ChildMessage, Box<dyn Error>> {
        let mut bytes = [0_u8; 4096];
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Err("trace helper startup exceeded its absolute deadline".into());
            }
            match stream.read(&mut bytes) {
                Ok(0) => {
                    decoder
                        .finish()
                        .map_err(|error| format!("trace helper startup EOF: {error}"))?;
                    return Err("trace helper closed before Ready".into());
                }
                Ok(count) => {
                    let messages: Vec<ChildMessage> = decoder.push(&bytes[..count])?;
                    if messages.len() > 1 {
                        return Err("trace helper sent multiple startup frames".into());
                    }
                    if let Some(message) = messages.into_iter().next() {
                        return Ok(message);
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if !remaining.is_zero() {
                        thread::sleep(Duration::from_millis(2).min(remaining));
                    }
                }
                Err(error) => return Err(error.into()),
            }
        }
    }

    fn validate_ready(message: ChildMessage, expected_process_id: u32) -> Result<(), &'static str> {
        match message {
            ChildMessage::Ready {
                version,
                process_id,
            } if version == VERSION && process_id == expected_process_id => Ok(()),
            _ => Err("trace helper sent an invalid version/PID handshake"),
        }
    }

    fn create_private_directory() -> io::Result<PathBuf> {
        let directory = tempfile::Builder::new()
            .prefix("oxurack-trace-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")
            .map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("failed to create trace IPC directory under /tmp: {error}"),
                )
            })?;
        if directory.path().as_os_str().len() > 70 {
            return Err(io::Error::other(
                "trace socket directory path under /tmp exceeds safe limit",
            ));
        }
        Ok(directory.keep())
    }

    fn remove_private_directory(directory: &Path) -> io::Result<()> {
        let mut errors = Vec::new();
        if let Err(error) = fs::remove_file(directory.join("t"))
            && error.kind() != io::ErrorKind::NotFound
        {
            errors.push(format!("trace socket cleanup failed: {error}"));
        }
        if let Err(error) = fs::remove_dir(directory)
            && error.kind() != io::ErrorKind::NotFound
        {
            errors.push(format!("trace directory cleanup failed: {error}"));
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(io::Error::other(errors.join("; ")))
        }
    }

    fn startup_setup_failure(directory: &Path, cause: impl Display) -> Box<dyn Error> {
        let primary = cause.to_string();
        match remove_private_directory(directory) {
            Ok(()) => io::Error::other(primary).into(),
            Err(cleanup) => io::Error::other(format!(
                "{primary}; trace startup path cleanup failed: {cleanup}"
            ))
            .into(),
        }
    }

    fn terminate_and_reap(child: &mut Child) -> io::Result<()> {
        if child.try_wait()?.is_none() {
            child.kill()?;
            let deadline = Instant::now() + KILL_LIMIT;
            while Instant::now() < deadline {
                if child.try_wait()?.is_some() {
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(5));
            }
            if child.try_wait()?.is_none() {
                return Err(io::Error::other("trace helper remained unreaped"));
            }
        }
        Ok(())
    }

    fn startup_failure(child: &mut Child, directory: &Path, cause: impl Display) -> Box<dyn Error> {
        let mut detail = cause.to_string();
        if let Err(error) = terminate_and_reap(child) {
            detail.push_str(&format!("; trace helper cleanup failed: {error}"));
        }
        match child.try_wait() {
            Ok(Some(_)) => {
                if let Err(error) = fs::remove_file(directory.join("t")) {
                    detail.push_str(&format!("; trace socket cleanup failed: {error}"));
                }
                if let Err(error) = fs::remove_dir(directory) {
                    detail.push_str(&format!("; trace directory cleanup failed: {error}"));
                }
            }
            Ok(None) => detail.push_str("; trace helper remained unreaped; IPC path retained"),
            Err(error) => detail.push_str(&format!("; trace helper reap check failed: {error}")),
        }
        io::Error::other(detail).into()
    }

    fn read_frame(stream: &mut UnixStream) -> Result<ParentMessage, Box<dyn Error>> {
        let mut header = [0_u8; 4];
        stream.read_exact(&mut header)?;
        let length = u32::from_be_bytes(header) as usize;
        if length == 0 || length > MAX_FRAME {
            return Err("trace frame length is outside the bounded protocol".into());
        }
        let mut payload = vec![0_u8; length];
        stream.read_exact(&mut payload)?;
        Ok(serde_json::from_slice(&payload)?)
    }

    fn send_child(stream: &mut UnixStream, message: &ChildMessage) -> Result<(), Box<dyn Error>> {
        let frame = super::super::protocol::encode_frame(message, MAX_CONTROL)?;
        stream.write_all(&frame)?;
        Ok(())
    }

    fn render_row(output: &mut impl Write, row: TraceRow) -> io::Result<()> {
        writeln!(
            output,
            "{}|{:02X} {:02X} {:02X}",
            row.sample, row.status, row.data1, row.data2
        )
    }

    fn write_batch_and_ack(
        output: &mut impl Write,
        stream: &mut UnixStream,
        rows: &[TraceRow],
        first: u64,
        last: u64,
    ) -> Result<(), Box<dyn Error>> {
        for row in rows {
            if let Err(error) = render_row(output, *row) {
                let message = format!("stdout write failed: {error}");
                let bounded = super::super::protocol::bounded_text(&message, MAX_CONTROL);
                let _ = send_child(stream, &ChildMessage::Failure { message: bounded });
                return Err(Box::new(error));
            }
        }
        if let Err(error) = output.flush() {
            let message = format!("stdout flush failed: {error}");
            let bounded = super::super::protocol::bounded_text(&message, MAX_CONTROL);
            let _ = send_child(stream, &ChildMessage::Failure { message: bounded });
            return Err(Box::new(error));
        }
        send_child(stream, &ChildMessage::Ack { first, last })
    }

    fn validate_rows(
        rows: &[TraceRow],
        expected_id: &mut Option<u64>,
    ) -> Result<(u64, u64), String> {
        if rows.is_empty() || rows.len() > MAX_ROWS {
            return Err("trace batch must contain 1..=64 rows".to_owned());
        }
        let first = rows[0].id;
        for (offset, row) in rows.iter().enumerate() {
            if Some(row.id) != *expected_id
                || (offset > 0 && rows[offset - 1].id.checked_add(1) != Some(row.id))
            {
                return Err("trace batch IDs are not the next contiguous range".to_owned());
            }
            *expected_id = row.id.checked_add(1);
        }
        Ok((first, rows.last().expect("validated nonempty batch").id))
    }

    pub(super) fn run_worker(directory: &Path) -> Result<(), Box<dyn Error>> {
        // Ctrl-C is sent to the foreground process group. Keep the helper alive
        // while the parent performs its authoritative bounded trace drain.
        ctrlc::set_handler(|| {})?;
        let metadata = fs::metadata(directory)?;
        if !metadata.is_dir() {
            return Err("trace worker path is not a directory".into());
        }
        let mut stream = UnixStream::connect(directory.join("t"))?;
        send_child(
            &mut stream,
            &ChildMessage::Ready {
                version: VERSION,
                process_id: std::process::id(),
            },
        )?;
        let mut expected_id = Some(1_u64);
        loop {
            match read_frame(&mut stream)? {
                ParentMessage::Shutdown => return Ok(()),
                ParentMessage::Batch { rows } => {
                    let (first, last) = validate_rows(&rows, &mut expected_id)?;
                    let mut stdout = io::stdout().lock();
                    write_batch_and_ack(&mut stdout, &mut stream, &rows, first, last)?;
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::os::unix::net::UnixStream;

        fn row(sample: u64, status: u8, data1: u8, data2: u8) -> TraceRow {
            TraceRow {
                id: 0,
                sample,
                status,
                data1,
                data2,
            }
        }

        struct ControlledWriter {
            bytes: Vec<u8>,
            limit: Option<usize>,
            fail_flush: bool,
        }

        impl Write for ControlledWriter {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if self.limit.is_some_and(|limit| self.bytes.len() >= limit) {
                    return Err(io::Error::other("injected prefix write failure"));
                }
                let count = self.limit.map_or(bytes.len(), |limit| {
                    bytes.len().min(limit - self.bytes.len())
                });
                self.bytes.extend_from_slice(&bytes[..count]);
                Ok(count)
            }

            fn flush(&mut self) -> io::Result<()> {
                if self.fail_flush {
                    Err(io::Error::other("injected flush failure"))
                } else {
                    Ok(())
                }
            }
        }

        fn read_child_frame(stream: &mut UnixStream) -> ChildMessage {
            let mut header = [0_u8; 4];
            stream.read_exact(&mut header).unwrap();
            let length = u32::from_be_bytes(header) as usize;
            let mut payload = vec![0; length];
            stream.read_exact(&mut payload).unwrap();
            serde_json::from_slice(&payload).unwrap()
        }

        fn process_trace_pair() -> (ProcessTrace, UnixStream) {
            process_trace_pair_with_capacity(4)
        }

        fn process_trace_pair_with_capacity(capacity: usize) -> (ProcessTrace, UnixStream) {
            let directory = create_private_directory().unwrap();
            fs::write(directory.join("t"), []).unwrap();
            let child = Command::new("sh")
                .arg("-c")
                .arg("read token")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let (stream, peer) = UnixStream::pair().unwrap();
            stream.set_nonblocking(true).unwrap();
            (
                ProcessTrace {
                    core: Core::new(capacity),
                    stream,
                    decoder: super::super::super::protocol::FrameDecoder::new(MAX_CONTROL),
                    child,
                    directory,
                    outgoing_sent: 0,
                    shutdown_requested: false,
                    shutdown_sent: false,
                    shutdown_sent_at: None,
                    child_exit: None,
                    paths_removed: false,
                },
                peer,
            )
        }

        #[test]
        fn private_directory_uses_short_owned_unique_name() {
            use std::os::unix::fs::PermissionsExt;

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
                        .starts_with("oxurack-trace-")
                );
                assert!(directory.as_os_str().len() <= 70);
                let metadata = fs::metadata(directory).unwrap();
                assert_eq!(metadata.permissions().mode() & 0o777, 0o700);
            }
            remove_private_directory(&first).unwrap();
            remove_private_directory(&second).unwrap();
        }

        #[test]
        fn startup_trickle_must_not_extend_one_absolute_deadline() {
            let (mut reader, mut writer) = UnixStream::pair().unwrap();
            reader.set_nonblocking(true).unwrap();
            let frame = super::super::super::protocol::encode_frame(
                &ChildMessage::Ready {
                    version: VERSION,
                    process_id: 7,
                },
                MAX_CONTROL,
            )
            .unwrap();
            let writer_thread = thread::spawn(move || {
                for byte in frame {
                    if writer.write_all(&[byte]).is_err() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
            });
            let started = Instant::now();
            let mut decoder = super::super::super::protocol::FrameDecoder::new(MAX_CONTROL);
            let result = read_startup_until(
                &mut reader,
                &mut decoder,
                started + Duration::from_millis(80),
            );
            let elapsed = started.elapsed();
            writer_thread.join().unwrap();

            assert!(
                elapsed < Duration::from_millis(150),
                "startup trickle outlived its absolute budget: {elapsed:?}; result={result:?}"
            );
            assert!(result.is_err(), "partial Ready must time out");
        }

        #[test]
        fn startup_reader_services_would_block_and_fragmented_ready() {
            let (mut reader, mut writer) = UnixStream::pair().unwrap();
            reader.set_nonblocking(true).unwrap();
            let frame = super::super::super::protocol::encode_frame(
                &ChildMessage::Ready {
                    version: VERSION,
                    process_id: 17,
                },
                MAX_CONTROL,
            )
            .unwrap();
            let writer_thread = thread::spawn(move || {
                thread::sleep(Duration::from_millis(15));
                for chunk in frame.chunks(3) {
                    writer.write_all(chunk).unwrap();
                    thread::sleep(Duration::from_millis(2));
                }
            });
            let mut decoder = super::super::super::protocol::FrameDecoder::new(MAX_CONTROL);
            let message = read_startup_until(
                &mut reader,
                &mut decoder,
                Instant::now() + Duration::from_millis(500),
            )
            .unwrap();
            writer_thread.join().unwrap();
            validate_ready(message, 17).unwrap();

            assert!(
                validate_ready(
                    ChildMessage::Ready {
                        version: VERSION + 1,
                        process_id: 17,
                    },
                    17,
                )
                .is_err()
            );
            assert!(
                validate_ready(
                    ChildMessage::Ready {
                        version: VERSION,
                        process_id: 18,
                    },
                    17,
                )
                .is_err()
            );
        }

        #[test]
        fn startup_reader_rejects_truncated_eof() {
            let (mut reader, mut writer) = UnixStream::pair().unwrap();
            reader.set_nonblocking(true).unwrap();
            writer.write_all(&[0, 0]).unwrap();
            drop(writer);
            let mut decoder = super::super::super::protocol::FrameDecoder::new(MAX_CONTROL);
            let error = read_startup_until(
                &mut reader,
                &mut decoder,
                Instant::now() + Duration::from_millis(100),
            )
            .unwrap_err();
            assert!(error.to_string().contains("truncated frame"));
        }

        #[test]
        fn ack_for_prepared_but_partially_written_batch_does_not_release_rows() {
            let (mut trace, mut peer) = process_trace_pair();
            trace.core.reserve(1).unwrap();
            trace.core.commit_row(row(7, 0x90, 60, 90)).unwrap();
            trace.schedule_batch().unwrap();

            let mut budget = 1;
            trace.write_available(&mut budget).unwrap();
            assert_eq!(budget, 0);
            assert_eq!(trace.core.outgoing.as_ref().unwrap().offset, 1);
            let ack = super::super::super::protocol::encode_frame(
                &ChildMessage::Ack { first: 1, last: 1 },
                MAX_CONTROL,
            )
            .unwrap();
            peer.write_all(&ack).unwrap();

            let result = trace.service(Instant::now());
            assert!(result.is_err(), "a prepared range is not ACK-eligible");
            assert_eq!(trace.core.rows.len(), 1);
            assert_eq!(trace.core.acked_total, 0);
            assert_eq!(trace.core.inflight, None);
            assert!(trace.core.failure.is_some());
        }

        #[test]
        fn published_ack_retires_once_and_stale_prefix_is_a_noop() {
            let (mut trace, mut peer) = process_trace_pair();
            for id in 1..=2 {
                trace.core.reserve(1).unwrap();
                trace.core.commit_row(row(id, 0x90, 60, 90)).unwrap();
                trace.schedule_batch().unwrap();
                let mut budget = IPC_TURN;
                trace.write_available(&mut budget).unwrap();
                let ParentMessage::Batch { rows } = read_frame(&mut peer).unwrap() else {
                    panic!("expected a batch frame");
                };
                assert_eq!(rows.len(), 1);
                send_child(
                    &mut peer,
                    &ChildMessage::Ack {
                        first: id,
                        last: id,
                    },
                )
                .unwrap();
                trace.service(Instant::now()).unwrap();
                assert!(trace.core.rows.is_empty());
                assert_eq!(trace.core.acked_total, id);
            }

            send_child(&mut peer, &ChildMessage::Ack { first: 1, last: 1 }).unwrap();
            trace.service(Instant::now()).unwrap();
            assert_eq!(trace.core.acked_total, 2);
            assert!(trace.core.rows.is_empty());

            trace.core.reserve(1).unwrap();
            trace.core.commit_row(row(3, 0x90, 61, 90)).unwrap();
            trace.schedule_batch().unwrap();
            let mut budget = 1;
            trace.write_available(&mut budget).unwrap();
            let sent_before_stale = trace.outgoing_sent;
            let offset_before_stale = trace.core.outgoing.as_ref().unwrap().offset;
            trace
                .process_message(ChildMessage::Ack { first: 1, last: 1 })
                .unwrap();
            assert_eq!(trace.outgoing_sent, sent_before_stale);
            assert_eq!(
                trace.core.outgoing.as_ref().unwrap().offset,
                offset_before_stale
            );
            budget = IPC_TURN;
            trace.write_available(&mut budget).unwrap();
            let ParentMessage::Batch { rows } = read_frame(&mut peer).unwrap() else {
                panic!("expected a batch frame");
            };
            assert_eq!(rows[0].id, 3);
            send_child(&mut peer, &ChildMessage::Ack { first: 2, last: 3 }).unwrap();
            assert!(trace.service(Instant::now()).is_err());
            assert_eq!(trace.core.rows.len(), 1);
            assert_eq!(trace.core.acked_total, 2);
            drop(trace);

            let (mut future, mut future_peer) = process_trace_pair();
            send_child(&mut future_peer, &ChildMessage::Ack { first: 3, last: 4 }).unwrap();
            assert!(future.service(Instant::now()).is_err());
            assert_eq!(future.core.acked_total, 0);
            assert!(future.core.rows.is_empty());
        }

        #[test]
        fn actual_service_splits_sixty_five_retained_rows_in_id_order() {
            let (mut trace, mut peer) = process_trace_pair_with_capacity(65);
            trace.core.reserve(65).unwrap();
            for id in 1..=65 {
                trace
                    .core
                    .commit_row(row(66 - id, 0x90, 60, id as u8))
                    .unwrap();
            }

            trace.service(Instant::now()).unwrap();
            let ParentMessage::Batch { rows: first } = read_frame(&mut peer).unwrap() else {
                panic!("expected first batch");
            };
            assert_eq!(first.len(), 64);
            assert_eq!(first.first().unwrap().id, 1);
            assert_eq!(first.last().unwrap().id, 64);
            assert_eq!(first.first().unwrap().sample, 65);
            assert_eq!(first.last().unwrap().sample, 2);
            let mut expected_id = Some(1);
            assert_eq!(validate_rows(&first, &mut expected_id).unwrap(), (1, 64));

            send_child(&mut peer, &ChildMessage::Ack { first: 1, last: 64 }).unwrap();
            trace.service(Instant::now()).unwrap();
            let ParentMessage::Batch { rows: second } = read_frame(&mut peer).unwrap() else {
                panic!("expected second batch");
            };
            assert_eq!(second.len(), 1);
            assert_eq!((second[0].id, second[0].sample), (65, 1));
            assert_eq!(validate_rows(&second, &mut expected_id).unwrap(), (65, 65));
            send_child(
                &mut peer,
                &ChildMessage::Ack {
                    first: 65,
                    last: 65,
                },
            )
            .unwrap();
            trace.service(Instant::now()).unwrap();
            assert!(trace.core.rows.is_empty());
            assert_eq!(trace.core.acked_total, 65);

            let invalid = (1..=65)
                .map(|id| row(id, 0x90, 60, id as u8))
                .collect::<Vec<_>>();
            let mut expected = Some(1);
            let invalid_wire = super::super::super::protocol::encode_frame(
                &ParentMessage::Batch {
                    rows: invalid.clone(),
                },
                MAX_FRAME,
            )
            .unwrap();
            let (mut worker_reader, mut wire_peer) = UnixStream::pair().unwrap();
            wire_peer.write_all(&invalid_wire).unwrap();
            let ParentMessage::Batch { rows } = read_frame(&mut worker_reader).unwrap() else {
                panic!("expected invalid batch frame");
            };
            assert_eq!(rows.len(), 65);
            assert!(validate_rows(&rows, &mut expected).is_err());
        }

        #[test]
        fn actual_service_rejects_malformed_oversized_and_truncated_control_input() {
            let (mut malformed, mut malformed_peer) = process_trace_pair();
            malformed_peer.write_all(&[0, 0, 0, 1, b'{']).unwrap();
            assert!(malformed.service(Instant::now()).is_err());
            assert!(malformed.core.rows.is_empty());

            let (mut oversized, mut oversized_peer) = process_trace_pair();
            oversized_peer
                .write_all(&((MAX_CONTROL + 1) as u32).to_be_bytes())
                .unwrap();
            assert!(oversized.service(Instant::now()).is_err());
            assert!(oversized.core.rows.is_empty());

            const TRUNCATED_EOF: &str = "trace IPC EOF: truncated frame at EOF";
            let wait_for_truncated_eof = |trace: &mut ProcessTrace,
                                          deadline: Instant|
             -> Result<(), String> {
                loop {
                    let serviced_at = Instant::now();
                    match trace.service(serviced_at) {
                        Err(error) => {
                            let message = error.to_string();
                            if message == TRUNCATED_EOF {
                                if serviced_at <= deadline {
                                    return Ok(());
                                }
                                return Err("truncated EOF arrived after test deadline".into());
                            }
                            return Err(format!("unexpected trace service error: {message}"));
                        }
                        Ok(()) if serviced_at >= deadline => {
                            return Err("truncated EOF not observed before test deadline".into());
                        }
                        Ok(()) => thread::sleep(Duration::from_millis(1)),
                    }
                }
            };

            let (mut truncated, mut truncated_peer) = process_trace_pair();
            truncated_peer.write_all(&[0, 0]).unwrap();
            drop(truncated_peer);
            wait_for_truncated_eof(&mut truncated, Instant::now() + Duration::from_millis(250))
                .unwrap();
            assert!(truncated.core.rows.is_empty());

            let (mut healthy, healthy_peer) = process_trace_pair();
            let healthy_result =
                wait_for_truncated_eof(&mut healthy, Instant::now() + Duration::from_millis(10));
            assert_eq!(
                healthy_result.unwrap_err(),
                "truncated EOF not observed before test deadline"
            );
            assert!(healthy.core.rows.is_empty());
            drop(healthy_peer);

            let (mut complete_eof, complete_eof_peer) = process_trace_pair();
            drop(complete_eof_peer);
            let complete_eof_result = wait_for_truncated_eof(
                &mut complete_eof,
                Instant::now() + Duration::from_millis(250),
            );
            let complete_eof_error = complete_eof_result.unwrap_err();
            assert!(complete_eof_error.contains("trace IPC peer closed before shutdown"));
            assert!(complete_eof.core.rows.is_empty());
        }

        #[test]
        fn worker_batch_writer_never_acks_partial_write_or_flush_failure() {
            let rows = [row(10, 0x90, 60, 90), row(9, 0x80, 60, 0)];
            let mut prefix = ControlledWriter {
                bytes: Vec::new(),
                limit: Some(2),
                fail_flush: false,
            };
            let (mut child, mut peer) = UnixStream::pair().unwrap();
            assert!(write_batch_and_ack(&mut prefix, &mut child, &rows, 1, 2).is_err());
            assert_eq!(prefix.bytes, b"10");
            assert!(matches!(
                read_child_frame(&mut peer),
                ChildMessage::Failure { message } if message.contains("stdout write failed")
            ));
            peer.set_nonblocking(true).unwrap();
            let mut unexpected = [0_u8; 16];
            assert_eq!(
                peer.read(&mut unexpected).unwrap_err().kind(),
                io::ErrorKind::WouldBlock,
                "no ACK follows the failed prefix write"
            );

            let mut flush_failure = ControlledWriter {
                bytes: Vec::new(),
                limit: None,
                fail_flush: true,
            };
            let (mut child, mut peer) = UnixStream::pair().unwrap();
            assert!(write_batch_and_ack(&mut flush_failure, &mut child, &rows, 1, 2).is_err());
            assert_eq!(flush_failure.bytes, b"10|90 3C 5A\n9|80 3C 00\n");
            assert!(matches!(
                read_child_frame(&mut peer),
                ChildMessage::Failure { message } if message.contains("stdout flush failed")
            ));
            peer.set_nonblocking(true).unwrap();
            let mut unexpected = [0_u8; 16];
            assert_eq!(
                peer.read(&mut unexpected).unwrap_err().kind(),
                io::ErrorKind::WouldBlock,
                "no ACK follows the failed flush"
            );
        }

        #[test]
        fn reservations_do_not_allocate_ids_and_commit_prefix_is_contiguous() {
            let mut core = Core::new(4);
            core.reserve(3).unwrap();
            assert_eq!(core.next_id, Some(1));
            assert_eq!(core.rows.len(), 0);
            core.commit_row(row(10, 0x90, 60, 90)).unwrap();
            core.reserved = 0;
            assert_eq!(core.rows.front().unwrap().row.id, 1);
            assert_eq!(core.next_id, Some(2));
            assert_eq!(core.rows.len(), 1);
            core.inflight = Some((1, 1, 1));
            core.validate_ack(1, 1).unwrap();
            core.reserve(1).unwrap();
            core.commit_row(row(0, 0x80, 60, 0)).unwrap();
            assert_eq!(core.rows.front().unwrap().row.id, 2);
        }

        #[test]
        fn capacity_and_id_exhaustion_reject_before_commit() {
            let mut core = Core::new(1);
            core.reserve(1).unwrap();
            core.commit_row(row(0, 0x90, 60, 1)).unwrap();
            assert!(core.reserve(1).is_err());
            let mut exhausted = Core::new(4);
            exhausted.next_id = Some(u64::MAX);
            assert!(exhausted.reserve(2).is_err());
            assert!(exhausted.reserve(1).is_ok());
            exhausted.commit_row(row(0, 0x90, 60, 1)).unwrap();
            assert_eq!(exhausted.rows.front().unwrap().row.id, u64::MAX);
            assert_eq!(exhausted.next_id, None);
            assert!(exhausted.reserve(1).is_err());
        }

        #[test]
        fn ack_replay_is_idempotent_and_wrong_ranges_fail() {
            let mut core = Core::new(4);
            core.reserve(2).unwrap();
            for sample in 0..2 {
                core.commit_row(row(sample, 0x90, 60, 1)).unwrap();
            }
            core.inflight = Some((1, 2, 2));
            core.validate_ack(1, 2).unwrap();
            core.validate_ack(1, 2).unwrap();
            assert_eq!(core.acked_total, 2);
            assert!(core.validate_ack(3, 4).is_err());
            assert!(!core.validate_ack(1, 1).unwrap());
        }

        #[test]
        fn retained_queue_of_sixty_five_splits_into_valid_64_and_1_wire_batches() {
            let mut core = Core::new(65);
            core.reserve(65).unwrap();
            for sample in 0..65 {
                core.commit_row(row(sample, 0x90, 60, 1)).unwrap();
            }
            assert_eq!(core.high_water, 65);
            assert!(core.reserve(1).is_err());

            let first_count = core.rows.len().min(MAX_ROWS);
            let first: Vec<_> = core
                .rows
                .iter()
                .take(first_count)
                .map(|item| item.row)
                .collect();
            let mut expected = Some(1);
            assert_eq!(validate_rows(&first, &mut expected).unwrap(), (1, 64));
            assert!(
                validate_rows(
                    &core.rows.iter().map(|item| item.row).collect::<Vec<_>>(),
                    &mut Some(1)
                )
                .is_err()
            );

            core.inflight = Some((1, 64, 64));
            core.validate_ack(1, 64).unwrap();
            assert_eq!(core.rows.len(), 1);
            let second: Vec<_> = core.rows.iter().map(|item| item.row).collect();
            assert_eq!(validate_rows(&second, &mut expected).unwrap(), (65, 65));
            assert_eq!(expected, Some(66));
            assert!(core.reserve(64).is_ok());
        }

        #[test]
        fn observed_service_deadline_uses_oldest_row_and_exact_boundary() {
            let anchor = Instant::now();
            let (mut trace, _peer) = process_trace_pair();
            assert!(!trace.deadline_expired(anchor));
            trace.service(anchor).unwrap();
            assert!(trace.core.rows.is_empty());
            assert_eq!(trace.core.acked_total, 0);

            trace.core.reserve(2).unwrap();
            trace.core.commit_row(row(1, 0x90, 60, 90)).unwrap();
            trace.core.commit_row(row(2, 0x90, 61, 90)).unwrap();
            trace.core.rows[0].committed_at = anchor;
            trace.core.rows[1].committed_at = anchor + Duration::from_millis(100);

            let just_before = anchor + Duration::from_nanos(499_999_999);
            assert!(!trace.deadline_expired(just_before));
            trace.service(just_before).unwrap();
            assert_eq!(trace.core.rows.len(), 2);
            assert_eq!(trace.core.acked_total, 0);

            let boundary = anchor + STALL_LIMIT;
            assert!(trace.deadline_expired(boundary));
            let failure = trace.service(boundary).unwrap_err().to_string();
            assert!(failure.contains("oldest committed trace row exceeded 500ms"));
            assert_eq!(trace.core.rows.len(), 2);
            assert_eq!(trace.core.rows.front().unwrap().row.id, 1);
            assert_eq!(trace.core.rows.back().unwrap().row.id, 2);
            assert_eq!(trace.core.acked_total, 0);
            assert!(trace.deadline_expired(boundary + Duration::from_nanos(1)));

            let (mut past, _past_peer) = process_trace_pair();
            past.core.reserve(2).unwrap();
            past.core.commit_row(row(1, 0x90, 60, 90)).unwrap();
            past.core.commit_row(row(2, 0x90, 61, 90)).unwrap();
            past.core.rows[0].committed_at = anchor;
            past.core.rows[1].committed_at = anchor + Duration::from_millis(100);
            let just_past = boundary + Duration::from_nanos(1);
            assert!(past.deadline_expired(just_past));
            let failure = past.service(just_past).unwrap_err().to_string();
            assert!(failure.contains("oldest committed trace row exceeded 500ms"));
            assert_eq!(past.core.rows.len(), 2);
            assert_eq!(past.core.acked_total, 0);
        }

        #[test]
        fn observed_service_deadline_processes_ready_ack_before_expiry() {
            let anchor = Instant::now();
            let (mut trace, mut _peer) = process_trace_pair();
            trace.core.reserve(1).unwrap();
            trace.core.commit_row(row(1, 0x90, 60, 90)).unwrap();
            trace.core.rows[0].committed_at = anchor;

            trace.service(anchor).unwrap();
            let ParentMessage::Batch { rows } = read_frame(&mut _peer).unwrap() else {
                panic!("expected a batch frame");
            };
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].id, 1);
            send_child(&mut _peer, &ChildMessage::Ack { first: 1, last: 1 }).unwrap();

            trace.service(anchor + STALL_LIMIT).unwrap();
            assert_eq!(trace.core.acked_total, 1);
            assert!(trace.core.rows.is_empty());
            assert!(trace.core.failure.is_none());
        }
    }
}

#[cfg(unix)]
pub(super) use unix::ProcessTrace;

#[cfg(unix)]
pub(super) fn run_worker(directory: &std::path::Path) -> Result<(), Box<dyn Error>> {
    unix::run_worker(directory)
}

#[cfg(not(unix))]
pub(super) fn reject_capacity() -> Result<(), Box<dyn Error>> {
    Err("--trace-capacity is supported only on Unix".into())
}
