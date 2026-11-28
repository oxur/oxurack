//! Bounded, opt-in diagnostics for rack-live's existing terminal boundaries.
use std::cell::RefCell;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, IsTerminal, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug)]
struct DiagnosticIoContext {
    operation: &'static str,
    path: PathBuf,
    source: io::Error,
}

impl std::fmt::Display for DiagnosticIoContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "could not {} {}: {}",
            self.operation,
            self.path.display(),
            self.source
        )
    }
}

impl std::error::Error for DiagnosticIoContext {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

fn contextual_io_error(operation: &'static str, path: &Path, source: io::Error) -> io::Error {
    io::Error::new(
        source.kind(),
        DiagnosticIoContext {
            operation,
            path: path.to_path_buf(),
            source,
        },
    )
}

use serde::Serialize;
use serde_json::{Value, json};

const FILE_LIMIT: u64 = 16 * 1024 * 1024;
const RECORD_LIMIT: usize = 32 * 1024;
const MARKER_RESERVE: u64 = 1024;
const BUFFER_CAPACITY: usize = 8192;

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Role {
    Parent,
    EditorMain,
    EditorIpc,
}

impl Role {
    fn filename(self) -> &'static str {
        match self {
            Self::Parent => "parent.jsonl",
            Self::EditorMain => "editor-main.jsonl",
            Self::EditorIpc => "editor-ipc.jsonl",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct DiagnosticWarning(String);

impl std::fmt::Display for DiagnosticWarning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

struct Recorder<W: Write> {
    writer: Option<BufWriter<W>>,
    start: Instant,
    seq: u64,
    bytes: u64,
    file_limit: u64,
    record_limit: usize,
    marker_reserve: u64,
    failure: Option<String>,
    failure_source: Option<io::Error>,
    role: Role,
    pid: u32,
}

impl<W: Write> Recorder<W> {
    fn new(writer: W, role: Role, file_limit: u64, record_limit: usize) -> Self {
        Self {
            writer: Some(BufWriter::with_capacity(BUFFER_CAPACITY, writer)),
            start: Instant::now(),
            seq: 0,
            bytes: 0,
            file_limit,
            record_limit,
            marker_reserve: MARKER_RESERVE.min(file_limit / 4),
            failure: None,
            failure_source: None,
            role,
            pid: std::process::id(),
        }
    }

    fn disable(&mut self, context: &str) {
        if self.failure.is_none() {
            self.failure = Some(context.chars().take(160).collect());
        }
        if let Some(writer) = self.writer.take() {
            let (inner, _buffer) = writer.into_parts();
            drop(inner);
        }
    }

    fn disable_io(&mut self, context: &str, source: io::Error) {
        if self.failure.is_none() {
            self.failure = Some(context.chars().take(160).collect());
            self.failure_source = Some(source);
        }
        if let Some(writer) = self.writer.take() {
            let (inner, _buffer) = writer.into_parts();
            drop(inner);
        }
    }

    fn emit(&mut self, event: &str, payload: Value, flush: bool) {
        if self.writer.is_none() {
            return;
        }
        let next = self.seq.saturating_add(1);
        let mut value = json!({
            "schema_version": 1,
            "role": self.role,
            "pid": self.pid,
            "seq": next,
            "elapsed_ns": self.start.elapsed().as_nanos(),
            "event": event,
            "payload": payload,
        });
        let mut line = match serde_json::to_vec(&value) {
            Ok(line) => line,
            Err(error) => {
                self.disable(&format!("serialize: {error}"));
                return;
            }
        };
        line.push(b'\n');
        if line.len() > self.record_limit {
            value["event"] = json!("record_oversize");
            value["payload"] = json!({"original_event": event, "encoded_bytes": line.len()});
            line = match serde_json::to_vec(&value) {
                Ok(mut line) => {
                    line.push(b'\n');
                    line
                }
                Err(error) => {
                    self.disable(&format!("serialize oversize marker: {error}"));
                    return;
                }
            };
        }
        if line.len() > self.record_limit {
            self.disable("record limit too small for oversize marker");
            return;
        }
        if self.bytes.saturating_add(line.len() as u64)
            > self.file_limit.saturating_sub(self.marker_reserve)
        {
            self.write_marker("log_limit");
            self.writer.take();
            return;
        }
        let write = self
            .writer
            .as_mut()
            .expect("writer exists")
            .write_all(&line);
        if let Err(error) = write {
            self.disable_io(&format!("write: {error}"), error);
            return;
        }
        self.bytes += line.len() as u64;
        self.seq = next;
        if flush && let Err(error) = self.writer.as_mut().expect("writer exists").flush() {
            self.disable_io(&format!("flush: {error}"), error);
        }
    }

    fn write_marker(&mut self, event: &str) {
        let mut value = json!({
            "schema_version": 1, "role": self.role, "pid": self.pid,
            "seq": self.seq.saturating_add(1),
            "elapsed_ns": self.start.elapsed().as_nanos(),
            "event": event, "payload": {}
        });
        let mut line = serde_json::to_vec(&value).unwrap_or_default();
        line.push(b'\n');
        if line.len() > self.marker_reserve as usize {
            value["payload"] = json!({"marker": true});
            line = serde_json::to_vec(&value).unwrap_or_default();
            line.push(b'\n');
        }
        if self.bytes.saturating_add(line.len() as u64) <= self.file_limit
            && let Some(writer) = self.writer.as_mut()
        {
            match writer.write_all(&line).and_then(|_| writer.flush()) {
                Ok(()) => {
                    self.bytes += line.len() as u64;
                    self.seq = self.seq.saturating_add(1);
                }
                Err(error) => self.disable_io(&format!("limit marker: {error}"), error),
            }
        }
    }

    fn finish(&mut self) -> Option<DiagnosticWarning> {
        if let Some(writer) = self.writer.as_mut()
            && let Err(error) = writer.flush()
        {
            self.disable_io(&format!("finish flush: {error}"), error);
        }
        if let Some(writer) = self.writer.take() {
            drop(writer);
        }
        self.failure.take().map(|error| {
            DiagnosticWarning(format!(
                "rack-live UI diagnostics disabled for {:?}: {error}",
                self.role
            ))
        })
    }
}

thread_local! {
    static RECORDER: RefCell<Option<Recorder<File>>> = const { RefCell::new(None) };
    static DIRECTORY: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static DEFERRED: RefCell<Vec<DiagnosticWarning>> = const { RefCell::new(Vec::new()) };
    static LAST_GEOMETRY: RefCell<std::collections::BTreeMap<String, Value>> = const { RefCell::new(std::collections::BTreeMap::new()) };
}

pub(super) fn directory() -> Option<PathBuf> {
    DIRECTORY.with(|directory| directory.borrow().clone())
}

/// Creates a new private run directory, then opens the caller's role file with create_new.
pub(super) fn prepare_parent(directory: &Path) -> io::Result<PathBuf> {
    let absolute = if directory.is_absolute() {
        directory.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| {
                contextual_io_error("resolve diagnostics directory", directory, error)
            })?
            .join(directory)
    };
    let mut builder = fs::DirBuilder::new();
    builder.mode(0o700);
    builder
        .create(&absolute)
        .map_err(|error| contextual_io_error("create diagnostics directory", &absolute, error))?;
    let metadata = fs::symlink_metadata(&absolute)
        .map_err(|error| contextual_io_error("inspect diagnostics directory", &absolute, error))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(contextual_io_error(
            "inspect diagnostics directory",
            &absolute,
            io::Error::new(io::ErrorKind::InvalidInput, "path is not a new directory"),
        ));
    }
    install(&absolute, Role::Parent)?;
    Ok(absolute)
}

pub(super) fn install(directory: &Path, role: Role) -> io::Result<()> {
    let role_path = directory.join(role.filename());
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).mode(0o600);
    let file = options
        .open(&role_path)
        .map_err(|error| contextual_io_error("open diagnostics role file", &role_path, error))?;
    let mut recorder = Recorder::new(file, role, FILE_LIMIT, RECORD_LIMIT);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let stdin_geometry = geometry(std::io::stdin().as_raw_fd());
    let stderr_geometry = geometry(std::io::stderr().as_raw_fd());
    LAST_GEOMETRY.with(|last| {
        let mut last = last.borrow_mut();
        last.insert("stdin".to_owned(), stdin_geometry.clone());
        last.insert("stderr".to_owned(), stderr_geometry.clone());
    });
    recorder.emit(
        "startup",
        json!({
            "run_directory": directory,
            "wall_unix_ns": now,
            "environment": environment_snapshot(),
            "stdin_tty": std::io::stdin().is_terminal(),
            "stdout_tty": std::io::stdout().is_terminal(),
            "stderr_tty": std::io::stderr().is_terminal(),
            "stdin_geometry": stdin_geometry,
            "stderr_geometry": stderr_geometry,
        }),
        true,
    );
    if let Some(error) = recorder.failure.take() {
        let source = recorder
            .failure_source
            .take()
            .unwrap_or_else(|| io::Error::other(error));
        return Err(contextual_io_error(
            "write diagnostics startup record",
            &role_path,
            source,
        ));
    }
    RECORDER.with(|slot| *slot.borrow_mut() = Some(recorder));
    DIRECTORY.with(|slot| *slot.borrow_mut() = Some(directory.to_path_buf()));
    Ok(())
}

fn environment_snapshot() -> Value {
    let mut values = serde_json::Map::new();
    for name in [
        "TERM",
        "TERM_PROGRAM",
        "TERM_PROGRAM_VERSION",
        "COLORTERM",
        "COLUMNS",
        "LINES",
    ] {
        if let Ok(value) = std::env::var(name) {
            let bounded_end = value
                .char_indices()
                .take_while(|(index, character)| index + character.len_utf8() <= 256)
                .map(|(index, character)| index + character.len_utf8())
                .last()
                .unwrap_or(0);
            let truncated = bounded_end < value.len();
            values.insert(
                name.to_owned(),
                json!({
                    "value": &value[..bounded_end],
                    "truncated": truncated
                }),
            );
        }
    }
    values.insert(
        "ssh_present".to_owned(),
        json!(std::env::var_os("SSH_CONNECTION").is_some()),
    );
    values.insert(
        "tmux_present".to_owned(),
        json!(std::env::var_os("TMUX").is_some()),
    );
    Value::Object(values)
}

pub(super) fn event(event: &str, payload: impl FnOnce() -> Value) {
    if !enabled_now() {
        return;
    }
    let payload = payload();
    RECORDER.with(|slot| {
        let mut slot = slot.borrow_mut();
        if let Some(recorder) = slot.as_mut()
            && recorder.writer.is_some()
        {
            recorder.emit(event, payload, false);
        }
    });
}

pub(super) fn critical(event: &str, payload: impl FnOnce() -> Value) {
    if !enabled_now() {
        return;
    }
    let payload = payload();
    RECORDER.with(|slot| {
        let mut slot = slot.borrow_mut();
        if let Some(recorder) = slot.as_mut()
            && recorder.writer.is_some()
        {
            recorder.emit(event, payload, true);
        }
    });
}

fn enabled_now() -> bool {
    RECORDER.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|recorder| recorder.writer.is_some())
    })
}

pub(super) fn active() -> bool {
    enabled_now()
}

pub(super) fn finish() -> Option<DiagnosticWarning> {
    let warning = RECORDER.with(|slot| {
        let warning = slot.borrow_mut().as_mut().and_then(Recorder::finish);
        *slot.borrow_mut() = None;
        warning
    });
    DIRECTORY.with(|directory| *directory.borrow_mut() = None);
    warning
}

pub(super) fn defer(warning: DiagnosticWarning) {
    DEFERRED.with(|warnings| warnings.borrow_mut().push(warning));
}

pub(super) fn finish_all() -> Vec<DiagnosticWarning> {
    let mut warnings = DEFERRED.with(|warnings| std::mem::take(&mut *warnings.borrow_mut()));
    if let Some(warning) = finish() {
        warnings.push(warning);
    }
    warnings
}

pub(super) fn geometry(fd: std::os::fd::RawFd) -> Value {
    let mut size = nix::libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCGWINSZ reads window metadata and writes the initialized, writable winsize buffer;
    // the pointer is valid for this call. It does not read terminal input or change terminal mode.
    let result = unsafe { nix::libc::ioctl(fd, nix::libc::TIOCGWINSZ, &mut size) };
    if result == 0 {
        json!({"rows": size.ws_row, "cols": size.ws_col, "pixels_x": size.ws_xpixel, "pixels_y": size.ws_ypixel, "error": null})
    } else {
        let error = io::Error::last_os_error();
        json!({"rows": 0, "cols": 0, "pixels_x": 0, "pixels_y": 0, "error": error.kind().to_string()})
    }
}

pub(super) fn sample_geometry(stream: &str, fd: std::os::fd::RawFd) -> Value {
    if !enabled_now() {
        return Value::Null;
    }
    let current = geometry(fd);
    let changed = LAST_GEOMETRY.with(|last| {
        let mut last = last.borrow_mut();
        let changed = last.get(stream) != Some(&current);
        last.insert(stream.to_owned(), current.clone());
        changed
    });
    if changed {
        critical(
            "geometry_changed",
            || json!({"stream": stream, "geometry": current}),
        );
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct WriteState {
        bytes: Vec<u8>,
        writes: usize,
        flushes: usize,
        fail_write_after: Option<usize>,
        fail_flush: bool,
    }

    struct TestWriter(Arc<Mutex<WriteState>>);

    impl Write for TestWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let mut state = self.0.lock().unwrap();
            state.writes += 1;
            if let Some(limit) = state.fail_write_after {
                if state.bytes.len() >= limit {
                    return Err(io::Error::other("writer failure fixture"));
                }
                let count = bytes.len().min(limit - state.bytes.len());
                state.bytes.extend_from_slice(&bytes[..count]);
                return Ok(count);
            }
            state.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            let mut state = self.0.lock().unwrap();
            state.flushes += 1;
            if state.fail_flush {
                Err(io::Error::other("flush failure fixture"))
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn startup_role_open_error_has_context_and_preserves_original_file() {
        use std::os::unix::fs::PermissionsExt;

        let directory = std::env::temp_dir().join(format!(
            "rack-live-ui-diagnostics-open-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::fs::create_dir(&directory).unwrap();
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).unwrap();
        let role_path = directory.join(Role::EditorIpc.filename());
        std::fs::write(&role_path, b"preserve this role file\n").unwrap();

        let error = install(&directory, Role::EditorIpc).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        let context = error.to_string();
        assert!(context.contains("open diagnostics role file"), "{context}");
        assert!(
            context.contains(&role_path.display().to_string()),
            "{context}"
        );
        let context_error = error.get_ref().expect("context error is retained");
        let original =
            std::error::Error::source(context_error).expect("original I/O error is retained");
        assert_eq!(
            original.downcast_ref::<io::Error>().map(io::Error::kind),
            Some(io::ErrorKind::AlreadyExists)
        );
        assert_eq!(
            std::fs::read(&role_path).unwrap(),
            b"preserve this role file\n"
        );
        std::fs::remove_file(role_path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }

    #[test]
    fn records_structured_json_and_caps_oversized_events() {
        let mut recorder = Recorder::new(Cursor::new(Vec::new()), Role::Parent, 4096, 512);
        recorder.emit("fixture", json!({"text": "a\r\nb\t\u{1b}"}), true);
        assert_eq!(recorder.seq, 1);
        assert!(recorder.bytes <= 4096);
        let value: Value = serde_json::from_slice(
            recorder
                .writer
                .as_ref()
                .unwrap()
                .get_ref()
                .get_ref()
                .strip_suffix(b"\n")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(value["payload"]["text"], "a\r\nb\t\u{1b}");
        recorder.emit("oversized", json!({"text": "x".repeat(1024)}), true);
        let output = recorder.writer.as_ref().unwrap().get_ref().get_ref();
        let records = std::str::from_utf8(output)
            .unwrap()
            .lines()
            .map(serde_json::from_str::<Value>)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(records[1]["event"], "record_oversize");
        assert!(output.len() < 1024);
    }

    #[test]
    fn real_cap_writes_terminal_marker_without_exceeding_limit() {
        let state = Arc::new(Mutex::new(WriteState::default()));
        let mut recorder = Recorder::new(TestWriter(Arc::clone(&state)), Role::Parent, 2048, 512);
        for _ in 0..100 {
            recorder.emit("payload", json!({"text": "x".repeat(200)}), false);
        }
        let warning = recorder.finish();
        assert!(warning.is_none());
        let state = state.lock().unwrap();
        let bytes = &state.bytes;
        assert!(bytes.len() <= 2048);
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(
            text.lines()
                .any(|line| line.contains("\"event\":\"log_limit\""))
        );
        let records = text
            .lines()
            .map(serde_json::from_str::<Value>)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(
            records
                .windows(2)
                .all(|pair| pair[0]["seq"].as_u64() < pair[1]["seq"].as_u64())
        );
    }

    #[test]
    fn write_and_flush_failures_disable_without_retrying_on_finish() {
        let state = Arc::new(Mutex::new(WriteState {
            fail_write_after: Some(5),
            ..Default::default()
        }));
        let mut recorder = Recorder::new(TestWriter(Arc::clone(&state)), Role::Parent, 4096, 512);
        recorder.emit("frame", json!({"text": "payload"}), true);
        let calls_after_failure = state.lock().unwrap().writes;
        assert!(calls_after_failure > 0);
        recorder.emit("later", json!({}), true);
        assert_eq!(state.lock().unwrap().writes, calls_after_failure);
        assert!(recorder.finish().unwrap().to_string().contains("write"));
        drop(recorder);
        assert_eq!(state.lock().unwrap().writes, calls_after_failure);

        let state = Arc::new(Mutex::new(WriteState {
            fail_flush: true,
            ..Default::default()
        }));
        let mut recorder =
            Recorder::new(TestWriter(Arc::clone(&state)), Role::EditorIpc, 4096, 512);
        recorder.emit("frame", json!({}), true);
        let (writes, flushes) = {
            let state = state.lock().unwrap();
            (state.writes, state.flushes)
        };
        assert!(writes > 0);
        assert_eq!(flushes, 1);
        recorder.emit("later", json!({}), true);
        assert_eq!(state.lock().unwrap().writes, writes);
        assert!(recorder.finish().unwrap().to_string().contains("flush"));
        drop(recorder);
        assert_eq!(state.lock().unwrap().writes, writes);
    }
}
