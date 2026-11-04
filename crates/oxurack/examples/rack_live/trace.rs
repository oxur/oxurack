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
    use std::os::unix::fs::DirBuilderExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, ExitStatus, Stdio};
    use std::sync::atomic::{AtomicU64, Ordering};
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
    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);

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
        last_acked_range: Option<(u64, u64)>,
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
                last_acked_range: None,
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

        fn validate_ack(&mut self, first: u64, last: u64) -> Result<(), String> {
            if first == 0 || first > last || last - first >= MAX_ROWS as u64 {
                return Err("trace ACK has an invalid range".to_owned());
            }
            if last <= self.last_acked {
                return if self.last_acked_range == Some((first, last)) {
                    Ok(())
                } else {
                    Err("trace ACK replay does not match the last acknowledged range".to_owned())
                };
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
            self.last_acked_range = Some((first, last));
            self.acked_total += count as u64;
            self.inflight = None;
            Ok(())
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
                    remove_private_directory(&directory);
                    return Err(error.into());
                }
            };
            if let Err(error) = listener.set_nonblocking(true) {
                remove_private_directory(&directory);
                return Err(error.into());
            }
            let executable = match std::env::current_exe() {
                Ok(executable) => executable,
                Err(error) => {
                    remove_private_directory(&directory);
                    return Err(error.into());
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
                    remove_private_directory(&directory);
                    return Err(error.into());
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
                                remove_private_directory(&directory);
                                return Err(format!(
                                    "trace helper exited during startup: {status}"
                                )
                                .into());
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
            if let Err(error) = stream.set_read_timeout(Some(STARTUP_LIMIT)) {
                return Err(startup_failure(&mut child, &directory, error));
            }
            let mut decoder = super::super::protocol::FrameDecoder::new(MAX_CONTROL);
            let message = match read_startup(&mut stream, &mut decoder) {
                Ok(message) => message,
                Err(error) => return Err(startup_failure(&mut child, &directory, error)),
            };
            match message {
                ChildMessage::Ready {
                    version,
                    process_id,
                } if version == VERSION && process_id == child.id() => {}
                _ => {
                    return Err(startup_failure(
                        &mut child,
                        &directory,
                        "trace helper sent an invalid version/PID handshake",
                    ));
                }
            }
            if let Err(error) = stream.set_read_timeout(None) {
                return Err(startup_failure(&mut child, &directory, error));
            }
            if let Err(error) = stream.set_nonblocking(true) {
                return Err(startup_failure(&mut child, &directory, error));
            }
            Ok(Self {
                core: Core::new(capacity),
                stream,
                decoder: super::super::protocol::FrameDecoder::new(MAX_CONTROL),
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
            self.core.inflight = Some((first, last, count));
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
                    self.core.validate_ack(first, last)?;
                    self.outgoing_sent = 0;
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
                                // The rows remain retained until the matching ACK.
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

        pub fn request_stop(&mut self, now: Instant) {
            self.shutdown_requested = true;
            self.begin_stop(now);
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

    fn read_startup(
        stream: &mut UnixStream,
        decoder: &mut super::super::protocol::FrameDecoder,
    ) -> Result<ChildMessage, Box<dyn Error>> {
        let mut bytes = [0_u8; 4096];
        loop {
            let count = stream.read(&mut bytes)?;
            if count == 0 {
                return Err("trace helper closed before Ready".into());
            }
            let messages: Vec<ChildMessage> = decoder.push(&bytes[..count])?;
            if messages.len() > 1 {
                return Err("trace helper sent multiple startup frames".into());
            }
            if let Some(message) = messages.into_iter().next() {
                return Ok(message);
            }
        }
    }

    fn create_private_directory() -> io::Result<PathBuf> {
        let nonce = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path =
            PathBuf::from("/tmp").join(format!("oxurack-trace-{}-{nonce}", std::process::id()));
        if path.as_os_str().len() > 70 {
            return Err(io::Error::other(
                "trace socket directory path exceeds safe limit",
            ));
        }
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder.create(&path)?;
        Ok(path)
    }

    fn remove_private_directory(directory: &Path) {
        let _ = fs::remove_file(directory.join("t"));
        let _ = fs::remove_dir(directory);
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
                    for row in &rows {
                        if let Err(error) = render_row(&mut stdout, *row) {
                            let message = format!("stdout write failed: {error}");
                            let bounded =
                                super::super::protocol::bounded_text(&message, MAX_CONTROL);
                            let _ = send_child(
                                &mut stream,
                                &ChildMessage::Failure { message: bounded },
                            );
                            return Err(Box::new(error));
                        }
                    }
                    if let Err(error) = stdout.flush() {
                        let message = format!("stdout flush failed: {error}");
                        let bounded = super::super::protocol::bounded_text(&message, MAX_CONTROL);
                        let _ =
                            send_child(&mut stream, &ChildMessage::Failure { message: bounded });
                        return Err(Box::new(error));
                    }
                    send_child(&mut stream, &ChildMessage::Ack { first, last })?;
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn row(sample: u64, status: u8, data1: u8, data2: u8) -> TraceRow {
            TraceRow {
                id: 0,
                sample,
                status,
                data1,
                data2,
            }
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
            assert!(core.validate_ack(1, 1).is_err());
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
