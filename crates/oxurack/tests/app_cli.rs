use std::ffi::OsString;
use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(unix)]
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[path = "app_cli/cli.rs"]
mod cli;

const OUTPUT_LIMIT: u64 = 1_048_576;
// The hook-free Scope case intentionally captures repeated 100x100 terminal redraws.
const LIVE_SCOPE_PTY_LIMIT: u64 = 16 * 1024 * 1024;
// Scoped test-resource budget for the complete frozen public Scope PTY recipe.
const LIVE_SCOPE_PROCESS_LIMIT: Duration = Duration::from_secs(35);
const PROCESS_LIMIT: Duration = Duration::from_secs(20);
const CLEANUP_LIMIT: Duration = Duration::from_secs(2);
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
static NEXT_CLEANUP_RECORD: AtomicU64 = AtomicU64::new(0);

use assert_fs::TempDir;

fn artifact_dir() -> TempDir {
    let artifacts = assert_fs::TempDir::new()
        .expect("create owned test artifact directory")
        .into_persistent();
    eprintln!("owned test artifacts: {}", artifacts.path().display());
    artifacts
}

fn remove_artifacts(artifacts: TempDir) -> io::Result<()> {
    std::fs::remove_dir_all(artifacts.path())
}

struct ChildGuard {
    child: Child,
    process_group: Option<i32>,
    cleanup_group_after_exit: bool,
    failure_receipt: Option<PathBuf>,
}

impl ChildGuard {
    fn signal_owned_group(&mut self) {
        #[cfg(unix)]
        if let Some(group) = self.process_group {
            // SAFETY: this test created the process group with its child as
            // leader; the negative id targets only that owned group.
            unsafe {
                nix::libc::kill(-group, nix::libc::SIGKILL);
            }
        } else {
            let _ = self.child.kill();
        }
        #[cfg(not(unix))]
        let _ = self.child.kill();
    }

    fn wait_until(&mut self, deadline: Instant) -> io::Result<Option<ExitStatus>> {
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(Some(status));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn disarm_group_cleanup(&mut self) {
        self.cleanup_group_after_exit = false;
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let before_cleanup = self.child.try_wait();
        let leader_live = !matches!(&before_cleanup, Ok(Some(_)));
        let mut final_status = before_cleanup.as_ref().ok().and_then(Clone::clone);
        let mut wait_error = before_cleanup.as_ref().err().map(ToString::to_string);
        let mut cleanup_outcome = "already_exited";
        if leader_live || self.cleanup_group_after_exit {
            cleanup_outcome = "owned_group_signaled";
            self.signal_owned_group();
            if leader_live {
                match self.wait_until(Instant::now() + CLEANUP_LIMIT) {
                    Ok(status) => final_status = status,
                    Err(error) => wait_error = Some(error.to_string()),
                }
                cleanup_outcome = if final_status.is_some() {
                    "owned_group_signaled_and_reaped"
                } else {
                    "owned_group_signaled_unreaped"
                };
            }
        }
        if thread::panicking()
            && let Some(path) = self.failure_receipt.as_ref()
        {
            #[cfg(unix)]
            let group_probe = self.process_group.map(owned_process_group_exists);
            #[cfg(not(unix))]
            let group_probe: Option<Result<bool, String>> = None;
            let receipt = format!(
                "panic_unwind=true\npid={}\nowned_process_group={:?}\nbefore_cleanup={before_cleanup:?}\nwait_error={wait_error:?}\ncleanup_outcome={cleanup_outcome}\nfinal_status={final_status:?}\nowned_group_after_cleanup={group_probe:?}\n",
                self.child.id(),
                self.process_group
            );
            let _ = std::fs::write(path, receipt);
        }
    }
}

#[derive(Clone, Debug)]
struct Captured {
    bytes: Vec<u8>,
    overflow: bool,
    error: Option<String>,
}

#[derive(Clone, Debug)]
struct CompletionFacts {
    status_observed: bool,
    expected_exit: bool,
    primary_error: Option<String>,
    capture: Option<Captured>,
    reader_joined: bool,
    forced_rescue: bool,
}

fn completion_error(facts: &CompletionFacts) -> Option<String> {
    if let Some(error) = &facts.primary_error {
        return Some(format!("primary completion error: {error}"));
    }
    if facts.forced_rescue {
        return Some("forced owned-process rescue was required".to_owned());
    }
    if !facts.status_observed {
        return Some("child exit status was not observed".to_owned());
    }
    if !facts.expected_exit {
        return Some("child exit status did not match the expected outcome".to_owned());
    }
    if !facts.reader_joined {
        return Some("stdout reader did not join".to_owned());
    }
    let Some(capture) = facts.capture.as_ref() else {
        return Some("stdout capture snapshot was unavailable".to_owned());
    };
    if capture.overflow {
        return Some("stdout capture exceeded its byte limit".to_owned());
    }
    capture
        .error
        .as_ref()
        .map(|error| format!("stdout capture failed: {error}"))
}

#[test]
fn pty_completion_policy_rejects_primary_errors_incomplete_capture_and_rescue() {
    let clean = CompletionFacts {
        status_observed: true,
        expected_exit: true,
        primary_error: None,
        capture: Some(Captured {
            bytes: Vec::new(),
            overflow: false,
            error: None,
        }),
        reader_joined: true,
        forced_rescue: false,
    };
    assert_eq!(completion_error(&clean), None);

    let mut exit_zero_with_error = clean.clone();
    exit_zero_with_error.primary_error = Some("quit write failed".to_owned());
    assert!(completion_error(&exit_zero_with_error).is_some());

    let mut unexpected_exit = clean.clone();
    unexpected_exit.expected_exit = false;
    assert!(completion_error(&unexpected_exit).is_some());

    let mut overflow = clean.clone();
    overflow.capture.as_mut().unwrap().overflow = true;
    assert!(completion_error(&overflow).is_some());

    let mut capture_error = clean.clone();
    capture_error.capture.as_mut().unwrap().error = Some("raw capture write failed".to_owned());
    assert!(completion_error(&capture_error).is_some());

    let mut unjoined = clean.clone();
    unjoined.reader_joined = false;
    assert!(completion_error(&unjoined).is_some());

    let mut forced = clean;
    forced.forced_rescue = true;
    assert!(completion_error(&forced).is_some());
}

fn wait_thread_finished<T>(handle: &thread::JoinHandle<T>, deadline: Instant) -> bool {
    while !handle.is_finished() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(2));
    }
    handle.is_finished()
}

#[cfg(unix)]
fn try_snapshot_capture(shared: &Mutex<Captured>) -> Result<Captured, String> {
    match shared.try_lock() {
        Ok(captured) => Ok(captured.clone()),
        Err(std::sync::TryLockError::WouldBlock) => {
            Err("stdout capture snapshot unavailable: reader still holds the lock".to_owned())
        }
        Err(std::sync::TryLockError::Poisoned(_)) => {
            Err("stdout capture snapshot unavailable: lock is poisoned".to_owned())
        }
    }
}

#[cfg(unix)]
#[test]
fn stdout_snapshot_fails_closed_when_capture_lock_is_held() {
    let shared = Mutex::new(Captured {
        bytes: Vec::new(),
        overflow: false,
        error: None,
    });
    let held = shared.lock().unwrap();
    assert!(try_snapshot_capture(&shared).is_err());
    drop(held);
    assert_eq!(
        try_snapshot_capture(&shared).unwrap().bytes,
        Vec::<u8>::new()
    );
}

fn read_bounded(mut reader: impl Read, raw_path: PathBuf) -> Captured {
    let mut bytes = Vec::new();
    let mut overflow = false;
    let mut error = None;
    let mut raw = match std::fs::File::create(raw_path) {
        Ok(file) => Some(file),
        Err(file_error) => {
            error = Some(format!("create raw capture: {file_error}"));
            None
        }
    };
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                let remaining = OUTPUT_LIMIT.saturating_sub(bytes.len() as u64) as usize;
                let capture = count.min(remaining);
                if capture > 0 {
                    bytes.extend_from_slice(&buffer[..capture]);
                    if let Some(file) = &mut raw
                        && let Err(write_error) = file.write_all(&buffer[..capture])
                    {
                        error.get_or_insert_with(|| format!("write raw capture: {write_error}"));
                        raw = None;
                    }
                }
                overflow |= capture < count;
            }
            Err(read_error) if read_error.kind() == io::ErrorKind::Interrupted => continue,
            Err(read_error) => {
                error.get_or_insert_with(|| format!("read capture: {read_error}"));
                break;
            }
        }
    }
    Captured {
        bytes,
        overflow,
        error,
    }
}

#[cfg(unix)]
fn read_bounded_shared(
    mut reader: impl Read,
    raw_path: PathBuf,
    shared: Arc<Mutex<Captured>>,
    limit: u64,
) {
    let mut raw = match std::fs::File::create(&raw_path) {
        Ok(file) => Some(file),
        Err(error) => {
            if let Ok(mut captured) = shared.lock() {
                captured
                    .error
                    .get_or_insert_with(|| format!("create raw stdout capture: {error}"));
            }
            None
        }
    };
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                let (take, captured_bytes) = {
                    let mut captured = match shared.lock() {
                        Ok(captured) => captured,
                        Err(_) => return,
                    };
                    let remaining = limit.saturating_sub(captured.bytes.len() as u64) as usize;
                    let take = count.min(remaining);
                    captured.bytes.extend_from_slice(&buffer[..take]);
                    captured.overflow |= take < count;
                    (take, buffer[..take].to_vec())
                };
                if take > 0
                    && let Some(file) = &mut raw
                    && let Err(error) = file.write_all(&captured_bytes)
                {
                    if let Ok(mut captured) = shared.lock() {
                        captured
                            .error
                            .get_or_insert_with(|| format!("write raw stdout: {error}"));
                    }
                    raw = None;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                if let Ok(mut captured) = shared.lock() {
                    captured
                        .error
                        .get_or_insert_with(|| format!("read stdout: {error}"));
                }
                break;
            }
        }
    }
}

fn capture_completion_error(label: &str, capture: &Captured, joined: bool) -> Option<String> {
    if !joined {
        return Some(format!("{label} reader thread did not join"));
    }
    if capture.overflow {
        return Some(format!("{label} capture exceeded its byte limit"));
    }
    capture
        .error
        .as_ref()
        .map(|error| format!("{label} capture failed: {error}"))
}

#[derive(Debug, PartialEq)]
struct RackExitReceipt {
    code: Option<i32>,
    signal: Option<i32>,
    success: bool,
    stdout_reader_started: Option<bool>,
    stdout_reader_completed: Option<bool>,
    stdout_reader_joined: Option<bool>,
    stdout_bytes: Option<usize>,
    stdout_overflow: Option<bool>,
    stdout_error: Option<String>,
}

fn parse_rack_exit_receipt(source: &str) -> Result<RackExitReceipt, String> {
    if source.trim_start().starts_with('{') {
        let value: serde_json::Value =
            serde_json::from_str(source).map_err(|error| format!("parse JSON receipt: {error}"))?;
        let code_value = value
            .get("rack_code")
            .ok_or_else(|| "JSON receipt missing rack_code".to_owned())?;
        let code = if code_value.is_null() {
            None
        } else {
            Some(
                code_value
                    .as_i64()
                    .ok_or_else(|| "JSON rack_code must be an integer or null".to_owned())?
                    .try_into()
                    .map_err(|_| "JSON rack_code is outside the i32 range".to_owned())?,
            )
        };
        let signal_value = value
            .get("rack_signal")
            .ok_or_else(|| "JSON receipt missing rack_signal".to_owned())?;
        let signal = if signal_value.is_null() {
            None
        } else {
            Some(
                signal_value
                    .as_i64()
                    .ok_or_else(|| "JSON rack_signal must be an integer or null".to_owned())?
                    .try_into()
                    .map_err(|_| "JSON rack_signal is outside the i32 range".to_owned())?,
            )
        };
        let success = value
            .get("rack_success")
            .and_then(serde_json::Value::as_bool)
            .ok_or_else(|| "JSON receipt missing rack_success".to_owned())?;
        let stdout_bytes = match value.get("stdout_bytes") {
            None | Some(serde_json::Value::Null) => None,
            Some(raw) => {
                let bytes = raw.as_u64().ok_or_else(|| {
                    "JSON stdout_bytes must be an unsigned integer or null".to_owned()
                })?;
                Some(
                    usize::try_from(bytes)
                        .map_err(|_| "JSON stdout_bytes is outside the usize range".to_owned())?,
                )
            }
        };
        Ok(RackExitReceipt {
            code,
            signal,
            success,
            stdout_reader_started: value
                .get("stdout_reader_started")
                .and_then(serde_json::Value::as_bool),
            stdout_reader_completed: value
                .get("stdout_reader_completed")
                .and_then(serde_json::Value::as_bool),
            stdout_reader_joined: value
                .get("stdout_reader_joined")
                .and_then(serde_json::Value::as_bool),
            stdout_bytes,
            stdout_overflow: value
                .get("stdout_overflow")
                .and_then(serde_json::Value::as_bool),
            stdout_error: value
                .get("stdout_error")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
        })
    } else {
        let field = |name: &str| {
            source
                .lines()
                .find_map(|line| line.strip_prefix(name).map(str::trim))
                .ok_or_else(|| format!("legacy receipt missing {name}"))
        };
        let raw_code = field("rack_code=")?;
        let code = if raw_code == "None" {
            None
        } else if let Some(number) = raw_code
            .strip_prefix("Some(")
            .and_then(|number| number.strip_suffix(')'))
        {
            Some(
                number
                    .parse::<i32>()
                    .map_err(|error| format!("parse rack code: {error}"))?,
            )
        } else {
            Some(
                raw_code
                    .parse::<i32>()
                    .map_err(|error| format!("parse rack code: {error}"))?,
            )
        };
        let success = field("rack_success=")?
            .parse::<bool>()
            .map_err(|error| format!("parse rack_success: {error}"))?;
        Ok(RackExitReceipt {
            code,
            signal: None,
            success,
            stdout_reader_started: None,
            stdout_reader_completed: None,
            stdout_reader_joined: None,
            stdout_bytes: None,
            stdout_overflow: None,
            stdout_error: None,
        })
    }
}

#[test]
fn rack_exit_receipt_decoder_handles_legacy_some_code_without_external_files() {
    let decoded = parse_rack_exit_receipt("rack_code=Some(1)\nrack_success=false\n")
        .expect("decode a finite legacy-shaped receipt literal");
    assert_eq!(decoded.code, Some(1));
    assert_eq!(decoded.signal, None);
    assert!(!decoded.success);
    assert_eq!(decoded.stdout_reader_started, None);

    let json = r#"{"rack_code":0,"rack_signal":null,"rack_success":true,"stdout_reader_started":true,"stdout_reader_completed":true,"stdout_reader_joined":true,"stdout_bytes":65536,"stdout_overflow":false,"stdout_error":null}"#;
    let decoded = parse_rack_exit_receipt(json).expect("decode complete JSON exit receipt");
    assert_eq!(decoded.code, Some(0));
    assert_eq!(decoded.signal, None);
    assert_eq!(decoded.stdout_reader_joined, Some(true));
    assert_eq!(decoded.stdout_bytes, Some(65_536));
    assert_eq!(decoded.stdout_error, None);
    assert_eq!(
        parse_rack_exit_receipt(r#"{"rack_signal":null,"rack_success":true}"#).unwrap_err(),
        "JSON receipt missing rack_code"
    );
    assert!(parse_rack_exit_receipt("{\"rack_code\":").is_err());
    assert!(
        parse_rack_exit_receipt(r#"{"rack_code":"zero","rack_signal":null,"rack_success":true}"#)
            .is_err()
    );
    assert_eq!(
        parse_rack_exit_receipt(
            r#"{"rack_code":0,"rack_signal":null,"rack_success":true,"stdout_bytes":null}"#
        )
        .unwrap()
        .stdout_bytes,
        None
    );
    assert_eq!(
        parse_rack_exit_receipt(
            r#"{"rack_code":0,"rack_signal":null,"rack_success":true,"stdout_bytes":0}"#
        )
        .unwrap()
        .stdout_bytes,
        Some(0)
    );
    assert_eq!(
        parse_rack_exit_receipt(
            r#"{"rack_code":0,"rack_signal":null,"rack_success":true,"stdout_bytes":"0"}"#
        )
        .unwrap_err(),
        "JSON stdout_bytes must be an unsigned integer or null"
    );
    let max_u64_receipt = r#"{"rack_code":0,"rack_signal":null,"rack_success":true,"stdout_bytes":18446744073709551615}"#;
    if usize::BITS == 64 {
        assert_eq!(
            parse_rack_exit_receipt(max_u64_receipt)
                .unwrap()
                .stdout_bytes,
            Some(usize::MAX)
        );
    } else {
        assert_eq!(
            parse_rack_exit_receipt(max_u64_receipt).unwrap_err(),
            "JSON stdout_bytes is outside the usize range"
        );
    }
    assert_eq!(
        parse_rack_exit_receipt(
            r#"{"rack_code":2147483647,"rack_signal":-2147483648,"rack_success":true}"#
        )
        .unwrap()
        .code,
        Some(i32::MAX)
    );
    assert_eq!(
        parse_rack_exit_receipt(
            r#"{"rack_code":2147483648,"rack_signal":null,"rack_success":true}"#
        )
        .unwrap_err(),
        "JSON rack_code is outside the i32 range"
    );
    assert_eq!(
        parse_rack_exit_receipt(r#"{"rack_code":0,"rack_signal":-2147483649,"rack_success":true}"#)
            .unwrap_err(),
        "JSON rack_signal is outside the i32 range"
    );
}

fn clear_inherited_test_hooks(command: &mut Command) {
    for hook in [
        "OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE",
        "OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE",
        "OXURACK_RACK_LIVE_TEST_POST_REAP_MS",
    ] {
        command.env_remove(hook);
    }
}

fn resource(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources/patches")
        .join(name)
}

#[cfg(unix)]
fn read_ui_diagnostics(
    directory: &Path,
) -> std::collections::BTreeMap<String, Vec<serde_json::Value>> {
    use std::os::unix::fs::PermissionsExt;

    assert_eq!(
        std::fs::metadata(directory).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let mut names = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(
        names,
        ["editor-ipc.jsonl", "editor-main.jsonl", "parent.jsonl"]
    );

    let fields = [
        "schema_version",
        "role",
        "pid",
        "seq",
        "elapsed_ns",
        "event",
        "payload",
    ];
    let mut logs = std::collections::BTreeMap::new();
    for (name, role) in [
        ("parent.jsonl", "parent"),
        ("editor-main.jsonl", "editor_main"),
        ("editor-ipc.jsonl", "editor_ipc"),
    ] {
        let path = directory.join(name);
        let metadata = std::fs::metadata(&path).unwrap();
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600, "{path:?}");
        assert!(
            metadata.len() <= 16 * 1024 * 1024,
            "{path:?} exceeded role cap"
        );
        let bytes = std::fs::read(&path).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        let mut previous_sequence = 0;
        let mut previous_elapsed = 0;
        let records = text
            .lines()
            .map(|line| {
                assert!(
                    line.len() < 32 * 1024,
                    "oversized diagnostic row in {path:?}"
                );
                let value: serde_json::Value = serde_json::from_str(line).unwrap();
                let object = value.as_object().unwrap();
                let mut actual = object.keys().map(String::as_str).collect::<Vec<_>>();
                actual.sort();
                let mut expected = fields.to_vec();
                expected.sort();
                assert_eq!(actual, expected, "schema fields in {path:?}");
                assert_eq!(value["schema_version"], 1);
                assert_eq!(value["role"], role);
                assert!(value["pid"].as_u64().is_some_and(|pid| pid > 0));
                let sequence = value["seq"].as_u64().unwrap();
                let elapsed = value["elapsed_ns"].as_u64().unwrap();
                assert!(
                    sequence > previous_sequence,
                    "sequence did not increase in {path:?}"
                );
                assert!(
                    elapsed >= previous_elapsed,
                    "elapsed time decreased in {path:?}"
                );
                previous_sequence = sequence;
                previous_elapsed = elapsed;
                value
            })
            .collect::<Vec<_>>();
        assert!(!records.is_empty(), "empty diagnostics role {role}");
        logs.insert(name.to_owned(), records);
    }
    logs
}

#[cfg(unix)]
fn set_pty_geometry(master: &OwnedFd, rows: u16, cols: u16) -> io::Result<()> {
    let size = nix::libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCSWINSZ reads this initialized value and updates only this
    // owned PTY's window dimensions.
    let result = unsafe { nix::libc::ioctl(master.as_raw_fd(), nix::libc::TIOCSWINSZ, &size) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(unix)]
fn diagnostic_scope_identity(payload: &serde_json::Value) -> Result<(u64, Option<u64>), String> {
    let revision = payload
        .get("revision")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "Scope identity omitted a nonnegative revision".to_owned())?;
    let image_id = match payload.get("image_id") {
        Some(serde_json::Value::Null) => None,
        Some(value) => Some(
            value
                .as_u64()
                .ok_or_else(|| "Scope image identity was neither null nor unsigned".to_owned())?,
        ),
        None => return Err("Scope identity omitted image_id".to_owned()),
    };
    Ok((revision, image_id))
}

#[cfg(unix)]
fn validate_ui_scope_panel(
    target: &serde_json::Value,
    panel: &serde_json::Value,
) -> Result<String, String> {
    let mode = target
        .get("mode")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "Scope target omitted mode".to_owned())?;
    if mode == "off" {
        return Err("Off mode cannot request a Scope panel".to_owned());
    }
    if !matches!(mode, "live" | "frozen") {
        return Err("Scope target has an unknown mode".to_owned());
    }
    let (revision, image_id) = diagnostic_scope_identity(target)?;
    let image_display = image_id.unwrap_or(0);
    let number = |field: &str| {
        target
            .get(field)
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| format!("Scope target omitted unsigned {field}"))
    };
    let optional_number = |field: &str| -> Result<Option<u64>, String> {
        match target.get(field) {
            Some(serde_json::Value::Null) => Ok(None),
            Some(value) => value
                .as_u64()
                .map(Some)
                .ok_or_else(|| format!("Scope target {field} was neither null nor unsigned")),
            None => Err(format!("Scope target omitted {field}")),
        }
    };
    let captured_sample = optional_number("captured_sample")?;
    let captured_epoch = optional_number("captured_epoch")?;
    let current_epoch = number("current_epoch")?;
    let current_first_record = number("current_first_record")?;
    let boundary = target
        .get("boundary_reason")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "Scope target omitted boundary_reason".to_owned())?;
    let body = match target.get("body") {
        Some(serde_json::Value::Null) => "Scope awaiting capture\n".to_owned(),
        Some(value) => value
            .as_str()
            .ok_or_else(|| "Scope target body was neither null nor text".to_owned())?
            .to_owned(),
        None => return Err("Scope target omitted body".to_owned()),
    };
    let text = panel
        .get("text")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "requested Scope panel omitted text".to_owned())?;
    let lines = text.splitn(4, '\n').collect::<Vec<_>>();
    if lines.len() != 4 {
        return Err("requested Scope panel lacked its four-line metadata prefix".to_owned());
    }
    let expected_header = format!("scope mode={mode} revision={revision} image_id={image_display}");
    let expected_sample = format!(
        "sample={} captured_epoch={}",
        captured_sample.unwrap_or(0),
        captured_epoch.unwrap_or(current_epoch)
    );
    let stale = captured_epoch.is_some_and(|captured| captured != current_epoch);
    let expected_state =
        format!("epoch={current_epoch} cut={current_first_record} why={boundary} stale={stale}");
    if lines[0] != expected_header || lines[1] != expected_sample || lines[2] != expected_state {
        return Err("requested Scope panel metadata diverged from its accepted update".to_owned());
    }
    if lines[3] != body {
        return Err("requested Scope panel body diverged from its accepted update".to_owned());
    }
    let field = |name: &str| {
        panel
            .get(name)
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| format!("requested Scope panel omitted unsigned {name}"))
    };
    if field("byte_len")? != text.len() as u64
        || field("cr_count")? != text.matches('\r').count() as u64
        || field("lf_count")? != text.matches('\n').count() as u64
        || field("tab_count")? != text.matches('\t').count() as u64
        || field("esc_count")? != text.matches('\u{1b}').count() as u64
    {
        return Err("requested Scope panel shape metadata was incorrect".to_owned());
    }
    let expected_lengths = text
        .lines()
        .map(|line| line.len() as u64)
        .collect::<Vec<_>>();
    let lengths = panel
        .get("line_lengths")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "requested Scope panel omitted line_lengths".to_owned())?
        .iter()
        .map(|value| {
            value
                .as_u64()
                .ok_or_else(|| "requested Scope line length was not unsigned".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if lengths != expected_lengths {
        return Err("requested Scope panel line_lengths were incorrect".to_owned());
    }
    Ok(body)
}

#[cfg(unix)]
fn assert_ui_scope_diagnostics_correlate(
    logs: &std::collections::BTreeMap<String, Vec<serde_json::Value>>,
) {
    use std::collections::BTreeSet;

    let parent = &logs["parent.jsonl"];
    let editor_ipc = &logs["editor-ipc.jsonl"];
    let editor_main = &logs["editor-main.jsonl"];
    let records = |rows: &[serde_json::Value], event: &str| {
        rows.iter()
            .filter(|record| record["event"] == event)
            .map(|record| record["payload"].clone())
            .collect::<Vec<_>>()
    };
    let desired = records(parent, "scope_enqueue_desired");
    let wire = records(parent, "scope_wire_frame_completed");
    let received = records(editor_ipc, "scope_received");
    let outcomes = records(editor_ipc, "scope_apply_result");
    let panels = records(editor_main, "scope_prompt_panel_requested");
    assert!(
        !desired.is_empty() && !received.is_empty(),
        "Scope transport events were absent"
    );
    let identity = |payload: &serde_json::Value| diagnostic_scope_identity(payload);
    for payload in desired
        .iter()
        .chain(&wire)
        .chain(&received)
        .chain(&outcomes)
    {
        identity(payload).expect("Scope event has a typed revision/image identity");
    }
    let mut accepted = BTreeSet::new();
    for receipt in &received {
        let key = identity(receipt).expect("valid child Scope identity");
        let target = desired
            .iter()
            .find(|row| identity(row).expect("typed desired identity") == key)
            .unwrap_or_else(|| panic!("child receipt {key:?} lacked desired update"));
        let completed = wire
            .iter()
            .find(|row| identity(row).expect("typed wire identity") == key)
            .unwrap_or_else(|| panic!("child receipt {key:?} lacked completed wire frame"));
        for field in [
            "revision",
            "image_id",
            "captured_sample",
            "captured_epoch",
            "current_epoch",
            "first_record",
            "current_first_record",
            "mode",
            "boundary_reason",
            "body",
        ] {
            assert_eq!(
                receipt[field], target[field],
                "child receipt {key:?} changed {field}"
            );
        }
        for field in [
            "revision",
            "image_id",
            "captured_sample",
            "current_epoch",
            "current_first_record",
            "carrier",
        ] {
            assert_eq!(
                completed[field], target[field],
                "completed wire {key:?} changed {field}"
            );
        }
        let outcome = outcomes
            .iter()
            .find(|row| identity(row).expect("typed outcome identity") == key)
            .unwrap_or_else(|| panic!("child receipt {key:?} lacked apply result"));
        if outcome["result"] == "accepted" {
            accepted.insert(key);
        }
    }
    assert!(!accepted.is_empty(), "no Scope update was accepted");
    assert!(
        desired.iter().any(|target| {
            target["mode"] == "frozen"
                && target["carrier"] == "protected_fence"
                && identity(target).is_ok_and(|key| accepted.contains(&key))
        }),
        "no accepted frozen protected-fence update was observed"
    );

    let mut saw_four_lane_live_panel = false;
    for panel in panels {
        let text = panel["text"].as_str().expect("panel text");
        let lines = text.splitn(4, '\n').collect::<Vec<_>>();
        assert_eq!(lines.len(), 4, "Scope panel metadata prefix was incomplete");
        let matching = accepted
            .iter()
            .filter_map(|key| {
                desired
                    .iter()
                    .find(|row| identity(row).expect("typed desired panel identity") == *key)
            })
            .find(|target| {
                let header = format!(
                    "scope mode={} revision={} image_id={}",
                    target["mode"].as_str().unwrap(),
                    target["revision"].as_u64().unwrap(),
                    target["image_id"].as_u64().unwrap_or(0)
                );
                lines[0] == header
            })
            .unwrap_or_else(|| panic!("requested panel had no accepted owner: {text:?}"));
        let body = validate_ui_scope_panel(matching, &panel).expect("valid exact Scope panel");
        if matching["mode"] == "live"
            && [
                "lfo_main.bipolar_out",
                "clock_main.pulse",
                "tm_main.note",
                "tm_main.note_valid",
            ]
            .iter()
            .all(|lane| body.contains(lane))
            && body.contains("axis=")
        {
            saw_four_lane_live_panel = true;
        }
    }
    assert!(
        saw_four_lane_live_panel,
        "no requested live panel contained all selected lanes and a sample axis"
    );

    let queued = records(editor_main, "protected_paint_ack_queued")
        .iter()
        .map(|payload| {
            payload["request_id"]
                .as_u64()
                .expect("numeric queued ACK ID")
        })
        .collect::<BTreeSet<_>>();
    let received_acks = records(parent, "protected_paint_ack_received")
        .iter()
        .map(|payload| {
            payload["request_id"]
                .as_u64()
                .expect("numeric received ACK ID")
        })
        .collect::<BTreeSet<_>>();
    assert!(
        !queued.is_empty() && queued == received_acks,
        "protected paint ACK identities differed"
    );
    let published = records(editor_main, "renderer_progress_published")
        .iter()
        .map(|payload| {
            payload["progress_epoch"]
                .as_u64()
                .expect("numeric published progress epoch")
        })
        .collect::<BTreeSet<_>>();
    let progress_received = records(parent, "renderer_progress_received")
        .iter()
        .map(|payload| {
            payload["progress_epoch"]
                .as_u64()
                .expect("numeric received progress epoch")
        })
        .collect::<BTreeSet<_>>();
    assert!(!progress_received.is_empty() && progress_received.is_subset(&published));
    assert!(
        records(parent, "termios_restore_verify")
            .iter()
            .any(|payload| payload["result"] == "verified")
    );
    assert!(
        records(parent, "editor_child_exit_observed")
            .iter()
            .any(|payload| payload["success"] == true)
    );
}

#[cfg(unix)]
#[derive(Debug, Clone, Eq, PartialEq)]
struct ScopeStatus {
    mode: String,
    running: bool,
    revision: u64,
    current_epoch: u64,
    captured_epoch: Option<u64>,
    image: Option<u64>,
    captured_sample: Option<u64>,
    current_sample: u64,
    cut: u64,
    why: String,
}

#[cfg(unix)]
#[derive(Debug, Clone, Eq, PartialEq)]
struct ScopePanelFrame {
    mode: String,
    revision: u64,
    image_id: u64,
    sample: u64,
    text: String,
}

#[cfg(unix)]
fn complete_scope_panel_frames(bytes: &[u8]) -> Vec<ScopePanelFrame> {
    let visible = visible_terminal(bytes);
    let Ok(text) = std::str::from_utf8(&visible) else {
        return Vec::new();
    };
    let lines = text.lines().collect::<Vec<_>>();
    let number = |line: &str, name: &str| {
        line.split_whitespace()
            .find_map(|field| field.strip_prefix(&format!("{name}=")))
            .and_then(|value| value.parse::<u64>().ok())
    };
    let mut frames = Vec::new();
    for start in 0..lines.len().saturating_sub(5) {
        let header = lines[start].split_whitespace().collect::<Vec<_>>();
        if header.len() != 4
            || header[0] != "scope"
            || !matches!(header[1], "mode=live" | "mode=frozen")
        {
            continue;
        }
        let mode = header[1].strip_prefix("mode=").unwrap().to_owned();
        let Some(revision) = number(lines[start], "revision") else {
            continue;
        };
        let Some(image_id) = number(lines[start], "image_id") else {
            continue;
        };
        let Some(sample) = number(lines[start + 1], "sample") else {
            continue;
        };
        if !lines[start + 1].contains("captured_epoch=")
            || !lines[start + 2].starts_with("epoch=")
            || !lines[start + 2].contains(" cut=")
            || !lines[start + 2].contains(" why=")
            || !lines[start + 2].contains(" stale=")
            || !lines[start + 3].starts_with("Scope ")
        {
            continue;
        }
        let Some(limits) = lines[start + 4..]
            .iter()
            .position(|line| {
                *line == "limits: mixed FIFO may start mid-sample/note; resets may be undetected"
            })
            .map(|offset| start + 4 + offset)
        else {
            continue;
        };
        if lines.get(limits + 1).copied()
            != Some("overwritten counts records; clear/reselect drops prior history")
        {
            continue;
        }
        let panel_lines = &lines[start..=limits + 1];
        let panel_text = panel_lines.join("\n");
        if panel_lines.len() > 83
            || panel_text.len() > 12_800
            || panel_lines
                .iter()
                .any(|line| !line.is_ascii() || line.len() > 80)
        {
            continue;
        }
        frames.push(ScopePanelFrame {
            mode,
            revision,
            image_id,
            sample,
            text: panel_text,
        });
    }
    frames
}

#[cfg(unix)]
fn distinct_increasing_live_scope_frames(frames: &[ScopePanelFrame]) -> Vec<ScopePanelFrame> {
    let mut distinct = Vec::new();
    for frame in frames.iter().filter(|frame| frame.mode == "live") {
        if distinct.last().is_none_or(|prior: &ScopePanelFrame| {
            frame.revision > prior.revision
                && frame.image_id > prior.image_id
                && frame.sample > prior.sample
        }) {
            distinct.push(frame.clone());
        }
    }
    distinct
}

#[cfg(unix)]
fn two_newer_live_scope_frames(frames: &[ScopePanelFrame], baseline: (u64, u64, u64)) -> bool {
    distinct_increasing_live_scope_frames(frames)
        .iter()
        .filter(|frame| {
            frame.revision > baseline.0 && frame.image_id > baseline.1 && frame.sample > baseline.2
        })
        .count()
        >= 2
}

#[cfg(unix)]
fn parse_scope_status_record(bytes: &[u8]) -> Result<ScopeStatus, String> {
    let visible = visible_terminal(bytes);
    let text = String::from_utf8_lossy(&visible);
    let line = text
        .split(['\n', '\r'])
        .rev()
        .find_map(|line| {
            let record_at = line.rfind("scope mode=")?;
            let record = &line[record_at..];
            record.contains(" running=").then_some(record)
        })
        .ok_or_else(|| format!("Scope status line was absent: {text:?}"))?;
    let fields = line
        .split_whitespace()
        .filter_map(|field| {
            let (key, value) = field.split_once('=')?;
            Some((key.to_owned(), value.to_owned()))
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let get = |name: &str| {
        fields
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| format!("Scope status omitted {name}: {line:?}"))
    };
    let number = |name: &str| -> Result<u64, String> {
        get(name)?
            .parse()
            .map_err(|error| format!("Scope status {name} was not unsigned: {error}: {line:?}"))
    };
    let optional_number = |name: &str| -> Result<Option<u64>, String> {
        match get(name)? {
            "none" => Ok(None),
            value => value.parse().map(Some).map_err(|error| {
                format!("Scope status {name} was not unsigned or none: {error}: {line:?}")
            }),
        }
    };
    let mode = get("mode")?.to_owned();
    if !matches!(mode.as_str(), "off" | "live" | "frozen") {
        return Err(format!("unknown Scope mode in status: {line:?}"));
    }
    let running = get("running")?
        .parse()
        .map_err(|error| format!("Scope status running was not boolean: {error}: {line:?}"))?;
    let why = get("why")?.to_owned();
    if !matches!(
        why.as_str(),
        "initial" | "select" | "reset" | "play" | "load" | "restart" | "unload" | "remove"
    ) {
        return Err(format!("unknown Scope boundary reason in status: {line:?}"));
    }
    Ok(ScopeStatus {
        mode,
        running,
        revision: number("revision")?,
        current_epoch: number("current_epoch")?,
        captured_epoch: optional_number("captured_epoch")?,
        image: optional_number("image")?,
        captured_sample: optional_number("captured_sample")?,
        current_sample: number("current_sample")?,
        cut: number("cut")?,
        why,
    })
}

#[cfg(unix)]
fn complete_scope_plot_frame(bytes: &[u8]) -> Result<String, String> {
    let visible = visible_terminal(bytes);
    let header = visible
        .windows(b"Scope ".len())
        .rposition(|window| window == b"Scope ")
        .ok_or_else(|| "Scope command reply omitted its frame header".to_owned())?;
    let remainder = &visible[header..];
    let footer = b"overwritten counts records; clear/reselect drops prior history";
    let footer_start = remainder
        .windows(footer.len())
        .position(|window| window == footer)
        .ok_or_else(|| "Scope frame omitted its final footer".to_owned())?;
    let footer_end = footer_start + footer.len();
    let mut end = remainder[footer_end..]
        .iter()
        .position(|byte| *byte == b'\n')
        .map_or(remainder.len(), |offset| footer_end + offset);
    if end > 0 && remainder[end - 1] == b'\r' {
        end -= 1;
    }
    let frame = String::from_utf8(remainder[..end].to_vec())
        .map_err(|error| format!("Scope frame was not ASCII/UTF-8: {error}"))?
        .replace("\r\n", "\n");
    let lines = frame.lines().collect::<Vec<_>>();
    if frame.len() > 12_000 || lines.len() > 80 || !frame.is_ascii() {
        return Err(format!(
            "Scope frame exceeded ASCII geometry: bytes={}, lines={}, ascii={}",
            frame.len(),
            lines.len(),
            frame.is_ascii()
        ));
    }
    if let Some((index, line)) = lines.iter().enumerate().find(|(_, line)| line.len() > 80) {
        return Err(format!(
            "Scope frame line {} exceeded 80 columns ({} bytes): {line:?}",
            index + 1,
            line.len()
        ));
    }
    Ok(frame)
}

#[cfg(unix)]
fn scope_status(session: &mut PtySession) -> ScopeStatus {
    let start = session.captured.len();
    command(session, "scope status", b" running=").unwrap();
    parse_scope_status_record(&session.captured[start..])
        .unwrap_or_else(|error| panic!("parse fresh Scope status: {error}"))
}

#[cfg(unix)]
fn save_scope_csv(session: &mut PtySession, path: &Path) -> Result<(), String> {
    let start = session.captured.len();
    let line = format!("scope-save {}", path.display());
    session.send(line.as_bytes())?;
    session.send(b"\r")?;
    session.wait_for(|bytes| {
        let fresh = &bytes[start..];
        fresh
            .windows(b"saved Scope CSV".len())
            .any(|window| window == b"saved Scope CSV")
            || fresh
                .windows(b"Scope save failed:".len())
                .any(|window| window == b"Scope save failed:")
            || fresh
                .windows(b"usage: scope-save".len())
                .any(|window| window == b"usage: scope-save")
    })?;
    let response = visible_terminal(&session.captured[start..]);
    if !response
        .windows(b"saved Scope CSV".len())
        .any(|window| window == b"saved Scope CSV")
    {
        return Err(format!(
            "scope-save returned an unexpected fresh response: {:?}",
            String::from_utf8_lossy(&response)
        ));
    }
    session.wait_prompt()?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn scope_status_literal_keeps_zero_none_and_record_boundaries_distinct() {
    let fixture = concat!(
        "\r\nscope mode=frozen running=true revision=7 current_epoch=2 ",
        "captured_epoch=none image=0 captured_sample=0 current_sample=0 cut=0 why=reset\r\n",
        "scope mode=frozen revision=99 image_id=99\r\n",
    );
    let status = parse_scope_status_record(fixture.as_bytes()).unwrap();
    assert_eq!(status.mode, "frozen");
    assert!(status.running);
    assert_eq!(status.revision, 7);
    assert_eq!(status.current_epoch, 2);
    assert_eq!(status.captured_epoch, None);
    assert_eq!(status.image, Some(0));
    assert_eq!(status.captured_sample, Some(0));
    assert_eq!(status.current_sample, 0);
    assert_eq!(status.cut, 0);
    assert_eq!(status.why, "reset");

    let cursor_cleared = concat!(
        "[ready]> \u{1b}[?25h\u{1b}[?25l\u{1b}[100;1H\u{1b}[100;1H\u{1b}[J",
        "scope mode=frozen running=true revision=7 current_epoch=2 ",
        "captured_epoch=none image=0 captured_sample=0 current_sample=0 cut=0 why=reset\r\n",
        "scope mode=frozen revision=99 image_id=99\r\n",
    );
    let prefixed_status = parse_scope_status_record(cursor_cleared.as_bytes()).unwrap();
    assert_eq!(prefixed_status.mode, "frozen");
    assert_eq!(prefixed_status.revision, 7);
    assert_eq!(prefixed_status.image, Some(0));
    assert_eq!(prefixed_status.captured_epoch, None);

    let incomplete_newer = format!("{fixture}scope mode=live running=true revision=8\r\n");
    assert!(parse_scope_status_record(incomplete_newer.as_bytes()).is_err());
    let incomplete_cursor_cleared =
        format!("{cursor_cleared}scope mode=live running=true revision=8\r\n");
    assert!(parse_scope_status_record(incomplete_cursor_cleared.as_bytes()).is_err());
}

#[cfg(unix)]
#[test]
fn complete_scope_plot_frame_requires_footer_and_ascii_bounds() {
    let frame = concat!(
        "Scope demo.ron\r\n",
        "completed_samples=42\r\n",
        "axis=1..42 window<=1024\r\n",
        "overwritten counts records; clear/reselect drops prior history\r\n",
        "[ready]> \u{1b}[?25h",
    );
    let parsed = complete_scope_plot_frame(frame.as_bytes()).unwrap();
    assert!(parsed.starts_with("Scope demo.ron\n"));
    assert!(parsed.ends_with("overwritten counts records; clear/reselect drops prior history"));
    assert!(complete_scope_plot_frame(b"Scope demo\naxis=1..2\n").is_err());
    let oversized_line = format!(
        "Scope demo\n{}\noverwritten counts records; clear/reselect drops prior history",
        "x".repeat(81)
    );
    assert!(complete_scope_plot_frame(oversized_line.as_bytes()).is_err());
}

#[cfg(unix)]
#[test]
fn live_scope_frame_pair_requires_complete_distinct_increasing_images() {
    let panel = |revision: u64, image: u64, sample: u64| {
        format!(
            "scope mode=live revision={revision} image_id={image}\nsample={sample} captured_epoch=1\nepoch=2 cut=0 why=play stale=false\nScope patch\ncompleted_samples={sample}\naxis=1..{sample} window<=1024\nlimits: mixed FIFO may start mid-sample/note; resets may be undetected\noverwritten counts records; clear/reselect drops prior history"
        )
    };
    let baseline = (9, 7, 150);
    let first = panel(10, 8, 300);
    let second = panel(11, 9, 420);
    let baseline_plus_one = format!("{}\n{first}", panel(9, 7, 150));
    let duplicate = format!("{first}\n{first}");
    let pair = format!("{first}\n{second}");
    let one = complete_scope_panel_frames(baseline_plus_one.as_bytes());
    let repeated = complete_scope_panel_frames(duplicate.as_bytes());
    let both = complete_scope_panel_frames(pair.as_bytes());
    assert_eq!(one.len(), 2);
    assert_eq!(repeated.len(), 2);
    assert_eq!(both.len(), 2);
    assert!(!two_newer_live_scope_frames(&one, baseline));
    assert!(!two_newer_live_scope_frames(&repeated, baseline));
    assert!(two_newer_live_scope_frames(&both, baseline));
    assert_eq!(both[0].sample, 300);
    assert_eq!(both[1].sample, 420);
}

#[cfg(unix)]
fn wait_scope_current_sample(
    session: &mut PtySession,
    minimum: u64,
    timeout: Duration,
) -> ScopeStatus {
    let deadline = Instant::now() + timeout;
    let mut status = scope_status(session);
    while status.current_sample < minimum && Instant::now() < deadline {
        fixed_duration_pump(session.pump_for(Duration::from_millis(250)))
            .unwrap_or_else(|error| panic!("Scope progress pump failed: {error}"));
        status = scope_status(session);
    }
    status
}

#[cfg(unix)]
#[test]
fn ui_scope_diagnostics_controls_keep_null_zero_and_off_distinct() {
    use serde_json::{Value, json};

    assert_eq!(
        "a\nb\n".len(),
        4,
        "diagnostic byte_len includes LF terminators"
    );
    assert_eq!(
        "a\nb\n".lines().map(str::len).collect::<Vec<_>>(),
        [1, 1],
        "splitlines-style geometry excludes the trailing empty line"
    );
    let live_body =
        "axis=0..1\nlfo_main.bipolar_out\nclock_main.pulse\ntm_main.note\ntm_main.note_valid\n";
    let live = json!({
        "revision": 10, "image_id": 10, "captured_sample": 10, "captured_epoch": 1,
        "current_epoch": 1, "first_record": 0, "current_first_record": 0,
        "mode": "live", "boundary_reason": "select", "body": live_body,
        "carrier": "scope_update"
    });
    let frozen = json!({
        "revision": 11, "image_id": 11, "captured_sample": 20, "captured_epoch": 0,
        "current_epoch": 1, "first_record": 0, "current_first_record": 0,
        "mode": "frozen", "boundary_reason": "reset", "body": "frozen body\n",
        "carrier": "protected_fence"
    });
    let awaiting = json!({
        "revision": 12, "image_id": null, "captured_sample": null, "captured_epoch": null,
        "current_epoch": 2, "first_record": 0, "current_first_record": 0,
        "mode": "live", "boundary_reason": "select", "body": null,
        "carrier": "scope_update"
    });
    let off = json!({
        "revision": 13, "image_id": null, "captured_sample": null, "captured_epoch": null,
        "current_epoch": 2, "first_record": 0, "current_first_record": 0,
        "mode": "off", "boundary_reason": "select", "body": null,
        "carrier": "scope_update"
    });
    let identity = |payload: &Value| diagnostic_scope_identity(payload).unwrap();
    let wire_for = |target: &Value| {
        json!({
            "revision": target["revision"], "image_id": target["image_id"],
            "captured_sample": target["captured_sample"], "current_epoch": target["current_epoch"],
            "current_first_record": target["current_first_record"], "carrier": target["carrier"]
        })
    };
    let receipt_for = |target: &Value| {
        json!({
            "revision": target["revision"], "image_id": target["image_id"],
            "captured_sample": target["captured_sample"], "captured_epoch": target["captured_epoch"],
            "current_epoch": target["current_epoch"], "first_record": target["first_record"],
            "current_first_record": target["current_first_record"], "mode": target["mode"],
            "boundary_reason": target["boundary_reason"], "body": target["body"]
        })
    };
    let panel_for = |target: &Value| {
        let mode = target["mode"].as_str().unwrap();
        let revision = target["revision"].as_u64().unwrap();
        let image_id = target["image_id"].as_u64().unwrap_or(0);
        let captured_sample = target["captured_sample"].as_u64().unwrap_or(0);
        let current_epoch = target["current_epoch"].as_u64().unwrap();
        let captured_epoch = target["captured_epoch"].as_u64().unwrap_or(current_epoch);
        let cut = target["current_first_record"].as_u64().unwrap();
        let boundary = target["boundary_reason"].as_str().unwrap();
        let stale = target["captured_epoch"]
            .as_u64()
            .is_some_and(|epoch| epoch != current_epoch);
        let body = target["body"]
            .as_str()
            .unwrap_or("Scope awaiting capture\n");
        let text = format!(
            "scope mode={mode} revision={revision} image_id={image_id}\nsample={captured_sample} captured_epoch={captured_epoch}\nepoch={current_epoch} cut={cut} why={boundary} stale={stale}\n{body}"
        );
        json!({
            "text": text,
            "byte_len": text.len(),
            "cr_count": text.matches('\r').count(),
            "lf_count": text.matches('\n').count(),
            "tab_count": text.matches('\t').count(),
            "esc_count": text.matches('\u{1b}').count(),
            "line_lengths": text.lines().map(str::len).collect::<Vec<_>>()
        })
    };
    let event = |name: &str, payload: Value| json!({"event": name, "payload": payload});
    let desired = [live.clone(), frozen.clone(), awaiting.clone(), off.clone()];
    let wire = desired.iter().map(wire_for).collect::<Vec<_>>();
    let received = desired.iter().map(receipt_for).collect::<Vec<_>>();
    let outcomes = desired
        .iter()
        .map(|target| {
            json!({
                "revision": target["revision"], "image_id": target["image_id"], "result": "accepted"
            })
        })
        .collect::<Vec<_>>();
    let panels = [panel_for(&live), panel_for(&frozen), panel_for(&awaiting)];
    let logs = std::collections::BTreeMap::from([
        (
            "parent.jsonl".to_owned(),
            desired
                .iter()
                .map(|target| event("scope_enqueue_desired", target.clone()))
                .chain(
                    wire.iter()
                        .map(|frame| event("scope_wire_frame_completed", frame.clone())),
                )
                .chain(std::iter::once(event(
                    "protected_paint_ack_received",
                    json!({"request_id": 1}),
                )))
                .chain(std::iter::once(event(
                    "renderer_progress_received",
                    json!({"progress_epoch": 1}),
                )))
                .chain(std::iter::once(event(
                    "termios_restore_verify",
                    json!({"result": "verified"}),
                )))
                .chain(std::iter::once(event(
                    "editor_child_exit_observed",
                    json!({"success": true}),
                )))
                .collect(),
        ),
        (
            "editor-ipc.jsonl".to_owned(),
            received
                .iter()
                .map(|payload| event("scope_received", payload.clone()))
                .chain(
                    outcomes
                        .iter()
                        .map(|payload| event("scope_apply_result", payload.clone())),
                )
                .collect(),
        ),
        (
            "editor-main.jsonl".to_owned(),
            panels
                .iter()
                .map(|payload| event("scope_prompt_panel_requested", payload.clone()))
                .chain(std::iter::once(event(
                    "protected_paint_ack_queued",
                    json!({"request_id": 1}),
                )))
                .chain(std::iter::once(event(
                    "renderer_progress_published",
                    json!({"progress_epoch": 1}),
                )))
                .collect(),
        ),
    ]);
    assert_ui_scope_diagnostics_correlate(&logs);

    let mut counterfeit_epoch = panel_for(&frozen);
    counterfeit_epoch["text"] = counterfeit_epoch["text"]
        .as_str()
        .unwrap()
        .replace("captured_epoch=0", "captured_epoch=1")
        .replace("stale=true", "stale=false")
        .into();
    let text = counterfeit_epoch["text"].as_str().unwrap().to_owned();
    counterfeit_epoch["byte_len"] = json!(text.len());
    counterfeit_epoch["cr_count"] = json!(text.matches('\r').count());
    counterfeit_epoch["lf_count"] = json!(text.matches('\n').count());
    counterfeit_epoch["tab_count"] = json!(text.matches('\t').count());
    counterfeit_epoch["esc_count"] = json!(text.matches('\u{1b}').count());
    counterfeit_epoch["line_lengths"] = json!(text.lines().map(str::len).collect::<Vec<_>>());
    assert!(validate_ui_scope_panel(&frozen, &counterfeit_epoch).is_err());
    assert!(validate_ui_scope_panel(&off, &panel_for(&off)).is_err());
    assert!(panels.iter().all(|panel| {
        let text = panel["text"].as_str().unwrap();
        !text.starts_with("scope mode=off ")
    }));
    assert_eq!(identity(&awaiting), (12, None));
    assert_eq!(identity(&live), (10, Some(10)));
    assert_eq!(identity(&off), (13, None));
}

fn readme_controller_args(readme: &str, marker: &str) -> Vec<String> {
    let marker_at = readme.find(marker).expect("README controller marker");
    let after_marker = &readme[marker_at + marker.len()..];
    let command_start = after_marker.find('\n').expect("README marker line end") + 1;
    let command_and_fence = &after_marker[command_start..];
    let body = &command_and_fence[..command_and_fence.find("\n~~~").expect("README fence end")];
    let command = body.replace("\\\n", " ");
    let mut tokens = Vec::new();
    let mut token = String::new();
    let mut quote = None;
    let mut escaped = false;
    for ch in command.chars() {
        if escaped {
            token.push(ch);
            escaped = false;
        } else if ch == '\\' && quote != Some('\'') {
            escaped = true;
        } else if quote == Some(ch) {
            quote = None;
        } else if quote.is_none() && (ch == '\'' || ch == '"') {
            quote = Some(ch);
        } else if quote.is_none() && ch.is_whitespace() {
            if !token.is_empty() {
                tokens.push(std::mem::take(&mut token));
            }
        } else {
            token.push(ch);
        }
    }
    if !token.is_empty() {
        tokens.push(token);
    }
    assert!(
        quote.is_none() && !escaped,
        "unterminated README shell token"
    );
    assert_eq!(tokens.first().map(String::as_str), Some("env"));
    let mut offset = 1;
    let mut hooks = Vec::new();
    while tokens.get(offset).is_some_and(|token| token == "-u") {
        hooks.push(tokens.get(offset + 1).expect("env -u hook").as_str());
        offset += 2;
    }
    assert_eq!(
        hooks,
        [
            "OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE",
            "OXURACK_RACK_LIVE_TEST_POST_REAP_MS",
            "OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE",
        ]
    );
    assert_eq!(
        tokens.get(offset).map(String::as_str),
        Some("target/debug/oxurack")
    );
    offset += 1;
    let tail = &tokens[offset..];
    let redirect = tail
        .iter()
        .position(|token| token == ">")
        .expect("strict MIDI redirection");
    assert_eq!(
        redirect + 2,
        tail.len(),
        "unexpected README tokens after stdout redirection"
    );
    tail[..redirect].to_vec()
}

fn replace_readme_arg(args: &mut [String], option: &str, replacement: String) {
    let index = args
        .iter()
        .position(|arg| arg == option)
        .expect("README option");
    assert!(index + 1 < args.len(), "README option has a value");
    args[index + 1] = replacement;
}

#[test]
fn readme_controller_launch_shapes_reject_before_devices_and_reload_saved_patch() {
    let readme = include_str!("../../../README.md");
    for marker in [
        "# Controller discovery launch (no output selected)",
        "# Controller live witness launch",
        "# Fresh saved-patch reload launch",
    ] {
        assert_eq!(
            readme.matches(marker).count(),
            1,
            "README launch marker: {marker}"
        );
    }
    assert!(readme.contains("target/debug/oxurack \\\n"));
    assert!(readme.contains("crates/oxurack/resources/patches/turing-machine-lfo.ron"));
    assert!(readme.contains("crates/oxurack/resources/rack-live-controller.ron"));

    let temp = cli::fixture();
    let patch = resource("turing-machine-lfo.ron");
    let config_source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/rack-live-controller.ron");
    let copied_config = temp.path().join("controller.ron");
    std::fs::copy(&config_source, &copied_config).expect("copy README controller config");
    let unavailable_index = usize::MAX.to_string();
    let mut discovery_args =
        readme_controller_args(readme, "# Controller discovery launch (no output selected)");
    assert!(!discovery_args.contains(&"--output-name".to_owned()));
    replace_readme_arg(&mut discovery_args, "--patch", patch.display().to_string());
    replace_readme_arg(
        &mut discovery_args,
        "--config",
        copied_config.display().to_string(),
    );
    replace_readme_arg(
        &mut discovery_args,
        "--controller-input-index",
        unavailable_index.clone(),
    );

    let discovery = cli::app_command(&temp)
        .args(&discovery_args)
        .output()
        .expect("run README controller discovery command");
    let expected_rejection = format!("controller input index {unavailable_index} is unavailable");
    assert!(
        !discovery.status.success(),
        "discovery unexpectedly succeeded; stderr={:?}",
        discovery.stderr
    );
    assert_eq!(discovery.status.code(), Some(1), "{:?}", discovery.stderr);
    assert!(String::from_utf8_lossy(&discovery.stderr).contains(&expected_rejection));
    assert!(
        discovery.stdout.is_empty(),
        "discovery emitted MIDI before input rejection"
    );

    let mut live_args = readme_controller_args(readme, "# Controller live witness launch");
    assert!(
        live_args
            .windows(2)
            .any(|pair| pair == ["--output-name", "MIDI Bus 1"])
    );
    replace_readme_arg(&mut live_args, "--patch", patch.display().to_string());
    replace_readme_arg(
        &mut live_args,
        "--config",
        copied_config.display().to_string(),
    );
    replace_readme_arg(
        &mut live_args,
        "--controller-input-index",
        unavailable_index.clone(),
    );
    replace_readme_arg(
        &mut live_args,
        "--output-name",
        "__nonexistent_review_output__".to_owned(),
    );
    let live = cli::app_command(&temp)
        .args(&live_args)
        .output()
        .expect("run README controller live rejection command");
    assert!(
        !live.status.success(),
        "live rejection unexpectedly succeeded; stderr={:?}",
        live.stderr
    );
    assert_eq!(live.status.code(), Some(1), "{:?}", live.stderr);
    assert!(String::from_utf8_lossy(&live.stderr).contains(&expected_rejection));
    assert!(
        live.stdout.is_empty(),
        "live launch emitted MIDI before input rejection"
    );

    let saved_patch = temp.path().join("saved-controller-witness.ron");
    let save_commands = format!(
        "set tm_main inversion_probability 0.75\nset lfo_main frequency_hz 3\nsave {}\nquit\n",
        saved_patch.display()
    );
    let saver = cli::app_command(&temp)
        .args([OsString::from("--patch"), patch.as_os_str().to_owned()])
        .write_stdin(save_commands.as_bytes())
        .output()
        .expect("run README patch save commands");
    assert!(
        saver.status.success(),
        "README patch save failed; stderr={:?}",
        saver.stderr
    );
    assert!(
        saved_patch.is_file(),
        "save command did not create the Patch"
    );
    let saver_stderr = String::from_utf8_lossy(&saver.stderr);
    assert!(
        saver_stderr.contains("tm_main.inversion_probability=0.75"),
        "{saver_stderr}"
    );
    assert!(
        saver_stderr.contains("lfo_main.frequency_hz=3"),
        "{saver_stderr}"
    );
    assert!(saver.stdout.is_empty(), "Patch save emitted MIDI");

    let mut reload_args = readme_controller_args(readme, "# Fresh saved-patch reload launch");
    assert_eq!(
        reload_args,
        ["--patch", "/tmp/rack-live-controller-witness.ron"]
    );
    replace_readme_arg(
        &mut reload_args,
        "--patch",
        saved_patch.display().to_string(),
    );
    let reload = cli::app_command(&temp)
        .args(&reload_args)
        .write_stdin(
            b"controller status\nget tm_main inversion_probability\nget lfo_main frequency_hz\nquit\n",
        )
        .output()
        .expect("run README saved-patch reload commands");
    assert!(
        reload.status.success(),
        "README saved-patch reload failed; stderr={:?}",
        reload.stderr
    );
    let reload_stderr = String::from_utf8_lossy(&reload.stderr);
    assert!(
        reload_stderr.contains("controller disabled"),
        "{reload_stderr}"
    );
    assert!(
        reload_stderr.contains("tm_main.inversion_probability=0.75"),
        "{reload_stderr}"
    );
    assert!(
        reload_stderr.contains("lfo_main.frequency_hz=3"),
        "{reload_stderr}"
    );
    assert!(reload.stdout.is_empty(), "Patch-only reload emitted MIDI");

    cli::finish_fixture(temp);
}

#[test]
fn patch_preload_and_empty_start_load_share_the_lifecycle() {
    let temp = cli::fixture();
    let patch = resource("turing-machine-lfo.ron");
    let save = temp.path().join("saved.ron");
    let scope_csv = temp.path().join("scope.csv");
    let input = format!(
        "load {}\nstatus\nset lfo_main frequency_hz 1\nplay\npause\nsave {}\nunload\nstatus\nload {}\nstatus\nquit\n",
        patch.display(),
        save.display(),
        patch.display()
    );
    let loaded = cli::app_command(&temp)
        .args([OsString::from("--patch"), patch.as_os_str().to_owned()])
        .write_stdin(b"status\nquit\n")
        .output()
        .expect("run preloaded empty-start lifecycle");
    assert!(
        loaded.status.success(),
        "preloaded empty-start failed; stderr={:?}",
        loaded.stderr
    );
    assert!(String::from_utf8_lossy(&loaded.stderr).contains("origin=Some(File("));

    let empty_started = cli::app_command(&temp)
        .write_stdin(input.as_bytes())
        .output()
        .expect("run empty-start lifecycle");
    assert!(
        empty_started.status.success(),
        "empty-start lifecycle failed; stderr={:?}",
        empty_started.stderr
    );
    let stderr = String::from_utf8_lossy(&empty_started.stderr);
    assert!(stderr.contains("loaded "));
    assert!(stderr.contains("playing from sample 0"));
    assert!(stderr.contains("unloaded"));
    assert!(stderr.contains("patch=<unloaded> sample=0 running=false"));
    assert!(stderr.contains("origin=Some(File("));
    assert!(
        save.is_file(),
        "save command did not create the requested patch"
    );

    let failed_patch = temp.path().join("missing.ron");
    let scope_input = format!(
        "load {}\nload {}\nplay\npause\nscope-save {}\nquit\n",
        failed_patch.display(),
        patch.display(),
        scope_csv.display(),
    );
    let scope_started = cli::app_command(&temp)
        .args([
            OsString::from("--scope-capacity"),
            OsString::from("4"),
            OsString::from("--scope-port"),
            OsString::from("lfo_main.bipolar_out"),
        ])
        .write_stdin(scope_input.as_bytes())
        .output()
        .expect("run empty-start Scope preference lifecycle");
    assert!(
        scope_started.status.success(),
        "Scope preference lifecycle failed; stderr={:?}",
        scope_started.stderr
    );
    let scope_stderr = String::from_utf8_lossy(&scope_started.stderr);
    assert!(scope_stderr.contains("load failed"), "{scope_stderr}");
    assert!(scope_stderr.contains("loaded "), "{scope_stderr}");
    let csv =
        std::fs::read_to_string(&scope_csv).expect("Scope CSV should be written after valid load");
    assert!(
        csv.lines()
            .next()
            .is_some_and(|line| line.starts_with("sample,")),
        "{csv}"
    );
    assert!(
        csv.lines()
            .skip(1)
            .all(|line| line.contains(",lfo_main,bipolar_out,")),
        "{csv}"
    );
    assert!(
        csv.lines().skip(1).count() <= 4,
        "Scope capture exceeded requested capacity: {csv}"
    );

    cli::finish_fixture(temp);
}

#[cfg(unix)]
#[test]
fn ui_diagnostics_correlate_hooked_live_scope_and_natural_shutdown() {
    let evidence = artifact_dir();
    let diagnostics = evidence.path().join("diagnostics");
    let patch = resource("turing-machine-lfo.ron");
    let args = [
        OsString::from("--patch"),
        OsString::from(patch.as_os_str()),
        OsString::from("--ui-diagnostics"),
        OsString::from(diagnostics.as_os_str()),
    ];
    let mut session = PtySession::spawn(
        &args,
        &[
            ("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE", "300"),
            ("OXURACK_DIAGNOSTICS_SENTINEL", "must-not-appear"),
        ],
        "hooked Scope diagnostics transport and terminal lifecycle",
    );
    assert!(matches!(session.wait_prompt(), Ok(PtyWait::Predicate)));

    let selectors = "scope-select [(\"lfo_main\",\"bipolar_out\"),(\"clock_main\",\"pulse\"),(\"tm_main\",\"note\"),(\"tm_main\",\"note_valid\")]";
    command(&mut session, selectors, b"Scope selectors updated").unwrap();
    command(
        &mut session,
        "set lfo_main frequency_hz 1",
        b"lfo_main.frequency_hz=1",
    )
    .unwrap();
    command(&mut session, "watch on", b"observation watch on").unwrap();
    command(&mut session, "scope live", b"Scope live").unwrap();
    set_pty_geometry(&session.master, 24, 80).expect("resize live Scope PTY to 24x80");
    command(&mut session, "scope status", b"scope mode=live").unwrap();
    set_pty_geometry(&session.master, 40, 120).expect("resize live Scope PTY to 40x120");
    command(&mut session, "scope status", b"scope mode=live").unwrap();
    let live_start = session.captured.len();
    command(&mut session, "play", b"playing from sample").unwrap();
    session
        .wait_for(|bytes| {
            bytes[live_start..]
                .windows(b"scope mode=live".len())
                .any(|window| window == b"scope mode=live")
        })
        .unwrap();

    let partial_start = session.captured.len();
    session.send(b"sta").unwrap();
    session
        .wait_for(|bytes| {
            bytes[partial_start..]
                .windows(b"sample=300".len())
                .any(|window| window == b"sample=300")
                && bytes[partial_start..]
                    .windows(b"change=Core(ParameterChanged".len())
                    .any(|window| window == b"change=Core(ParameterChanged")
        })
        .unwrap();
    session
        .wait_for(|bytes| {
            bytes[partial_start..]
                .windows(b"> sta".len())
                .any(|window| window == b"> sta")
        })
        .unwrap();
    let completion_start = session.captured.len();
    session.send(b"tus\r").unwrap();
    session
        .wait_for(|bytes| {
            status_sample_after(&visible_terminal(&bytes[completion_start..])).is_some()
        })
        .unwrap();
    let status_end = response_end(
        &session.captured,
        completion_start,
        b"global BPM is patch metadata",
    )
    .expect("complete partial status response marker");
    if !empty_ready_prompt_is_current(&session.captured[status_end..]) {
        let ready = session.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[status_end..]));
        assert!(
            matches!(ready, Ok(PtyWait::Predicate)),
            "status Ready: {ready:?}"
        );
    }
    let mut status = visible_terminal(&session.captured[completion_start..]);
    let mut sample = status_sample_after(&status).expect("partial status sample");
    let sample_deadline = Instant::now() + Duration::from_secs(8);
    while sample < 420 && Instant::now() < sample_deadline {
        let status_start = session.captured.len();
        session.send(b"status\r").unwrap();
        let response = session.wait_for(|bytes| {
            status_sample_after(&visible_terminal(&bytes[status_start..])).is_some()
        });
        assert!(
            matches!(response, Ok(PtyWait::Predicate)),
            "sample-barrier status response: {response:?}"
        );
        let status_end = response_end(
            &session.captured,
            status_start,
            b"global BPM is patch metadata",
        )
        .expect("complete sample-barrier status response marker");
        if !empty_ready_prompt_is_current(&session.captured[status_end..]) {
            let ready =
                session.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[status_end..]));
            assert!(
                matches!(ready, Ok(PtyWait::Predicate)),
                "sample-barrier Ready: {ready:?}"
            );
        }
        status = visible_terminal(&session.captured[status_start..]);
        sample = status_sample_after(&status).expect("sample-barrier status");
    }
    assert!(
        sample >= 420,
        "status crossed the wrong sample barrier: {status:?}"
    );

    command(&mut session, "scope freeze", b"Scope frozen").unwrap();
    command(&mut session, "scope resume", b"Scope live").unwrap();
    command(&mut session, "scope off", b"Scope off").unwrap();
    set_pty_geometry(&session.master, 24, 80).expect("resize Scope-off PTY to 24x80");
    command(&mut session, "scope status", b"scope mode=off").unwrap();
    set_pty_geometry(&session.master, 40, 120).expect("resize Scope-off PTY to 40x120");
    command(&mut session, "scope status", b"scope mode=off").unwrap();
    command(&mut session, "pause", b"paused at sample").unwrap();
    session.finish();
    assert_eq!(session.finished_kind, Some("natural"));
    assert!(
        session
            .finished_status
            .as_ref()
            .is_some_and(ExitStatus::success)
    );
    assert_eq!(session.termios_restored, Some(true));
    let midi = session.stdout.as_ref().expect("captured MIDI reader");
    assert_eq!(
        capture_completion_error("diagnostics MIDI", midi, true),
        None
    );
    assert!(strict_midi_trace_rows(&midi.bytes).is_some_and(|rows| rows > 0));

    let logs = read_ui_diagnostics(&diagnostics);
    for rows in logs.values() {
        let startup = rows
            .iter()
            .find(|record| record["event"] == "startup")
            .unwrap();
        let environment = startup["payload"]["environment"].as_object().unwrap();
        assert!(!environment.contains_key("OXURACK_DIAGNOSTICS_SENTINEL"));
        assert!(environment.keys().all(|key| {
            [
                "TERM",
                "TERM_PROGRAM",
                "TERM_PROGRAM_VERSION",
                "COLORTERM",
                "COLUMNS",
                "LINES",
                "ssh_present",
                "tmux_present",
            ]
            .contains(&key.as_str())
        }));
    }
    let parent_start = logs["parent.jsonl"]
        .iter()
        .find(|record| record["event"] == "startup")
        .unwrap();
    let editor_start = logs["editor-main.jsonl"]
        .iter()
        .find(|record| record["event"] == "startup")
        .unwrap();
    assert_eq!(
        parent_start["payload"]["environment"]["TERM"]["value"],
        "xterm-256color"
    );
    assert_eq!(
        editor_start["payload"]["environment"]["TERM"]["value"],
        "dumb"
    );
    let observed_geometry = logs["editor-main.jsonl"]
        .iter()
        .filter(|record| {
            record["event"] == "geometry_changed" && record["payload"]["stream"] == "stdin"
        })
        .filter_map(|record| {
            Some((
                record["payload"]["geometry"]["rows"].as_u64()?,
                record["payload"]["geometry"]["cols"].as_u64()?,
            ))
        })
        .collect::<Vec<_>>();
    assert!(
        observed_geometry
            .windows(4)
            .any(|sizes| { sizes == [(24, 80), (40, 120), (24, 80), (40, 120)] }),
        "did not observe both chronological live and Scope-off geometry pairs: {observed_geometry:?}"
    );
    assert_ui_scope_diagnostics_correlate(&logs);
    let retained = artifact_dir();
    for name in [
        "argv.txt",
        "process.txt",
        "pty.raw",
        "pty-input.raw",
        "stdout.raw",
    ] {
        let source = session.artifacts.path().join(name);
        if source.is_file() {
            std::fs::copy(&source, retained.path().join(name))
                .unwrap_or_else(|error| panic!("retain diagnostics TTY {name}: {error}"));
        }
    }
    for name in ["parent.jsonl", "editor-main.jsonl", "editor-ipc.jsonl"] {
        std::fs::copy(diagnostics.join(name), retained.path().join(name))
            .unwrap_or_else(|error| panic!("retain diagnostics role {name}: {error}"));
    }
    println!(
        "retained diagnostics TTY evidence at {}",
        retained.path().display()
    );
    remove_artifacts(evidence).expect("remove successful diagnostics artifacts");
}

#[cfg(unix)]
#[test]
fn ui_diagnostics_pipe_records_startup_environment_and_scope_transport() {
    let evidence = artifact_dir();
    let diagnostics = evidence.path().join("diagnostics");
    let patch = resource("turing-machine-lfo.ron");
    let args = [
        OsString::from("--patch"),
        patch.as_os_str().to_owned(),
        OsString::from("--ui-diagnostics"),
        diagnostics.as_os_str().to_owned(),
    ];
    let mut command = cli::app_command(&evidence);
    command
        .args(&args)
        .env("TERM", "xterm-256color")
        .env("OXURACK_DIAGNOSTICS_SENTINEL", "must-not-appear")
        .write_stdin(b"scope live\nscope status\nscope off\nstatus\nquit\n");
    let output = command.output().expect("run diagnostics PIPE scenario");
    std::fs::write(evidence.path().join("stdout.raw"), &output.stdout)
        .expect("retain diagnostics PIPE stdout before assertions");
    std::fs::write(evidence.path().join("stderr.raw"), &output.stderr)
        .expect("retain diagnostics PIPE stderr before assertions");
    std::fs::write(
        evidence.path().join("process.txt"),
        format!("args={args:?}\nstatus={:?}\n", output.status),
    )
    .expect("retain diagnostics PIPE command receipt before assertions");
    assert!(
        output.status.success(),
        "enabled diagnostics pipe failed: status={:?}; stderr={:?}",
        output.status,
        output.stderr
    );
    assert!(
        output.stdout.is_empty() || strict_midi_trace_rows(&output.stdout).is_some(),
        "pipe diagnostics MIDI output was not strict ASCII"
    );
    let logs = read_ui_diagnostics(&diagnostics);
    for (name, rows) in &logs {
        let startup = rows
            .iter()
            .find(|record| record["event"] == "startup")
            .unwrap_or_else(|| panic!("{name} omitted startup"));
        let payload = &startup["payload"];
        assert_eq!(payload["stdin_tty"], false, "{name}: {payload}");
        assert!(
            !payload["stdin_geometry"]["error"].is_null(),
            "{name} omitted failed stdin geometry: {payload}"
        );
    }
    let parent_start = logs["parent.jsonl"]
        .iter()
        .find(|record| record["event"] == "startup")
        .unwrap();
    let editor_start = logs["editor-main.jsonl"]
        .iter()
        .find(|record| record["event"] == "startup")
        .unwrap();
    assert_eq!(
        parent_start["payload"]["environment"]["TERM"]["value"],
        "xterm-256color"
    );
    assert_eq!(
        editor_start["payload"]["environment"]["TERM"]["value"],
        parent_start["payload"]["environment"]["TERM"]["value"]
    );
    for name in logs.keys() {
        let contents = std::fs::read_to_string(diagnostics.join(name)).unwrap();
        assert!(
            !contents.contains("must-not-appear"),
            "diagnostics sentinel leaked into {name}"
        );
    }
    let parent_scope = logs["parent.jsonl"]
        .iter()
        .filter(|record| record["event"] == "scope_enqueue_desired")
        .collect::<Vec<_>>();
    let child_scope = logs["editor-ipc.jsonl"]
        .iter()
        .filter(|record| record["event"] == "scope_received")
        .collect::<Vec<_>>();
    assert!(
        !parent_scope.is_empty() && !child_scope.is_empty(),
        "Scope parent request/child receipt was absent"
    );
    assert!(
        parent_scope.iter().any(|parent| {
            child_scope
                .iter()
                .any(|child| parent["payload"]["revision"] == child["payload"]["revision"])
        }),
        "no Scope revision correlated from parent request to editor receipt"
    );
    let retained = artifact_dir();
    for name in ["argv.txt", "stdout.raw", "stderr.raw"] {
        let source = if name == "argv.txt" {
            evidence.path().join("process.txt")
        } else {
            evidence.path().join(name)
        };
        std::fs::copy(source, retained.path().join(name))
            .unwrap_or_else(|error| panic!("retain diagnostics pipe {name}: {error}"));
    }
    for name in ["parent.jsonl", "editor-main.jsonl", "editor-ipc.jsonl"] {
        std::fs::copy(diagnostics.join(name), retained.path().join(name))
            .unwrap_or_else(|error| panic!("retain diagnostics role {name}: {error}"));
    }
    println!(
        "retained diagnostics pipe evidence at {}",
        retained.path().display()
    );
    remove_artifacts(evidence).unwrap();
}

#[cfg(unix)]
#[test]
fn hook_free_public_scope_csv_and_context_boundaries() {
    let evidence = artifact_dir();
    let patch = resource("turing-machine-lfo.ron");
    let csv_before = evidence.path().join("frozen-before.csv");
    let csv_after = evidence.path().join("frozen-after.csv");
    let csv_paused = evidence.path().join("paused.csv");
    let csv_paused_status = evidence.path().join("paused-status.csv");
    let csv_reset_retained = evidence.path().join("reset-retained.csv");
    let csv_reselected_empty = evidence.path().join("reselected-empty.csv");
    let csv_empty = evidence.path().join("loaded-empty.csv");
    let mut session = PtySession::spawn_with_limits(
        &[OsString::from("--patch"), OsString::from(patch.as_os_str())],
        &[],
        "hook-free public Scope lifecycle and CSV",
        LIVE_SCOPE_PTY_LIMIT,
        LIVE_SCOPE_PROCESS_LIMIT,
    );
    assert!(matches!(session.wait_prompt(), Ok(PtyWait::Predicate)));

    let initial = scope_status(&mut session);
    assert_eq!(initial.mode, "off");
    assert_eq!(initial.image, None);
    assert_eq!(initial.captured_epoch, None);
    command(
        &mut session,
        "scope freeze",
        b"requires Scope live or frozen",
    )
    .unwrap();
    command(&mut session, "scope scroll", b"usage: scope").unwrap();

    let selectors = "scope-select [(\"lfo_main\",\"bipolar_out\"),(\"clock_main\",\"pulse\"),(\"tm_main\",\"note\"),(\"tm_main\",\"note_valid\")]";
    command(&mut session, selectors, b"Scope selectors updated").unwrap();
    command(
        &mut session,
        "set lfo_main frequency_hz 1",
        b"lfo_main.frequency_hz=1",
    )
    .unwrap();
    command(&mut session, "scope", b"Scope ").unwrap();
    command(
        &mut session,
        "scope text",
        b"module=\"lfo_main\" port=\"bipolar_out\"",
    )
    .unwrap();
    command(&mut session, "watch on", b"observation watch on").unwrap();
    command(&mut session, "scope live", b"Scope live").unwrap();
    let initial_live_start = session.captured.len();
    command(&mut session, "play", b"playing from sample").unwrap();

    let live_status = wait_scope_current_sample(&mut session, 1200, Duration::from_secs(12));
    assert!(live_status.running);
    let live_sample = live_status.current_sample;
    assert!(
        live_sample >= 1200,
        "Scope run reached only sample {live_sample}"
    );
    let initial_live_wait = session.wait_for(|bytes| {
        let frames = distinct_increasing_live_scope_frames(&complete_scope_panel_frames(
            &bytes[initial_live_start..],
        ));
        frames.len() >= 2
            && frames.iter().any(|frame| {
                frame.sample >= 1200
                    && complete_scope_plot_frame(frame.text.as_bytes())
                        .ok()
                        .and_then(|plot| {
                            plot.lines()
                                .find_map(|line| line.strip_prefix("completed_samples="))
                                .and_then(|value| value.parse::<u64>().ok())
                        })
                        .is_some_and(|completed_samples| {
                            completed_samples >= 1200 && completed_samples == frame.sample
                        })
            })
    });
    assert!(
        matches!(initial_live_wait, Ok(PtyWait::Predicate)),
        "initial complete live Scope panels: {initial_live_wait:?}"
    );
    let live = visible_terminal(&session.captured[initial_live_start..]);
    for required in [
        b"scope mode=live".as_slice(),
        b"axis=".as_slice(),
        b"lfo_main.bipolar_out".as_slice(),
        b"clock_main.pulse".as_slice(),
        b"tm_main.note".as_slice(),
        b"tm_main.note_valid".as_slice(),
    ] {
        assert!(
            live.windows(required.len())
                .any(|window| window == required),
            "live Scope omitted {:?}",
            String::from_utf8_lossy(required)
        );
    }
    let initial_live_frames = distinct_increasing_live_scope_frames(&complete_scope_panel_frames(
        &session.captured[initial_live_start..],
    ));
    assert!(
        initial_live_frames.len() >= 2,
        "live Scope had fewer than two complete increasing panels: {initial_live_frames:?}"
    );
    let live_barrier_frame = initial_live_frames
        .iter()
        .find(|frame| {
            frame.sample >= 1200
                && complete_scope_plot_frame(frame.text.as_bytes())
                    .ok()
                    .and_then(|plot| {
                        plot.lines()
                            .find_map(|line| line.strip_prefix("completed_samples="))
                            .and_then(|value| value.parse::<u64>().ok())
                    })
                    .is_some_and(|completed_samples| completed_samples >= 1200 && completed_samples == frame.sample)
        })
        .unwrap_or_else(|| {
            panic!("live Scope lacked a complete frame and plot body at the 1200-sample barrier: {initial_live_frames:?}")
        });
    let live_barrier_body = complete_scope_plot_frame(live_barrier_frame.text.as_bytes())
        .expect("live Scope barrier frame has a complete plot body");
    let live_body_sample = live_barrier_body
        .lines()
        .find_map(|line| line.strip_prefix("completed_samples="))
        .and_then(|value| value.parse::<u64>().ok())
        .expect("live Scope barrier body sample");
    assert!(live_barrier_frame.sample >= 1200 && live_body_sample >= 1200);
    let frozen_start = session.captured.len();
    command(&mut session, "scope freeze", b"Scope frozen").unwrap();
    let frozen = scope_status(&mut session);
    let image = frozen.image.expect("freeze created an image");
    let captured_sample = frozen.captured_sample.expect("freeze recorded a sample");
    let frozen_baseline = (frozen.revision, image, captured_sample);
    let frozen_wait = session.wait_for(|bytes| {
        complete_scope_panel_frames(&bytes[frozen_start..])
            .iter()
            .any(|frame| {
                frame.mode == "frozen"
                    && (frame.revision, frame.image_id, frame.sample) == frozen_baseline
            })
    });
    assert!(
        matches!(frozen_wait, Ok(PtyWait::Predicate)),
        "fresh complete frozen Scope panel: {frozen_wait:?}"
    );
    let frame = complete_scope_panel_frames(&session.captured[frozen_start..])
        .into_iter()
        .find(|frame| {
            frame.mode == "frozen"
                && (frame.revision, frame.image_id, frame.sample) == frozen_baseline
        })
        .and_then(|frame| complete_scope_plot_frame(frame.text.as_bytes()).ok())
        .unwrap_or_else(|| panic!("public Scope frozen panel lacked its complete plot body"));
    let frame_sample = frame
        .lines()
        .find_map(|line| line.strip_prefix("completed_samples="))
        .and_then(|value| value.parse::<u64>().ok())
        .expect("complete Scope frame sample");
    assert!(
        frame_sample >= 1200,
        "frame preceded live sample barrier: {frame}"
    );
    let axis_start = frame
        .lines()
        .find_map(|line| line.strip_prefix("axis="))
        .and_then(|axis| axis.split_once(".."))
        .and_then(|(start, _)| start.parse::<u64>().ok())
        .expect("complete Scope frame axis");
    assert!(
        axis_start > 0,
        "Scope frame did not show a rolling axis: {frame}"
    );
    for lane in [
        "lfo_main.bipolar_out",
        "clock_main.pulse",
        "tm_main.note",
        "tm_main.note_valid",
    ] {
        assert!(
            frame.contains(lane),
            "complete Scope frame omitted {lane}: {frame}"
        );
    }
    let rows = |path: &Path| -> (String, usize) {
        let text = std::fs::read_to_string(path).unwrap();
        assert!(
            text.starts_with("sample,record,module,port,value_kind,value,status,data1,data2\n")
        );
        let count = text.lines().skip(1).count();
        (text, count)
    };
    save_scope_csv(&mut session, &csv_before).unwrap();
    let (before_text, before_rows) = rows(&csv_before);
    let progress_status =
        wait_scope_current_sample(&mut session, captured_sample + 200, Duration::from_secs(12));
    let later_sample = progress_status.current_sample;
    assert!(progress_status.running);
    assert!(
        later_sample >= captured_sample + 200,
        "running capture stalled at {later_sample}; current Scope status={progress_status:?}; artifacts={}",
        session.artifacts.path().display()
    );
    save_scope_csv(&mut session, &csv_after).unwrap();
    let (after_text, after_rows) = rows(&csv_after);
    assert!(
        after_rows > before_rows,
        "CSV did not grow during Scope freeze"
    );
    let frozen_while_running = progress_status;
    assert_eq!(frozen_while_running.image, Some(image));
    assert_eq!(frozen_while_running.captured_sample, frozen.captured_sample);
    assert!(frozen_while_running.current_sample > captured_sample);
    let frozen_refresh_start = session.captured.len();
    command(&mut session, "scope freeze", b"Scope frozen (unchanged)").unwrap();
    let repeated_freeze = scope_status(&mut session);
    assert_eq!(repeated_freeze.revision, frozen.revision);
    assert_eq!(repeated_freeze.image, Some(image));
    assert_eq!(repeated_freeze.captured_sample, frozen.captured_sample);
    assert_ne!(before_text, after_text);
    command(&mut session, "scope", b"axis=").unwrap();
    let repeated_tuple = (
        repeated_freeze.revision,
        repeated_freeze
            .image
            .expect("repeated freeze kept its image"),
        repeated_freeze
            .captured_sample
            .expect("repeated freeze kept its captured sample"),
    );
    assert_eq!(repeated_tuple, frozen_baseline);
    let refreshed_wait = session.wait_for(|bytes| {
        complete_scope_panel_frames(&bytes[frozen_refresh_start..])
            .iter()
            .any(|frame| {
                frame.mode == "frozen"
                    && (frame.revision, frame.image_id, frame.sample) == repeated_tuple
            })
    });
    assert!(
        matches!(refreshed_wait, Ok(PtyWait::Predicate)),
        "fresh repeated frozen Scope panel: {refreshed_wait:?}"
    );
    let refreshed_frozen_frame =
        complete_scope_panel_frames(&session.captured[frozen_refresh_start..])
            .into_iter()
            .find(|frame| {
                frame.mode == "frozen"
                    && (frame.revision, frame.image_id, frame.sample) == repeated_tuple
            })
            .and_then(|frame| complete_scope_plot_frame(frame.text.as_bytes()).ok())
            .unwrap_or_else(|| panic!("repeated freeze panel lacked its complete plot body"));
    assert_eq!(
        refreshed_frozen_frame, frame,
        "frozen complete image body changed while simulation and CSV advanced"
    );

    let resume_start = session.captured.len();
    command(&mut session, "scope resume", b"Scope live").unwrap();
    let resume_status = scope_status(&mut session);
    assert!(resume_status.running);
    let resumed_status = wait_scope_current_sample(
        &mut session,
        resume_status.current_sample + 400,
        Duration::from_secs(12),
    );
    assert!(resumed_status.running);
    let resumed_wait = session.wait_for(|bytes| {
        two_newer_live_scope_frames(
            &complete_scope_panel_frames(&bytes[resume_start..]),
            frozen_baseline,
        )
    });
    assert!(
        matches!(resumed_wait, Ok(PtyWait::Predicate)),
        "two post-resume live Scope panels: {resumed_wait:?}"
    );
    let resumed_frames = complete_scope_panel_frames(&session.captured[resume_start..]);
    assert!(
        two_newer_live_scope_frames(&resumed_frames, frozen_baseline),
        "resume did not transport two newer complete live panels after {frozen_baseline:?}: {resumed_frames:?}"
    );
    command(&mut session, "scope off", b"Scope off").unwrap();
    let off_start = session.captured.len();
    let off = scope_status(&mut session);
    assert_eq!(off.image, None);
    let off_sample = off.current_sample;
    let off_after =
        wait_scope_current_sample(&mut session, off_sample + 100, Duration::from_secs(8));
    assert!(off_after.running);
    let next_sample = off_after.current_sample;
    assert!(next_sample >= off_sample + 100);
    let off_window = visible_terminal(&session.captured[off_start..]);
    assert!(
        !off_window
            .windows(b"scope mode=live".len())
            .any(|window| window == b"scope mode=live")
    );
    assert!(
        !off_window
            .windows(b"scope mode=frozen".len())
            .any(|window| window == b"scope mode=frozen")
    );

    command(&mut session, "scope live", b"Scope live").unwrap();
    let pause_start = session.captured.len();
    command(&mut session, "pause", b"paused at sample").unwrap();
    let pause_output = visible_terminal(&session.captured[pause_start..]);
    let paused_sample = pause_output
        .windows(b"paused at sample ".len())
        .rposition(|window| window == b"paused at sample ")
        .and_then(|offset| {
            let start = offset + b"paused at sample ".len();
            let end = pause_output[start..]
                .iter()
                .position(|byte| !byte.is_ascii_digit())?
                + start;
            std::str::from_utf8(&pause_output[start..end])
                .ok()?
                .parse::<u64>()
                .ok()
        })
        .expect("pause result includes its sample boundary");
    command(&mut session, "scope freeze", b"Scope frozen").unwrap();
    let paused = scope_status(&mut session);
    assert_eq!(paused.current_sample, paused_sample);
    let paused_frame_start = session.captured.len();
    command(&mut session, "scope", b"axis=").unwrap();
    let paused_frame = complete_scope_plot_frame(&session.captured[paused_frame_start..])
        .unwrap_or_else(|error| panic!("paused Scope frame incomplete: {error}"));
    let midi_before = session.stdout_snapshot.lock().unwrap().bytes.len();
    save_scope_csv(&mut session, &csv_paused).unwrap();
    let (paused_before, paused_rows) = rows(&csv_paused);
    let frame_retained = paused_frame
        .lines()
        .find_map(|line| line.strip_prefix("capacity="))
        .and_then(|line| line.split_once(" retained="))
        .and_then(|(_, retained)| retained.parse::<usize>().ok())
        .expect("paused frame retained record count");
    let frame_axis_end = paused_frame
        .lines()
        .find_map(|line| line.strip_prefix("axis="))
        .and_then(|axis| axis.split_once(".."))
        .and_then(|(_, end)| end.split_whitespace().next())
        .and_then(|end| end.parse::<u64>().ok())
        .expect("paused frame maximum sample");
    let csv_samples = paused_before
        .lines()
        .skip(1)
        .map(|row| {
            row.split(',')
                .next()
                .expect("paused CSV data row has a sample column")
                .parse::<u64>()
                .expect("paused CSV data row has a numeric sample")
        })
        .collect::<Vec<_>>();
    let csv_max_sample = csv_samples
        .iter()
        .copied()
        .max()
        .expect("paused CSV contains retained records");
    assert_eq!(frame_retained, paused_rows, "frame and CSV count diverged");
    assert_eq!(
        frame_axis_end, csv_max_sample,
        "paused frame and CSV maximum sample diverged"
    );
    let pure_status_a = scope_status(&mut session);
    let pure_status_b = scope_status(&mut session);
    assert_eq!(pure_status_a, pure_status_b);
    let midi_after = session.stdout_snapshot.lock().unwrap().bytes.len();
    assert_eq!(
        midi_before, midi_after,
        "read-only Scope status changed MIDI output"
    );
    save_scope_csv(&mut session, &csv_paused_status).unwrap();
    assert_eq!(rows(&csv_paused_status).1, paused_rows);
    assert_eq!(rows(&csv_paused).0, paused_before);

    command(&mut session, "reset", b"reset at sample").unwrap();
    let stale = scope_status(&mut session);
    assert_eq!(stale.why, "reset");
    assert!(stale.captured_epoch.unwrap() < stale.current_epoch);
    assert!(
        stale.image.is_some(),
        "reset lost the prior frozen image identity"
    );
    save_scope_csv(&mut session, &csv_reset_retained).unwrap();
    let (reset_retained, reset_rows) = rows(&csv_reset_retained);
    assert!(
        reset_rows >= paused_rows,
        "reset discarded retained raw CSV rows"
    );
    assert!(
        reset_retained
            .as_bytes()
            .starts_with(paused_before.as_bytes()),
        "reset CSV did not preserve paused CSV bytes as an ordered prefix"
    );
    command(&mut session, "scope resume", b"Scope live").unwrap();
    let resume_after_reset = scope_status(&mut session);
    assert_eq!(resume_after_reset.mode, "live");
    command(
        &mut session,
        "scope-select [(\"missing_module\",\"bad\")]",
        b"Scope selection failed",
    )
    .unwrap();
    let unchanged = scope_status(&mut session);
    assert_eq!(
        unchanged, resume_after_reset,
        "failed selector changed Scope status"
    );
    command(&mut session, selectors, b"Scope selectors updated").unwrap();
    let reselected = scope_status(&mut session);
    assert_eq!(reselected.why, "select");
    assert_eq!(reselected.cut, 0);
    let prior_epoch = resume_after_reset.current_epoch;
    assert_eq!(reselected.current_epoch, prior_epoch + 1);
    let reselected_csv_header = b"sample,record,module,port,value_kind,value,status,data1,data2\n";
    save_scope_csv(&mut session, &csv_reselected_empty).unwrap();
    let (reselected_empty, reselected_rows) = rows(&csv_reselected_empty);
    assert_eq!(reselected_rows, 0, "reselection retained pre-boundary rows");
    assert_eq!(reselected_empty.as_bytes(), reselected_csv_header);
    let reselected_frame_start = session.captured.len();
    command(&mut session, "scope", b"empty capture").unwrap();
    let reselected_frame = complete_scope_plot_frame(&session.captured[reselected_frame_start..])
        .unwrap_or_else(|error| panic!("reselected empty Scope frame incomplete: {error}"));
    assert!(reselected_frame.contains("empty capture; no sample axis"));

    command(
        &mut session,
        &format!("load {}", patch.display()),
        b"loaded",
    )
    .unwrap();
    let loaded = scope_status(&mut session);
    assert_eq!(loaded.why, "load");
    assert_eq!(loaded.current_sample, 0);
    save_scope_csv(&mut session, &csv_empty).unwrap();
    assert_eq!(
        rows(&csv_empty).1,
        0,
        "new loaded lifetime should have header-only CSV"
    );
    assert_eq!(rows(&csv_empty).0.as_bytes(), reselected_csv_header);
    let loaded_frame_start = session.captured.len();
    command(&mut session, "scope", b"empty capture").unwrap();
    let loaded_frame = complete_scope_plot_frame(&session.captured[loaded_frame_start..])
        .unwrap_or_else(|error| panic!("loaded empty Scope frame incomplete: {error}"));
    assert!(loaded_frame.contains("empty capture; no sample axis"));

    session.finish();
    assert_eq!(session.finished_kind, Some("natural"));
    assert!(
        session
            .finished_status
            .as_ref()
            .is_some_and(ExitStatus::success)
    );
    assert_eq!(session.termios_restored, Some(true));
    let midi = session.stdout.as_ref().expect("joined product MIDI reader");
    assert_eq!(
        capture_completion_error("hook-free Scope MIDI", midi, true),
        None
    );
    assert!(strict_midi_trace_rows(&midi.bytes).is_some_and(|count| count > 0));
    assert!(
        midi.bytes.starts_with(b"376|90 43 41\n"),
        "first LFO MIDI row changed: {:?}",
        String::from_utf8_lossy(&midi.bytes[..midi.bytes.len().min(160)])
    );
    remove_artifacts(evidence).expect("remove public Scope lifecycle artifacts");
}

#[cfg(unix)]
#[derive(Debug, Eq, PartialEq)]
enum PromptState {
    Ready,
    Busy,
    None,
}

#[cfg(unix)]
fn prompt_state(bytes: &[u8]) -> PromptState {
    fn last(bytes: &[u8], needle: &[u8]) -> Option<usize> {
        bytes
            .windows(needle.len())
            .rposition(|window| window == needle)
    }
    let ready = last(bytes, b"[ready]> ");
    let busy = last(bytes, b"[busy; edit retained]> ");
    match (ready, busy) {
        (Some(ready), Some(busy)) if busy > ready => PromptState::Busy,
        (Some(_), Some(_)) => PromptState::Ready,
        (Some(_), None) => PromptState::Ready,
        (None, Some(_)) => PromptState::Busy,
        (None, None) => PromptState::None,
    }
}

#[cfg(unix)]
fn empty_ready_prompt_is_current(bytes: &[u8]) -> bool {
    let ready = b"[ready]> ";
    let busy = b"[busy; edit retained]> ";
    let ready_at = bytes
        .windows(ready.len())
        .rposition(|window| window == ready);
    let busy_at = bytes.windows(busy.len()).rposition(|window| window == busy);
    let Some(ready_at) = ready_at else {
        return false;
    };
    if busy_at.is_some_and(|busy_at| busy_at > ready_at) {
        return false;
    }
    bytes[ready_at + ready.len()..].starts_with(b"\x1b[?25h")
}

#[cfg(unix)]
fn response_end(captured: &[u8], start: usize, response: &[u8]) -> Option<usize> {
    if response.is_empty() {
        return None;
    }
    captured
        .get(start..)?
        .windows(response.len())
        .position(|window| window == response)
        .map(|offset| start + offset + response.len())
}

#[cfg(unix)]
fn status_response_is_followed_by_ready(bytes: &[u8]) -> bool {
    let needle = b"patch=<unloaded> sample=0 running=false";
    let Some(start) = bytes
        .windows(needle.len())
        .position(|window| window == needle)
    else {
        return false;
    };
    empty_ready_prompt_is_current(&bytes[start + needle.len()..])
}

#[cfg(unix)]
#[derive(Debug)]
enum PtyWait {
    Predicate,
    Exited(ExitStatus),
    Closed,
}

#[cfg(unix)]
fn pty_capture_until(
    master: &OwnedFd,
    child: &mut ChildGuard,
    output: &mut Vec<u8>,
    raw_path: &Path,
    predicate: impl Fn(&[u8]) -> bool,
    deadline: Instant,
) -> Result<PtyWait, String> {
    pty_capture_until_with_limit(
        master,
        child,
        output,
        raw_path,
        predicate,
        deadline,
        OUTPUT_LIMIT,
    )
}

#[cfg(unix)]
fn pty_capture_until_with_limit(
    master: &OwnedFd,
    child: &mut ChildGuard,
    output: &mut Vec<u8>,
    raw_path: &Path,
    predicate: impl Fn(&[u8]) -> bool,
    deadline: Instant,
    output_limit: u64,
) -> Result<PtyWait, String> {
    use nix::errno::Errno;
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use nix::unistd::read;

    loop {
        if predicate(output) {
            return Ok(PtyWait::Predicate);
        }
        if let Some(status) = child
            .child
            .try_wait()
            .map_err(|error| format!("poll PTY child: {error}"))?
        {
            drain_pty_after_exit_with_limit(master, output, raw_path, output_limit)?;
            return Ok(PtyWait::Exited(status));
        }
        if Instant::now() >= deadline {
            return Err("PTY operation exceeded the original case deadline".to_owned());
        }
        let mut descriptors = [PollFd::new(master.as_fd(), PollFlags::POLLIN)];
        poll(&mut descriptors, PollTimeout::from(20u16))
            .map_err(|error| format!("poll PTY master: {error}"))?;
        if descriptors[0]
            .revents()
            .is_some_and(|events| events.intersects(PollFlags::POLLIN | PollFlags::POLLHUP))
        {
            let mut bytes = [0u8; 4096];
            match read(master, &mut bytes) {
                Ok(0) => return Ok(PtyWait::Closed),
                Ok(count) => {
                    output.extend_from_slice(&bytes[..count]);
                    let mut raw = std::fs::OpenOptions::new()
                        .append(true)
                        .open(raw_path)
                        .map_err(|error| format!("open PTY raw artifact: {error}"))?;
                    raw.write_all(&bytes[..count])
                        .map_err(|error| format!("write PTY raw artifact: {error}"))?;
                    if output.len() as u64 > output_limit {
                        return Err(format!("PTY output exceeded {output_limit} bytes"));
                    }
                }
                Err(Errno::EIO) => return Ok(PtyWait::Closed),
                Err(Errno::EINTR) | Err(Errno::EAGAIN) => {}
                Err(error) => return Err(format!("read PTY master: {error}")),
            }
        }
    }
}

#[cfg(unix)]
fn drain_pty_after_exit_with_limit(
    master: &OwnedFd,
    output: &mut Vec<u8>,
    raw_path: &Path,
    output_limit: u64,
) -> Result<(), String> {
    use nix::errno::Errno;
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use nix::unistd::read;

    let deadline = Instant::now() + Duration::from_millis(100);
    for _ in 0..256 {
        if output.len() as u64 > output_limit {
            return Err(format!("PTY output exceeded {output_limit} bytes"));
        }
        let timeout_ms = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(10) as u16;
        let mut descriptors = [PollFd::new(master.as_fd(), PollFlags::POLLIN)];
        poll(&mut descriptors, PollTimeout::from(timeout_ms))
            .map_err(|error| format!("poll PTY master for final child-exit bytes: {error}"))?;
        if !descriptors[0]
            .revents()
            .is_some_and(|events| events.intersects(PollFlags::POLLIN | PollFlags::POLLHUP))
        {
            if Instant::now() >= deadline {
                return Ok(());
            }
            continue;
        }
        let mut bytes = [0u8; 4096];
        match read(master, &mut bytes) {
            Ok(0) | Err(Errno::EIO) => return Ok(()),
            Ok(count) => {
                output.extend_from_slice(&bytes[..count]);
                let mut raw = std::fs::OpenOptions::new()
                    .append(true)
                    .open(raw_path)
                    .map_err(|error| format!("open PTY raw artifact: {error}"))?;
                raw.write_all(&bytes[..count])
                    .map_err(|error| format!("write PTY raw artifact: {error}"))?;
                if output.len() as u64 > output_limit {
                    return Err(format!("PTY output exceeded {output_limit} bytes"));
                }
            }
            Err(Errno::EINTR) | Err(Errno::EAGAIN) => {
                if Instant::now() >= deadline {
                    return Ok(());
                }
            }
            Err(error) => return Err(format!("read PTY master after child exit: {error}")),
        }
        if Instant::now() >= deadline {
            return Ok(());
        }
    }
    Err("PTY final child-exit drain exceeded 256 reads".to_owned())
}

#[cfg(unix)]
fn set_harness_fd_nonblocking(fd: std::os::fd::RawFd, label: &str) -> Result<(), String> {
    // SAFETY: fcntl reads/updates flags on the caller-owned descriptor only.
    let flags = unsafe { nix::libc::fcntl(fd, nix::libc::F_GETFL) };
    if flags < 0 {
        return Err(format!("get {label} flags: {}", io::Error::last_os_error()));
    }
    if flags & nix::libc::O_NONBLOCK == 0
        // SAFETY: preserve all existing flags and add O_NONBLOCK to this harness-owned fd.
        && unsafe { nix::libc::fcntl(fd, nix::libc::F_SETFL, flags | nix::libc::O_NONBLOCK) } < 0
    {
        return Err(format!(
            "set {label} nonblocking: {}",
            io::Error::last_os_error()
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn pty_write_until(master: &OwnedFd, bytes: &[u8], deadline: Instant) -> Result<(), String> {
    set_harness_fd_nonblocking(master.as_raw_fd(), "PTY master")?;
    let mut written = 0;
    while written < bytes.len() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(format!(
                "PTY write deadline after {written} of {} bytes",
                bytes.len()
            ));
        }
        let timeout_ms = remaining.as_millis().clamp(1, 100) as i32;
        let mut descriptor = nix::libc::pollfd {
            fd: master.as_raw_fd(),
            events: nix::libc::POLLOUT,
            revents: 0,
        };
        // SAFETY: descriptor points to one live pollfd for the duration of the call.
        let ready = unsafe { nix::libc::poll(&mut descriptor, 1, timeout_ms) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(format!("poll PTY master for write: {error}"));
        }
        if ready == 0 {
            continue;
        }
        if descriptor.revents & (nix::libc::POLLERR | nix::libc::POLLHUP | nix::libc::POLLNVAL) != 0
        {
            return Err(format!(
                "PTY master stopped accepting input: revents={:#x}",
                descriptor.revents
            ));
        }
        match nix::unistd::write(master, &bytes[written..]) {
            Ok(0) => return Err("PTY master write returned zero".to_owned()),
            Ok(count) => written += count,
            Err(nix::errno::Errno::EINTR) | Err(nix::errno::Errno::EAGAIN) => {}
            Err(error) => return Err(format!("write PTY master: {error}")),
        }
    }
    Ok(())
}

#[cfg(unix)]
struct PtySession {
    artifacts: TempDir,
    master: OwnedFd,
    guard: ChildGuard,
    raw_path: PathBuf,
    input_path: PathBuf,
    captured: Vec<u8>,
    baseline: nix::sys::termios::Termios,
    stdout_reader: Option<thread::JoinHandle<()>>,
    stdout_snapshot: Arc<Mutex<Captured>>,
    output_limit: u64,
    deadline: Instant,
    metadata: String,
    finished_status: Option<ExitStatus>,
    finished_kind: Option<&'static str>,
    stdout: Option<Captured>,
    termios_restored: Option<bool>,
}

#[cfg(unix)]
impl PtySession {
    fn spawn(args: &[OsString], env: &[(&str, &str)], label: &str) -> Self {
        Self::spawn_with_output_limit(args, env, label, OUTPUT_LIMIT)
    }

    fn spawn_with_output_limit(
        args: &[OsString],
        env: &[(&str, &str)],
        label: &str,
        output_limit: u64,
    ) -> Self {
        Self::spawn_with_limits(args, env, label, output_limit, PROCESS_LIMIT)
    }

    fn spawn_with_limits(
        args: &[OsString],
        env: &[(&str, &str)],
        label: &str,
        output_limit: u64,
        process_limit: Duration,
    ) -> Self {
        use nix::pty::openpty;
        use nix::sys::termios::tcgetattr;
        use nix::unistd::Pid;
        use std::os::unix::process::CommandExt;

        let artifacts = artifact_dir();
        let raw_path = artifacts.path().join("pty.raw");
        let input_path = artifacts.path().join("pty-input.raw");
        std::fs::write(&raw_path, []).expect("create PTY raw artifact");
        std::fs::write(&input_path, []).expect("create PTY input artifact");
        let argv = std::iter::once("oxurack".to_owned())
            .chain(args.iter().map(|arg| arg.to_string_lossy().into_owned()))
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(artifacts.path().join("argv.txt"), argv).expect("write PTY argv artifact");
        let requested_size = nix::libc::winsize {
            ws_row: 100,
            ws_col: 100,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let pty = openpty(Some(&requested_size), None).expect("open 100x100 PTY");
        let baseline = tcgetattr(&pty.master).expect("read initial master Termios");
        let slave_fd = pty.slave.as_raw_fd();
        let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
        clear_inherited_test_hooks(&mut command);
        command
            .env("TERM", "xterm-256color")
            .args(args)
            .stdin(Stdio::from(
                pty.slave.try_clone().expect("clone slave stdin"),
            ))
            .stdout(Stdio::piped())
            .stderr(Stdio::from(
                pty.slave.try_clone().expect("clone slave stderr"),
            ));
        for (key, value) in env {
            command.env(key, value);
        }
        // SAFETY: set a controlling terminal for this owned child session.
        unsafe {
            command.pre_exec(move || {
                if nix::libc::setsid() == -1 {
                    return Err(io::Error::last_os_error());
                }
                if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                    return Err(io::Error::last_os_error());
                }
                if nix::libc::tcsetpgrp(slave_fd, nix::libc::getpgrp()) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command.spawn().expect("spawn oxurack on controlling PTY");
        let pid = child.id() as i32;
        let mut guard = ChildGuard {
            child,
            process_group: Some(pid),
            cleanup_group_after_exit: false,
            failure_receipt: Some(artifacts.path().join("child-panic-cleanup.txt")),
        };
        let session = nix::unistd::getsid(Some(Pid::from_raw(pid)));
        let process_group = nix::unistd::getpgid(Some(Pid::from_raw(pid)));
        let mut metadata = format!(
            "label={label}\npid={pid}\nprocess_group={pid}\nTERM=xterm-256color\ntest_hooks=removed then explicit overrides\ngeometry=100x100\npty_output_limit={output_limit}\npty_case_deadline_ms={}\nobserved_session={session:?}\nobserved_group={process_group:?}\n",
            process_limit.as_millis()
        );
        std::fs::write(artifacts.path().join("process.txt"), &metadata)
            .expect("record child ownership before assertions");
        let stdout_path = artifacts.path().join("stdout.raw");
        let stdout_snapshot = Arc::new(Mutex::new(Captured {
            bytes: Vec::new(),
            overflow: false,
            error: None,
        }));
        let stdout_reader = guard.child.stdout.take().map(|stdout| {
            let reader_snapshot = Arc::clone(&stdout_snapshot);
            thread::spawn(move || {
                read_bounded_shared(stdout, stdout_path, reader_snapshot, output_limit)
            })
        });
        metadata.push_str(&format!("initial_termios={baseline:?}\n"));
        std::fs::write(artifacts.path().join("process.txt"), &metadata)
            .expect("record PTY startup metadata");
        Self {
            artifacts,
            master: pty.master,
            guard,
            raw_path,
            input_path,
            captured: Vec::new(),
            baseline,
            stdout_reader,
            stdout_snapshot,
            output_limit,
            deadline: Instant::now() + process_limit,
            metadata,
            finished_status: None,
            finished_kind: None,
            stdout: None,
            termios_restored: None,
        }
    }

    fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        record_pty_input(&self.input_path, bytes)
            .map_err(|error| format!("record PTY input: {error}"))?;
        pty_write_until(&self.master, bytes, self.deadline)
    }

    fn wait_for(&mut self, predicate: impl Fn(&[u8]) -> bool) -> Result<PtyWait, String> {
        pty_capture_until_with_limit(
            &self.master,
            &mut self.guard,
            &mut self.captured,
            &self.raw_path,
            predicate,
            self.deadline,
            self.output_limit,
        )
    }

    fn wait_prompt(&mut self) -> Result<PtyWait, String> {
        let start = self.captured.len();
        match self.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[start..]))? {
            PtyWait::Predicate => Ok(PtyWait::Predicate),
            other => Err(format!(
                "PTY closed or child exited before Ready: {other:?}"
            )),
        }
    }

    fn pump_for(&mut self, duration: Duration) -> Result<PtyWait, String> {
        pty_capture_until_with_limit(
            &self.master,
            &mut self.guard,
            &mut self.captured,
            &self.raw_path,
            |_| false,
            Instant::now() + duration,
            self.output_limit,
        )
    }

    fn finish(&mut self) {
        self.finish_inner(true, 0);
    }

    fn finish_without_quit(&mut self) {
        self.finish_inner(false, 0);
    }

    fn finish_without_quit_expect_exit_code(&mut self, code: i32) {
        self.finish_inner(false, code);
    }

    fn finish_inner(&mut self, send_quit: bool, expected_exit_code: i32) {
        let mut quit_skipped_after_exit = None;
        let mut primary_error = None;
        let quit = if send_quit {
            match self.guard.child.try_wait() {
                Ok(Some(status)) => {
                    quit_skipped_after_exit = Some(status);
                    Ok(())
                }
                Ok(None) => self.send(b"quit\r"),
                Err(error) => {
                    let message = format!("query child before quit: {error}");
                    primary_error = Some(message.clone());
                    Err(message)
                }
            }
        } else {
            Ok(())
        };
        if primary_error.is_none() {
            primary_error = quit.as_ref().err().map(ToString::to_string);
        }
        let exit_wait = if quit.is_ok() {
            self.wait_for(|_| false)
        } else {
            Err("quit input not written".to_owned())
        };
        if let Err(error) = &exit_wait {
            primary_error.get_or_insert_with(|| format!("PTY exit capture: {error}"));
        }
        let mut status = match &exit_wait {
            Ok(PtyWait::Exited(status)) => Some(*status),
            Ok(PtyWait::Closed) | Ok(PtyWait::Predicate) | Err(_) => {
                match self.guard.wait_until(self.deadline) {
                    Ok(status) => status,
                    Err(error) => {
                        primary_error.get_or_insert_with(|| format!("child try_wait: {error}"));
                        None
                    }
                }
            }
        };
        let mut forced_rescue = false;
        let mut kind = if status.is_some() {
            "natural"
        } else {
            forced_rescue = true;
            self.guard.signal_owned_group();
            status = match self.guard.wait_until(Instant::now() + CLEANUP_LIMIT) {
                Ok(status) => status,
                Err(error) => {
                    primary_error.get_or_insert_with(|| format!("cleanup child try_wait: {error}"));
                    None
                }
            };
            "forced"
        };
        if status.is_none() {
            kind = "unreaped_after_forced_cleanup";
        }
        let after = nix::sys::termios::tcgetattr(&self.master);
        let restored = after.as_ref().ok().map(|termios| *termios == self.baseline);
        let mut stdout_reader = self.stdout_reader.take();
        let mut reader_cleanup_signal = "not-needed";
        let mut reader_cleanup_forced = false;
        let first_join_deadline = Instant::now() + CLEANUP_LIMIT;
        while stdout_reader
            .as_ref()
            .is_some_and(|reader| !reader.is_finished())
            && Instant::now() < first_join_deadline
        {
            thread::sleep(Duration::from_millis(5));
        }
        if stdout_reader
            .as_ref()
            .is_some_and(|reader| !reader.is_finished())
        {
            reader_cleanup_forced = true;
            forced_rescue = true;
            reader_cleanup_signal = "SIGKILL exact owned process group";
            self.guard.signal_owned_group();
            if status.is_none() {
                status = match self.guard.wait_until(Instant::now() + CLEANUP_LIMIT) {
                    Ok(status) => status,
                    Err(error) => {
                        primary_error.get_or_insert_with(|| {
                            format!("reader cleanup child try_wait: {error}")
                        });
                        None
                    }
                };
            }
            let final_join_deadline = Instant::now() + CLEANUP_LIMIT;
            while stdout_reader
                .as_ref()
                .is_some_and(|reader| !reader.is_finished())
                && Instant::now() < final_join_deadline
            {
                thread::sleep(Duration::from_millis(5));
            }
        }
        let stdout_join = stdout_reader.take().map(|reader| {
            if reader.is_finished() {
                reader.join().is_ok()
            } else {
                false
            }
        });
        let mut stdout = match try_snapshot_capture(&self.stdout_snapshot) {
            Ok(captured) => Some(captured),
            Err(error) => {
                primary_error.get_or_insert(error);
                None
            }
        };
        if (stdout_join == Some(false) || reader_cleanup_forced)
            && let Some(capture) = stdout.as_mut()
        {
            capture.error.get_or_insert_with(|| {
                if reader_cleanup_forced {
                    "harness had to kill the owned process group to finish the stdout reader"
                        .to_owned()
                } else {
                    "stdout reader did not complete within the bounded cleanup deadline".to_owned()
                }
            });
        }
        let owned_group_after_reader_cleanup =
            self.guard.process_group.map(owned_process_group_exists);
        self.metadata.push_str(&format!(
            "exit_wait={exit_wait:?}\nquit_requested={send_quit}\nquit_skipped_after_exit={quit_skipped_after_exit:?}\nquit={quit:?}\nexpected_exit_code={expected_exit_code}\nprimary_completion_error={primary_error:?}\nforced_rescue={forced_rescue}\nexit_kind={kind}\nexit_status={status:?}\nafter_termios={after:?}\ntermios_restored={restored:?}\nstdout_reader_joined={stdout_join:?}\nstdout_reader_cleanup_forced={reader_cleanup_forced}\nstdout_reader_cleanup_signal={reader_cleanup_signal}\nowned_group_after_reader_cleanup={owned_group_after_reader_cleanup:?}\nstdout={stdout:?}\n"
        ));
        std::fs::write(self.artifacts.path().join("process.txt"), &self.metadata)
            .expect("record PTY completion before assertions");
        self.finished_status = status;
        self.finished_kind = Some(if reader_cleanup_forced {
            "forced_reader_cleanup"
        } else {
            kind
        });
        self.stdout = stdout;
        self.termios_restored = restored;
        assert!(
            completion_error(&CompletionFacts {
                status_observed: status.is_some(),
                expected_exit: status
                    .is_some_and(|status| status.code() == Some(expected_exit_code)),
                primary_error,
                capture: self.stdout.clone(),
                reader_joined: stdout_join == Some(true),
                forced_rescue,
            })
            .is_none(),
            "PTY completion policy rejected finalization; leader_status={status:?}; reader_cleanup_forced={reader_cleanup_forced}; group_probe={owned_group_after_reader_cleanup:?}; artifacts={}",
            self.artifacts.path().display()
        );
    }

    fn cleanup(self) -> io::Result<()> {
        std::fs::remove_dir_all(self.artifacts.path())
    }
}

#[cfg(unix)]
impl Drop for PtySession {
    fn drop(&mut self) {
        if !thread::panicking() || self.finished_status.is_some() {
            return;
        }
        let before_cleanup = self.guard.child.try_wait();
        let mut status = before_cleanup.as_ref().ok().and_then(|status| *status);
        let mut wait_error = before_cleanup.as_ref().err().map(ToString::to_string);
        let outcome = if status.is_some() {
            "already_exited"
        } else {
            self.guard.signal_owned_group();
            status = match self.guard.wait_until(Instant::now() + CLEANUP_LIMIT) {
                Ok(status) => status,
                Err(error) => {
                    wait_error = Some(error.to_string());
                    None
                }
            };
            if status.is_some() {
                "forced_and_reaped"
            } else {
                "forced_unreaped"
            }
        };
        let join_deadline = Instant::now() + CLEANUP_LIMIT;
        let mut reader_joined = None;
        if let Some(reader) = self.stdout_reader.take() {
            while !reader.is_finished() && Instant::now() < join_deadline {
                thread::sleep(Duration::from_millis(5));
            }
            if reader.is_finished() {
                reader_joined = Some(reader.join().is_ok());
            } else {
                reader_joined = Some(false);
            }
        }
        let after_termios = nix::sys::termios::tcgetattr(&self.master);
        let capture = try_snapshot_capture(&self.stdout_snapshot);
        let receipt = format!(
            "panic_unwind=true\npre_cleanup_child_status={before_cleanup:?}\nwait_error={wait_error:?}\ncleanup_outcome={outcome}\nfinal_child_status={status:?}\nowned_process_group={:?}\npty_bytes_captured={}\nafter_termios={after_termios:?}\nstdout_reader_joined={reader_joined:?}\nstdout_capture_snapshot={capture:?}\n",
            self.guard.process_group,
            self.captured.len(),
        );
        self.metadata.push_str(&receipt);
        let _ = std::fs::write(self.artifacts.path().join("process.txt"), &self.metadata);
        let _ = std::fs::write(self.artifacts.path().join("panic-cleanup.txt"), receipt);
    }
}

#[cfg(unix)]
fn scoped_child_processes(
    parent_pid: u32,
) -> Result<(std::process::Output, std::process::Output, Vec<ProcessRow>), String> {
    let mut pgrep = assert_cmd::Command::new("pgrep");
    pgrep
        .args(["-P", &parent_pid.to_string()])
        .timeout(Duration::from_secs(2));
    let children = pgrep
        .output()
        .map_err(|error| format!("spawn or wait for pgrep -P {parent_pid}: {error}"))?;
    eprintln!(
        "process query pgrep -P {parent_pid}: status={:?}, stdout={:?}, stderr={:?}",
        children.status,
        String::from_utf8_lossy(&children.stdout),
        String::from_utf8_lossy(&children.stderr)
    );
    let child_pids = if children.status.success() {
        if !children.stderr.is_empty() {
            return Err(format!("pgrep wrote stderr: {:?}", children.stderr));
        }
        decode_pgrep_rows(&children.stdout)?
    } else if children.status.code() == Some(1)
        && children.stdout.is_empty()
        && children.stderr.is_empty()
    {
        Vec::new()
    } else {
        return Err(format!(
            "pgrep -P {parent_pid} failed: status={:?}, stdout={:?}, stderr={:?}",
            children.status,
            String::from_utf8_lossy(&children.stdout),
            String::from_utf8_lossy(&children.stderr)
        ));
    };
    let mut expected_pids = child_pids;
    expected_pids.push(parent_pid);
    let pid_list = expected_pids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let mut ps = assert_cmd::Command::new("ps");
    ps.args(["-p", &pid_list, "-o", "pid=,ppid=,command="])
        .timeout(Duration::from_secs(2));
    let processes = ps
        .output()
        .map_err(|error| format!("spawn or wait for exact ps rows {pid_list}: {error}"))?;
    eprintln!(
        "process query ps -p {pid_list}: status={:?}, stdout={:?}, stderr={:?}",
        processes.status,
        String::from_utf8_lossy(&processes.stdout),
        String::from_utf8_lossy(&processes.stderr)
    );
    if !processes.status.success() || !processes.stderr.is_empty() {
        return Err(format!(
            "ps -p {pid_list} failed: status={:?}, stdout={:?}, stderr={:?}",
            processes.status,
            String::from_utf8_lossy(&processes.stdout),
            String::from_utf8_lossy(&processes.stderr)
        ));
    }
    let rows = parse_process_rows(&processes.stdout, &expected_pids, parent_pid)?;
    let workers = rows
        .into_iter()
        .filter(|row| row.pid != parent_pid)
        .collect();
    Ok((children, processes, workers))
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProcessRow {
    pid: u32,
    ppid: u32,
    command: String,
}

fn decode_pgrep_rows(bytes: &[u8]) -> Result<Vec<u32>, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| format!("pgrep output is not UTF-8: {error}"))?;
    let mut pids = Vec::new();
    for line in text.lines() {
        let pid = line
            .trim()
            .parse::<u32>()
            .map_err(|error| format!("invalid pgrep PID row {line:?}: {error}"))?;
        if pid == 0 || i32::try_from(pid).is_err() || pids.contains(&pid) {
            return Err(format!("invalid or duplicate pgrep PID {pid}"));
        }
        pids.push(pid);
    }
    if pids.is_empty() {
        return Err("successful pgrep returned no PID rows".to_owned());
    }
    Ok(pids)
}

fn parse_process_rows(
    bytes: &[u8],
    expected_pids: &[u32],
    parent_pid: u32,
) -> Result<Vec<ProcessRow>, String> {
    let text =
        std::str::from_utf8(bytes).map_err(|error| format!("ps output is not UTF-8: {error}"))?;
    let mut rows = Vec::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let pid = fields
            .next()
            .ok_or_else(|| format!("ps row has no PID: {line:?}"))?
            .parse::<u32>()
            .map_err(|error| format!("invalid ps PID in {line:?}: {error}"))?;
        let ppid = fields
            .next()
            .ok_or_else(|| format!("ps row has no PPID: {line:?}"))?
            .parse::<u32>()
            .map_err(|error| format!("invalid ps PPID in {line:?}: {error}"))?;
        let command = fields.collect::<Vec<_>>().join(" ");
        if pid == 0 || i32::try_from(pid).is_err() || command.is_empty() {
            return Err(format!("invalid ps identity or empty command in {line:?}"));
        }
        if pid != parent_pid && ppid != parent_pid {
            return Err(format!(
                "ps row {pid}/{ppid} is outside parent {parent_pid}"
            ));
        }
        if rows.iter().any(|row: &ProcessRow| row.pid == pid) {
            return Err(format!("duplicate ps PID {pid}"));
        }
        rows.push(ProcessRow { pid, ppid, command });
    }
    let mut actual = rows.iter().map(|row| row.pid).collect::<Vec<_>>();
    actual.sort_unstable();
    let mut expected = expected_pids.to_vec();
    expected.sort_unstable();
    if actual != expected {
        return Err(format!(
            "ps PID set differs: actual={actual:?}, expected={expected:?}"
        ));
    }
    Ok(rows)
}

fn user_config_with_history(path: &Path, capacity: usize) -> String {
    format!(
        "(history:(capacity:{capacity},file:Some({:?})),formatter:(acronyms:{{}},separators:['_','-']))",
        path.to_string_lossy()
    )
}

#[cfg(unix)]
#[test]
fn file_backed_tty_history_sync_failure_restores_termios() {
    let artifacts = artifact_dir();
    let sync_history = artifacts.path().join("history-sync.txt");
    let sync_config = artifacts.path().join("history-sync.ron");
    std::fs::write(&sync_config, user_config_with_history(&sync_history, 3)).unwrap();
    let sync_args = [
        OsString::from("--config"),
        OsString::from(sync_config.as_os_str()),
    ];
    let mut syncing = PtySession::spawn(&sync_args, &[], "history file sync failure");
    let ready = syncing.wait_prompt();
    let ready_observed = matches!(&ready, Ok(PtyWait::Predicate));
    let start = syncing.captured.len();
    let status_write = syncing.send(b"status\r");
    let status_wait = if status_write.is_ok() {
        syncing.wait_for(|bytes| status_response_is_followed_by_ready(&bytes[start..]))
    } else {
        Err("sync-failure status was not written".to_owned())
    };
    std::fs::remove_file(&sync_history).unwrap();
    std::fs::create_dir(&sync_history).unwrap();
    std::fs::write(sync_history.join("preserved"), b"keep").unwrap();
    let eof = syncing.send(b"\x04");
    syncing.finish_without_quit_expect_exit_code(1);
    let sync_status = syncing.finished_status;
    let sync_capture = syncing.captured.clone();
    let sync_termios = syncing.termios_restored;
    let sync_text = String::from_utf8_lossy(&sync_capture);
    let status_ready_observed = matches!(&status_wait, Ok(PtyWait::Predicate));
    assert!(
        ready_observed && status_ready_observed && status_write.is_ok() && eof.is_ok(),
        "history sync setup: ready={ready:?}, status={status_wait:?}, write={status_write:?}, eof={eof:?}"
    );
    assert!(
        sync_status.is_some_and(|status| !status.success()),
        "history sync failure status: {sync_status:?}"
    );
    assert!(
        sync_text.contains("persistent editor history sync failed"),
        "{sync_text}"
    );
    assert!(
        sync_text.contains(sync_history.to_string_lossy().as_ref()),
        "{sync_text}"
    );
    assert_eq!(
        sync_termios,
        Some(true),
        "sync-failure Termios; {sync_text}"
    );
    assert_eq!(
        std::fs::read(sync_history.join("preserved")).unwrap(),
        b"keep"
    );
    syncing.cleanup().unwrap();
}

#[cfg(unix)]
#[test]
fn public_controller_mapping_watch_and_partial_line_are_correlated() {
    let patch = resource("turing-machine-lfo.ron");
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/rack-live-controller.ron");
    let args = [
        OsString::from("--patch"),
        OsString::from(patch.as_os_str()),
        OsString::from("--config"),
        OsString::from(config.as_os_str()),
    ];
    let mut session = PtySession::spawn_with_output_limit(
        &args,
        &[("OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE", "300")],
        "public mapped-controller change across held TTY input",
        LIVE_SCOPE_PTY_LIMIT,
    );
    let ready = session.wait_prompt();
    let selectors = "scope-select [(\"lfo_main\",\"bipolar_out\"),(\"clock_main\",\"pulse\"),(\"tm_main\",\"note\"),(\"tm_main\",\"note_valid\")]";
    let setup = (|| {
        command(&mut session, selectors, b"Scope selectors updated")?;
        command(
            &mut session,
            "set lfo_main frequency_hz 1",
            b"lfo_main.frequency_hz=1",
        )?;
        command(&mut session, "watch on", b"observation watch on")?;
        command(&mut session, "scope live", b"Scope live")?;
        command(&mut session, "play", b"playing from sample")?;
        Ok::<_, String>(())
    })();
    let baseline = if setup.is_ok() {
        Some(wait_scope_current_sample(
            &mut session,
            150,
            Duration::from_secs(8),
        ))
    } else {
        None
    };
    let baseline_panel = if setup.is_ok() {
        complete_scope_panel_frames(&session.captured)
            .into_iter()
            .rfind(|frame| frame.mode == "live" && frame.sample >= 150)
    } else {
        None
    };
    let baseline_identity = baseline_panel
        .as_ref()
        .map(|frame| (frame.revision, frame.image_id, frame.sample));
    let baseline_sample = baseline.as_ref().map(|status| status.current_sample);
    let partial_start = session.captured.len();
    let partial = if baseline.is_some() && baseline_panel.is_some() {
        session.send(b"sta")
    } else {
        Err(
            "held partial input withheld because setup or a complete baseline panel failed"
                .to_owned(),
        )
    };
    let event = if partial.is_ok() {
        session.wait_for(|bytes| {
            let fresh = &bytes[partial_start..];
            fresh
                .windows(b"sample=300".len())
                .any(|w| w == b"sample=300")
                && fresh
                    .windows(b"change=Core(ParameterChanged".len())
                    .any(|w| w == b"change=Core(ParameterChanged")
        })
    } else {
        Err("sample-300 wait withheld because partial input failed".to_owned())
    };
    let partial_retained = if event.is_ok() {
        session.wait_for(|bytes| {
            bytes[partial_start..]
                .windows(b"> sta".len())
                .any(|w| w == b"> sta")
        })
    } else {
        Err("partial prompt check withheld because mapped event was absent".to_owned())
    };

    let scope_frames_after_redraw = std::cell::RefCell::new(Vec::new());
    let frame_pair = if partial_retained.is_ok() {
        session.wait_for(|bytes| {
            *scope_frames_after_redraw.borrow_mut() =
                complete_scope_panel_frames(&bytes[partial_start..]);
            let Some((revision, image_id, sample)) = baseline_identity else {
                return false;
            };
            let newer = distinct_increasing_live_scope_frames(&scope_frames_after_redraw.borrow())
                .into_iter()
                .filter(|frame| {
                    frame.revision > revision && frame.image_id > image_id && frame.sample > sample
                })
                .collect::<Vec<_>>();
            newer.len() >= 2 && newer.last().is_some_and(|frame| frame.sample >= 420)
        })
    } else {
        Err("complete-image pair wait withheld because partial input did not repaint".to_owned())
    };
    let scope_frames_after_redraw = scope_frames_after_redraw.into_inner();
    let baseline_id = baseline_identity.unwrap_or_default();
    let increasing_frames = distinct_increasing_live_scope_frames(&scope_frames_after_redraw);
    let qualifying_frames = increasing_frames
        .iter()
        .filter(|frame| {
            frame.revision > baseline_id.0
                && frame.image_id > baseline_id.1
                && frame.sample > baseline_id.2
        })
        .cloned()
        .collect::<Vec<_>>();
    let pair_ok = two_newer_live_scope_frames(&scope_frames_after_redraw, baseline_id)
        && qualifying_frames.len() >= 2
        && qualifying_frames
            .last()
            .is_some_and(|frame| frame.sample >= 420);
    let one_newer = qualifying_frames.first().cloned();
    let baseline_plus_one_rejected =
        baseline_panel
            .as_ref()
            .zip(one_newer.as_ref())
            .is_some_and(|(baseline_frame, one)| {
                !two_newer_live_scope_frames(&[baseline_frame.clone(), one.clone()], baseline_id)
            });
    let duplicate_rejected = one_newer
        .as_ref()
        .is_some_and(|one| !two_newer_live_scope_frames(&[one.clone(), one.clone()], baseline_id));
    session.metadata.push_str(&format!(
        "scope_baseline_panel={baseline_panel:?}\nscope_frames_after_redraw={:?}\nscope_qualifying_frames={:?}\nscope_frame_pair={frame_pair:?}\nscope_pair_ok={pair_ok}\nbaseline_plus_one_rejected={baseline_plus_one_rejected}\nduplicate_frame_rejected={duplicate_rejected}\n",
        increasing_frames
            .iter()
            .map(|frame| (frame.revision, frame.image_id, frame.sample))
            .collect::<Vec<_>>(),
        qualifying_frames
            .iter()
            .map(|frame| (frame.revision, frame.image_id, frame.sample))
            .collect::<Vec<_>>()
    ));

    let completion_start = session.captured.len();
    let complete = if partial_retained.is_ok() {
        session.send(b"tus\r")
    } else {
        Err("partial command completion withheld because its retained prompt was absent".to_owned())
    };
    let status_reply = if complete.is_ok() {
        session.wait_for(|bytes| {
            bytes[completion_start..]
                .windows(b"patch=".len())
                .any(|w| w == b"patch=")
        })
    } else {
        Err("status reply wait withheld because completion input failed".to_owned())
    };
    let status_response_observed = matches!(&status_reply, Ok(PtyWait::Predicate));
    let status_end = response_end(&session.captured, completion_start, b"patch=");
    let prompt = if status_response_observed {
        let status_end = status_end.expect("observed status response marker");
        if empty_ready_prompt_is_current(&session.captured[status_end..]) {
            Ok(PtyWait::Predicate)
        } else {
            session.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[status_end..]))
        }
    } else {
        Err("fresh prompt wait withheld because status reply was absent".to_owned())
    };
    let prompt_observed = matches!(&prompt, Ok(PtyWait::Predicate));
    let controller_start = session.captured.len();
    let controller = if prompt_observed {
        command(
            &mut session,
            "controller status",
            b"accepted=1 applied=1 ignored=1",
        )
    } else {
        Err("controller status withheld because status did not return Ready".to_owned())
    };
    let get = if controller.is_ok() {
        command(
            &mut session,
            "get tm_main inversion_probability",
            b"tm_main.inversion_probability=1",
        )
    } else {
        Err("mapped parameter getter withheld because controller status failed".to_owned())
    };

    // Preserve the old public Tab-completion/freeze composition. This controller
    // case uses CC-at-300; the separate diagnostics case owns SET-at-0.5.
    let tab_start = session.captured.len();
    let tab_input = session.send(b"scope fr\t");
    let freeze_menu = if tab_input.is_ok() {
        session.wait_for(|bytes| {
            bytes[tab_start..]
                .windows(b"FREEZE".len())
                .any(|window| window == b"FREEZE")
        })
    } else {
        Err("Tab completion menu wait withheld because raw input failed".to_owned())
    };
    let accept_completion = if matches!(&freeze_menu, Ok(PtyWait::Predicate)) {
        session.send(b"\r")
    } else {
        Err(format!(
            "Tab completion menu was not observed: {freeze_menu:?}"
        ))
    };
    let completed_buffer = if accept_completion.is_ok() {
        session.wait_for(|bytes| {
            visible_terminal(&bytes[tab_start..])
                .windows(b"scope freeze".len())
                .any(|window| window == b"scope freeze")
        })
    } else {
        Err("completed-buffer wait withheld because Tab acceptance failed".to_owned())
    };
    let submit_freeze = if matches!(&completed_buffer, Ok(PtyWait::Predicate)) {
        session.send(b"\r")
    } else {
        Err(format!(
            "full-buffer freeze command was not observed: {completed_buffer:?}"
        ))
    };
    let freeze_reply = if submit_freeze.is_ok() {
        session.wait_for(|bytes| {
            bytes[tab_start..]
                .windows(b"Scope frozen".len())
                .any(|window| window == b"Scope frozen")
        })
    } else {
        Err("freeze response wait withheld because Enter submission failed".to_owned())
    };
    let freeze_response_observed = matches!(&freeze_reply, Ok(PtyWait::Predicate));
    let freeze_end = response_end(&session.captured, tab_start, b"Scope frozen");
    let freeze_ready = if freeze_response_observed {
        let freeze_end = freeze_end.expect("observed Tab freeze response marker");
        if empty_ready_prompt_is_current(&session.captured[freeze_end..]) {
            Ok(PtyWait::Predicate)
        } else {
            session.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[freeze_end..]))
        }
    } else {
        Err(format!(
            "Ready wait withheld because freeze reply was absent: {freeze_reply:?}"
        ))
    };
    let frozen_tab_status = if matches!(&freeze_ready, Ok(PtyWait::Predicate)) {
        Some(scope_status(&mut session))
    } else {
        None
    };
    let frozen_identity = frozen_tab_status
        .as_ref()
        .and_then(|status| Some((status.revision, status.image?, status.captured_sample?)));
    let frozen_tab_frame_wait = if frozen_identity.is_some() {
        session.wait_for(|bytes| {
            complete_scope_panel_frames(&bytes[tab_start..])
                .iter()
                .any(|frame| {
                    let Some((revision, image_id, sample)) = frozen_identity else {
                        return false;
                    };
                    frame.mode == "frozen"
                        && (frame.revision, frame.image_id, frame.sample)
                            == (revision, image_id, sample)
                        && frame.sample >= 420
                        && complete_scope_plot_frame(frame.text.as_bytes())
                            .ok()
                            .and_then(|plot| {
                                plot.lines()
                                    .find_map(|line| line.strip_prefix("completed_samples="))
                                    .and_then(|value| value.parse::<u64>().ok())
                            })
                            .is_some_and(|completed_samples| {
                                completed_samples >= 420 && completed_samples == frame.sample
                            })
                })
        })
    } else {
        Err("frozen frame wait withheld because typed frozen status was absent".to_owned())
    };
    let frozen_tab_frame = complete_scope_panel_frames(&session.captured[tab_start..])
        .into_iter()
        .find(|frame| {
            let Some((revision, image_id, sample)) = frozen_identity else {
                return false;
            };
            frame.mode == "frozen"
                && (frame.revision, frame.image_id, frame.sample) == (revision, image_id, sample)
                && frame.sample >= 420
        });
    let frozen_tab_body = frozen_tab_frame
        .as_ref()
        .and_then(|frame| complete_scope_plot_frame(frame.text.as_bytes()).ok());
    let frozen_tab_body_sample = frozen_tab_body.as_ref().and_then(|plot| {
        plot.lines()
            .find_map(|line| line.strip_prefix("completed_samples="))
            .and_then(|value| value.parse::<u64>().ok())
    });
    let tab_freeze_assertions = matches!(&freeze_menu, Ok(PtyWait::Predicate))
        && matches!(&completed_buffer, Ok(PtyWait::Predicate))
        && matches!(&freeze_reply, Ok(PtyWait::Predicate))
        && matches!(&freeze_ready, Ok(PtyWait::Predicate))
        && frozen_tab_status.as_ref().is_some_and(|status| {
            status.mode == "frozen"
                && status.image.is_some()
                && status.captured_sample.is_some_and(|sample| sample >= 420)
        })
        && matches!(&frozen_tab_frame_wait, Ok(PtyWait::Predicate))
        && frozen_tab_frame
            .as_ref()
            .zip(frozen_tab_body_sample)
            .is_some_and(|(frame, sample)| sample >= 420 && sample == frame.sample);
    session.metadata.push_str(&format!(
        "tab_start={tab_start}\ntab_input={tab_input:?}\nfreeze_menu={freeze_menu:?}\naccept_completion={accept_completion:?}\ncompleted_buffer={completed_buffer:?}\nsubmit_freeze={submit_freeze:?}\nfreeze_reply={freeze_reply:?}\nfreeze_ready={freeze_ready:?}\nfrozen_tab_status={frozen_tab_status:?}\nfrozen_tab_frame_wait={frozen_tab_frame_wait:?}\nfrozen_tab_frame={frozen_tab_frame:?}\nfrozen_tab_body_sample={frozen_tab_body_sample:?}\n"
    ));
    command(&mut session, "scope resume", b"Scope live").unwrap();
    command(&mut session, "scope off", b"Scope off").unwrap();
    let off_status = scope_status(&mut session);
    let terminal_before_quit = visible_terminal(&session.captured);
    let terminal_before_quit = String::from_utf8_lossy(&terminal_before_quit);
    let changed_lines = terminal_before_quit
        .lines()
        .filter(|line| line.contains("ParameterChanged"))
        .collect::<Vec<_>>();
    let controller_lines = terminal_before_quit
        .lines()
        .filter(|line| line.contains("oxurack: controller "))
        .collect::<Vec<_>>();
    session.finish();
    assert!(
        ready.is_ok() && setup.is_ok(),
        "controller setup: ready={ready:?}, setup={setup:?}; {}\n{}",
        session.metadata,
        String::from_utf8_lossy(&session.captured)
    );
    assert!(
        baseline_sample.is_some_and(|sample| sample >= 150),
        "baseline did not cross sample150: {baseline_sample:?}"
    );
    assert!(
        partial.is_ok() && event.is_ok() && partial_retained.is_ok(),
        "mapped watch did not arrive while input stayed partial: partial={partial:?}, event={event:?}, retained={partial_retained:?}; {}\n{}",
        session.metadata,
        String::from_utf8_lossy(&session.captured)
    );
    assert!(
        baseline_panel
            .as_ref()
            .is_some_and(|frame| frame.sample >= 150),
        "controller baseline lacked a complete live Scope panel: {baseline_panel:?}; {}",
        session.metadata
    );
    assert!(
        frame_pair.is_ok() && pair_ok && baseline_plus_one_rejected && duplicate_rejected,
        "held input lacked two distinct complete post-baseline live Scope frames, or pair controls were not discriminating: pair={frame_pair:?}, baseline={baseline_panel:?}, frames={:?}, qualifying={:?}, baseline_plus_one_rejected={baseline_plus_one_rejected}, duplicate_rejected={duplicate_rejected}; {}",
        increasing_frames
            .iter()
            .map(|frame| (frame.revision, frame.image_id, frame.sample))
            .collect::<Vec<_>>(),
        qualifying_frames
            .iter()
            .map(|frame| (frame.revision, frame.image_id, frame.sample))
            .collect::<Vec<_>>(),
        session.metadata
    );
    assert!(
        complete.is_ok() && status_response_observed && prompt_observed,
        "edited status command did not complete through Ready: complete={complete:?}, reply={status_reply:?}, prompt={prompt:?}; {}\n{}",
        session.metadata,
        String::from_utf8_lossy(&session.captured)
    );
    assert!(
        controller.is_ok() && get.is_ok(),
        "controller state/getter: controller={controller:?}, getter={get:?}; {}\n{}",
        session.metadata,
        String::from_utf8_lossy(&session.captured)
    );
    assert!(
        tab_freeze_assertions,
        "actual Tab completion did not produce a fresh matching frozen frame/body at sample420: menu={freeze_menu:?}, accepted={accept_completion:?}, full_buffer={completed_buffer:?}, submitted={submit_freeze:?}, reply={freeze_reply:?}, ready={freeze_ready:?}, status={frozen_tab_status:?}, frame_wait={frozen_tab_frame_wait:?}, frame={frozen_tab_frame:?}, body_sample={frozen_tab_body_sample:?}; {}\n{}",
        session.metadata,
        String::from_utf8_lossy(&session.captured)
    );
    assert_eq!(off_status.mode, "off", "Tab freeze resume/off sequence");
    assert_eq!(
        changed_lines.len(),
        1,
        "expected one mapped ParameterChanged line: {changed_lines:?}\n{}",
        String::from_utf8_lossy(&session.captured)
    );
    let change = changed_lines[0];
    for required in [
        "sample=300 source=Command",
        "module: \"tm_main\"",
        "ParameterName(\"inversion_probability\")",
        "previous: Some(Float(0.25))",
        "new: Float(1.0)",
    ] {
        assert!(
            change.contains(required),
            "ParameterChanged line omitted {required:?}: {change}"
        );
    }
    assert_eq!(
        controller_lines.len(),
        1,
        "expected one controller status line: {controller_lines:?}"
    );
    for required in [
        "input=debug fixture",
        "last_cc=(channel=3,cc=74,value=17)",
        "accepted=1 applied=1 ignored=1 rejected=0 retired=0 overflow=false last_rejection=none",
    ] {
        assert!(
            controller_lines[0].contains(required),
            "controller status omitted {required:?}: {}",
            controller_lines[0]
        );
    }
    assert_eq!(session.finished_kind, Some("natural"));
    assert!(
        session
            .finished_status
            .as_ref()
            .is_some_and(ExitStatus::success),
        "controller case exit: {:?}; {}",
        session.finished_status,
        session.metadata
    );
    assert_eq!(
        session.termios_restored,
        Some(true),
        "controller case Termios: {}",
        session.metadata
    );
    let midi = session
        .stdout
        .as_ref()
        .expect("joined controller-case MIDI reader");
    assert_eq!(
        capture_completion_error("controller MIDI", midi, true),
        None
    );
    assert!(
        midi.bytes.is_empty() || strict_midi_trace_rows(&midi.bytes).is_some(),
        "MIDI bytes were not strict ASCII: {:?}",
        midi.bytes
    );
    assert!(
        visible_terminal(&session.captured[controller_start..])
            .windows(b"last_cc=(channel=3,cc=74,value=17)".len())
            .any(|w| w == b"last_cc=(channel=3,cc=74,value=17)")
    );
    let retained = artifact_dir();
    for name in [
        "argv.txt",
        "process.txt",
        "pty.raw",
        "pty-input.raw",
        "stdout.raw",
    ] {
        let source = session.artifacts.path().join(name);
        if source.is_file() {
            std::fs::copy(&source, retained.path().join(name))
                .unwrap_or_else(|error| panic!("retain controller evidence {name}: {error}"));
        }
    }
    println!(
        "retained public controller evidence at {}",
        retained.display()
    );
    session.cleanup().unwrap();
}

#[cfg(unix)]
fn visible_terminal(bytes: &[u8]) -> Vec<u8> {
    let mut visible = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == 0x1b {
            if bytes.get(index + 1) == Some(&b'[') {
                index += 2;
                while index < bytes.len() && !(0x40..=0x7e).contains(&bytes[index]) {
                    index += 1;
                }
                index = (index + 1).min(bytes.len());
            } else if matches!(bytes.get(index + 1), Some(b'7' | b'8')) {
                index += 2;
            } else {
                index += 1;
            }
        } else {
            visible.push(bytes[index]);
            index += 1;
        }
    }
    visible
}

#[cfg(unix)]
fn command(session: &mut PtySession, line: &str, expected: &[u8]) -> Result<(), String> {
    let start = session.captured.len();
    session.send(line.as_bytes())?;
    session.send(b"\r")?;
    let response = session.wait_for(|bytes| {
        bytes[start..]
            .windows(expected.len())
            .any(|window| window == expected)
    })?;
    if !matches!(response, PtyWait::Predicate) {
        return Err(format!(
            "PTY closed or child exited before response {expected:?}: {response:?}"
        ));
    }
    let response_end = response_end(&session.captured, start, expected)
        .ok_or_else(|| format!("PTY response {expected:?} was not captured"))?;
    let ready = if empty_ready_prompt_is_current(&session.captured[response_end..]) {
        PtyWait::Predicate
    } else {
        session.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[response_end..]))?
    };
    if !matches!(ready, PtyWait::Predicate) {
        return Err(format!(
            "PTY closed or child exited before the next ready prompt: {ready:?}"
        ));
    }
    Ok(())
}

#[cfg(unix)]
#[cfg(unix)]
struct OwnedIpcDir(PathBuf);

#[cfg(unix)]
impl Drop for OwnedIpcDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0.join("d"));
        let _ = std::fs::remove_file(self.0.join("c"));
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[cfg(unix)]
struct JsonFrameReader {
    stream: UnixStream,
    buffer: Vec<u8>,
}

#[cfg(unix)]
impl JsonFrameReader {
    fn new(stream: UnixStream) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        Ok(Self {
            stream,
            buffer: Vec::new(),
        })
    }

    fn receive(&mut self, timeout: Duration) -> io::Result<Option<serde_json::Value>> {
        let deadline = Instant::now() + timeout;
        loop {
            if self.buffer.len() >= 4 {
                let length =
                    u32::from_be_bytes(self.buffer[..4].try_into().expect("four bytes")) as usize;
                if length == 0 || length > 131_072 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("invalid frame length {length}"),
                    ));
                }
                if self.buffer.len() >= 4 + length {
                    let payload = self.buffer[4..4 + length].to_vec();
                    self.buffer.drain(..4 + length);
                    return serde_json::from_slice(&payload)
                        .map(Some)
                        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error));
                }
            }
            let mut chunk = [0u8; 8192];
            match self.stream.read(&mut chunk) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "helper IPC EOF",
                    ));
                }
                Ok(count) => self.buffer.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        return Ok(None);
                    }
                    thread::sleep(Duration::from_millis(2));
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }

    fn require(&mut self, label: &str, timeout: Duration) -> io::Result<serde_json::Value> {
        self.receive(timeout)?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                format!("timed out waiting for {label}; buffered={:?}", self.buffer),
            )
        })
    }
}

#[cfg(unix)]
struct ControlFrameReader {
    reader: JsonFrameReader,
    last_progress_epoch: u64,
    progress_epochs: Vec<u64>,
}

#[cfg(unix)]
fn validate_render_progress(
    message: &serde_json::Value,
    last_epoch: &mut u64,
) -> io::Result<Option<u64>> {
    if message.get("type").and_then(serde_json::Value::as_str) != Some("render_progress") {
        return Ok(None);
    }
    let epoch = message
        .get("epoch")
        .and_then(serde_json::Value::as_u64)
        .filter(|epoch| *epoch > 0)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("renderer progress epoch must be a positive u64: {message:?}"),
            )
        })?;
    if epoch <= *last_epoch {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "renderer progress epochs must increase: previous={}, next={epoch}",
                *last_epoch
            ),
        ));
    }
    *last_epoch = epoch;
    Ok(Some(epoch))
}

#[cfg(unix)]
impl ControlFrameReader {
    fn new(stream: UnixStream) -> io::Result<Self> {
        Ok(Self {
            reader: JsonFrameReader::new(stream)?,
            last_progress_epoch: 0,
            progress_epochs: Vec::new(),
        })
    }

    fn receive(&mut self, timeout: Duration) -> io::Result<Option<serde_json::Value>> {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let Some(message) = self.reader.receive(remaining)? else {
                return Ok(None);
            };
            let Some(epoch) = validate_render_progress(&message, &mut self.last_progress_epoch)?
            else {
                return Ok(Some(message));
            };
            self.progress_epochs.push(epoch);
        }
    }

    fn require(&mut self, label: &str, timeout: Duration) -> io::Result<serde_json::Value> {
        self.receive(timeout)?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "timed out waiting for {label}; buffered={:?}",
                    self.reader.buffer
                ),
            )
        })
    }
}

#[cfg(unix)]
#[test]
fn renderer_progress_epoch_controls_reject_invalid_or_nonincreasing_values() {
    let mut last = 0;
    assert_eq!(
        validate_render_progress(&serde_json::json!({"type":"ready"}), &mut last).unwrap(),
        None
    );
    assert_eq!(
        validate_render_progress(
            &serde_json::json!({"type":"render_progress","epoch":7}),
            &mut last
        )
        .unwrap(),
        Some(7)
    );
    assert_eq!(
        validate_render_progress(
            &serde_json::json!({"type":"render_progress","epoch":11}),
            &mut last
        )
        .unwrap(),
        Some(11)
    );
    for invalid in [
        serde_json::json!({"type":"render_progress","epoch":0}),
        serde_json::json!({"type":"render_progress","epoch":true}),
        serde_json::json!({"type":"render_progress"}),
        serde_json::json!({"type":"render_progress","epoch":11}),
        serde_json::json!({"type":"render_progress","epoch":10}),
    ] {
        assert!(
            validate_render_progress(&invalid, &mut last).is_err(),
            "{invalid:?}"
        );
    }
}

#[cfg(unix)]
fn send_json_frame(stream: &mut UnixStream, message: serde_json::Value) -> io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(3);
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    let payload = serde_json::to_vec(&message)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let length = u32::try_from(payload.len())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    if payload.is_empty() || payload.len() > 131_072 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "test IPC frame length {} is outside 1..=131072",
                payload.len()
            ),
        ));
    }
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(&payload);
    let mut written = 0;
    while written < frame.len() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "test IPC frame write deadline after {written} of {} bytes",
                    frame.len()
                ),
            ));
        }
        let mut descriptor = nix::libc::pollfd {
            fd: stream.as_raw_fd(),
            events: nix::libc::POLLOUT,
            revents: 0,
        };
        let timeout_ms = remaining.as_millis().clamp(1, 100) as i32;
        // SAFETY: descriptor points to one live pollfd for this bounded poll.
        let ready = unsafe { nix::libc::poll(&mut descriptor, 1, timeout_ms) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        if ready == 0 {
            continue;
        }
        if descriptor.revents & (nix::libc::POLLERR | nix::libc::POLLHUP | nix::libc::POLLNVAL) != 0
        {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                format!("test IPC writer closed: revents={:#x}", descriptor.revents),
            ));
        }
        match stream.write(&frame[written..]) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(count) => written += count,
            Err(error)
                if error.kind() == io::ErrorKind::Interrupted
                    || error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

#[cfg(unix)]
fn accept_owned(listener: &UnixListener, deadline: Instant) -> io::Result<UnixStream> {
    listener.set_nonblocking(true)?;
    loop {
        match listener.accept() {
            Ok((stream, _)) => return Ok(stream),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Unix listener accept deadline",
                    ));
                }
                thread::sleep(Duration::from_millis(2));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

#[cfg(unix)]
fn pump_worker_terminal(
    master: &OwnedFd,
    stderr: Option<&std::process::ChildStderr>,
    output: &mut Vec<u8>,
    raw_path: &Path,
    deadline: Instant,
) -> Result<(), String> {
    pump_worker_terminal_until(master, stderr, output, raw_path, deadline, |bytes| {
        visible_terminal(bytes).ends_with(b"[ready]> ")
    })
}

#[cfg(unix)]
fn pump_worker_terminal_until(
    master: &OwnedFd,
    stderr: Option<&std::process::ChildStderr>,
    output: &mut Vec<u8>,
    raw_path: &Path,
    deadline: Instant,
    predicate: impl Fn(&[u8]) -> bool,
) -> Result<(), String> {
    use nix::errno::Errno;
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use nix::unistd::read;

    while Instant::now() < deadline {
        let mut descriptors = vec![PollFd::new(
            master.as_fd(),
            PollFlags::POLLIN | PollFlags::POLLHUP,
        )];
        if let Some(stderr) = stderr {
            descriptors.push(PollFd::new(
                stderr.as_fd(),
                PollFlags::POLLIN | PollFlags::POLLHUP,
            ));
        }
        poll(&mut descriptors, PollTimeout::from(20u16))
            .map_err(|error| format!("poll worker terminal: {error}"))?;
        for (index, descriptor) in descriptors.iter().enumerate() {
            if !descriptor
                .revents()
                .is_some_and(|events| events.intersects(PollFlags::POLLIN | PollFlags::POLLHUP))
            {
                continue;
            }
            let mut bytes = [0u8; 4096];
            let read_result = if index == 0 {
                read(master, &mut bytes)
            } else if let Some(stderr) = stderr {
                read(stderr, &mut bytes)
            } else {
                continue;
            };
            match read_result {
                Ok(0) => continue,
                Ok(count) => {
                    output.extend_from_slice(&bytes[..count]);
                    let mut raw = std::fs::OpenOptions::new()
                        .append(true)
                        .open(raw_path)
                        .map_err(|error| format!("open worker terminal receipt: {error}"))?;
                    raw.write_all(&bytes[..count])
                        .map_err(|error| format!("write worker terminal receipt: {error}"))?;
                }
                Err(Errno::EINTR) | Err(Errno::EAGAIN) => {}
                Err(error) => return Err(format!("read worker terminal: {error}")),
            }
        }
        if output.len() as u64 > OUTPUT_LIMIT {
            return Err(format!("worker terminal exceeded {OUTPUT_LIMIT} bytes"));
        }
        if predicate(output) {
            return Ok(());
        }
    }
    Err(format!(
        "worker terminal prompt exceeded deadline; tail={:?}",
        String::from_utf8_lossy(&output[output.len().saturating_sub(800)..])
    ))
}

#[cfg(unix)]
fn pump_worker_terminal_once(
    master: &OwnedFd,
    stderr: Option<&std::process::ChildStderr>,
    output: &mut Vec<u8>,
    raw_path: &Path,
) -> Result<(), String> {
    use nix::errno::Errno;
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use nix::unistd::read;

    let mut descriptors = vec![PollFd::new(
        master.as_fd(),
        PollFlags::POLLIN | PollFlags::POLLHUP,
    )];
    if let Some(stderr) = stderr {
        descriptors.push(PollFd::new(
            stderr.as_fd(),
            PollFlags::POLLIN | PollFlags::POLLHUP,
        ));
    }
    poll(&mut descriptors, PollTimeout::from(0u16))
        .map_err(|error| format!("poll worker terminal once: {error}"))?;
    for (index, descriptor) in descriptors.iter().enumerate() {
        if !descriptor
            .revents()
            .is_some_and(|events| events.intersects(PollFlags::POLLIN | PollFlags::POLLHUP))
        {
            continue;
        }
        let mut chunk = [0u8; 4096];
        match if index == 0 {
            read(master, &mut chunk)
        } else if let Some(stderr) = stderr {
            read(stderr, &mut chunk)
        } else {
            continue;
        } {
            Ok(0) => continue,
            Ok(count) => {
                output.extend_from_slice(&chunk[..count]);
                let mut raw = std::fs::OpenOptions::new()
                    .append(true)
                    .open(raw_path)
                    .map_err(|error| format!("open worker terminal receipt: {error}"))?;
                raw.write_all(&chunk[..count])
                    .map_err(|error| format!("write worker terminal receipt: {error}"))?;
            }
            Err(Errno::EINTR) | Err(Errno::EAGAIN) => {}
            Err(error) => return Err(format!("read worker terminal: {error}")),
        }
    }
    if output.len() as u64 > OUTPUT_LIMIT {
        return Err(format!("worker terminal exceeded {OUTPUT_LIMIT} bytes"));
    }
    Ok(())
}

#[cfg(unix)]
struct WorkerFrameWait<'a> {
    label: &'a str,
    timeout: Duration,
}

#[cfg(unix)]
fn wait_worker_frame_pumping(
    reader: &mut ControlFrameReader,
    master: &OwnedFd,
    stderr: Option<&std::process::ChildStderr>,
    terminal: &mut Vec<u8>,
    raw_path: &Path,
    guard: &mut ChildGuard,
    wait: WorkerFrameWait<'_>,
) -> io::Result<serde_json::Value> {
    let deadline = Instant::now() + wait.timeout;
    loop {
        if let Some(message) = reader.receive(Duration::from_millis(20))? {
            return Ok(message);
        }
        pump_worker_terminal_once(master, stderr, terminal, raw_path).map_err(|error| {
            io::Error::other(format!("pump while waiting for {}: {error}", wait.label))
        })?;
        if let Some(status) = guard.child.try_wait()? {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                format!("worker exited before {}: {status:?}", wait.label),
            ));
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "timed out waiting for {}; buffered={:?}",
                    wait.label, reader.reader.buffer
                ),
            ));
        }
    }
}

#[cfg(unix)]
fn record_pty_input(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut raw = std::fs::OpenOptions::new().append(true).open(path)?;
    raw.write_all(bytes)
}

#[cfg(unix)]
#[test]
fn empty_real_tty_session_restores_complete_termios_after_natural_exit() {
    use nix::pty::openpty;
    use nix::sys::termios::tcgetattr;
    use nix::unistd::Pid;
    use std::os::unix::process::CommandExt;

    assert_eq!(prompt_state(b"[ready]> "), PromptState::Ready);
    assert!(empty_ready_prompt_is_current(b"[ready]> \x1b[?25h"));
    assert!(!empty_ready_prompt_is_current(b"[ready]> stale\x1b[?25h"));
    assert_eq!(prompt_state(b"[busy; edit retained]> "), PromptState::Busy);
    assert_eq!(
        prompt_state(b"[ready]> old\r[busy; edit retained]> "),
        PromptState::Busy,
        "stale ready text followed by BUSY must not admit a command"
    );
    assert_eq!(
        prompt_state(b"[ready]> old\r[busy; edit retained]> \r[ready]> "),
        PromptState::Ready
    );

    let artifacts = artifact_dir();
    let raw_path = artifacts.path().join("pty.raw");
    std::fs::write(&raw_path, []).expect("create PTY raw artifact");
    let input_path = artifacts.path().join("pty-input.raw");
    std::fs::write(&input_path, []).expect("create PTY input artifact");
    std::fs::write(
        artifacts.path().join("argv.txt"),
        "oxurack <empty tty session>",
    )
    .expect("write PTY argv artifact");
    let pty = openpty(None, None).expect("open PTY");
    let baseline = tcgetattr(&pty.master).expect("read initial master termios");
    let initial_size = nix::libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let mut initial_size = initial_size;
    // SAFETY: TIOCGWINSZ writes the winsize structure for this open PTY.
    let initial_size_result = unsafe {
        nix::libc::ioctl(
            pty.master.as_raw_fd(),
            nix::libc::TIOCGWINSZ,
            &mut initial_size,
        )
    };
    assert_eq!(initial_size_result, 0, "read initial PTY geometry");
    let requested_size = nix::libc::winsize {
        ws_row: 100,
        ws_col: 100,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCSWINSZ writes the requested dimensions to the owned PTY.
    let size_result = unsafe {
        nix::libc::ioctl(
            pty.master.as_raw_fd(),
            nix::libc::TIOCSWINSZ,
            &requested_size,
        )
    };
    assert_eq!(size_result, 0, "set supported PTY geometry");
    let mut actual_size = nix::libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCGWINSZ writes the current winsize structure for this PTY.
    let actual_size_result = unsafe {
        nix::libc::ioctl(
            pty.master.as_raw_fd(),
            nix::libc::TIOCGWINSZ,
            &mut actual_size,
        )
    };
    assert_eq!(actual_size_result, 0, "read configured PTY geometry");
    assert_eq!((actual_size.ws_row, actual_size.ws_col), (100, 100));
    let slave_fd = pty.slave.as_raw_fd();
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command.env("TERM", "xterm-256color");
    command
        .stdin(Stdio::from(
            pty.slave.try_clone().expect("clone slave stdin"),
        ))
        .stdout(Stdio::from(
            pty.slave.try_clone().expect("clone slave stdout"),
        ))
        .stderr(Stdio::from(
            pty.slave.try_clone().expect("clone slave stderr"),
        ));
    // SAFETY: setsid, ioctl(TIOCSCTTY), and tcsetpgrp are async-signal-safe
    // setup calls; the owned slave descriptor is already open in the child.
    unsafe {
        command.pre_exec(move || {
            if nix::libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::tcsetpgrp(slave_fd, nix::libc::getpgrp()) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("spawn oxurack on controlling PTY");
    let pid = child.id() as i32;
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid),
        cleanup_group_after_exit: false,
        failure_receipt: Some(artifacts.path().join("panic-cleanup.txt")),
    };
    let mut metadata = format!(
        "pid={pid}\nprocess_group={pid}\nTERM=xterm-256color\ntest_hooks=removed\ninitial_geometry={}x{}\nconfigured_geometry={}x{}\n",
        initial_size.ws_row, initial_size.ws_col, actual_size.ws_row, actual_size.ws_col
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record PTY child ownership before queries");
    let session = nix::unistd::getsid(Some(Pid::from_raw(pid)));
    let process_group = nix::unistd::getpgid(Some(Pid::from_raw(pid)));
    let ownership = format!("observed_session={session:?}\nobserved_group={process_group:?}\n");
    metadata.push_str(&ownership);
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record PTY session/group before assertions");
    let session_ok = session.is_ok_and(|session| session.as_raw() == pid);
    let group_ok = process_group.is_ok_and(|group| group.as_raw() == pid);
    let mut captured = Vec::new();
    let deadline = Instant::now() + PROCESS_LIMIT;
    let ready_start = captured.len();
    let ready_result = pty_capture_until(
        &pty.master,
        &mut guard,
        &mut captured,
        &raw_path,
        |bytes| empty_ready_prompt_is_current(&bytes[ready_start..]),
        deadline,
    );
    let ready_ok = matches!(&ready_result, Ok(PtyWait::Predicate));
    let status_start = captured.len();
    let status_input_record = record_pty_input(&input_path, b"status\r");
    let status_input_write = if ready_ok && status_input_record.is_ok() {
        pty_write_until(&pty.master, b"status\r", deadline)
    } else {
        Err(
            "status input withheld because the prompt was not ready or its raw receipt failed"
                .to_owned(),
        )
    };
    let status_result = if status_input_write.is_ok() {
        Some(pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            &raw_path,
            |bytes| status_response_is_followed_by_ready(&bytes[status_start..]),
            deadline,
        ))
    } else {
        None
    };
    let status_text_ok = captured[status_start..]
        .windows(b"patch=<unloaded> sample=0 running=false".len())
        .any(|window| window == b"patch=<unloaded> sample=0 running=false");
    let status_ready = matches!(&status_result, Some(Ok(PtyWait::Predicate)));

    let quit_input_record = record_pty_input(&input_path, b"quit\r");
    let pre_quit_status = guard.child.try_wait();
    let quit_input_write = if quit_input_record.is_ok() && matches!(pre_quit_status, Ok(None)) {
        pty_write_until(&pty.master, b"quit\r", deadline)
    } else {
        Err(format!(
            "quit input not written because recording failed or child status query was not live: {pre_quit_status:?}"
        ))
    };
    let exit_wait = if quit_input_write.is_ok() {
        pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            &raw_path,
            |_| false,
            deadline,
        )
    } else {
        Err("quit input unavailable".to_owned())
    };
    let mut exit_status = match &exit_wait {
        Ok(PtyWait::Exited(status)) => Some(*status),
        Ok(PtyWait::Closed) | Ok(PtyWait::Predicate) | Err(_) => {
            guard.wait_until(deadline).unwrap_or_else(|error| {
                eprintln!("PTY child wait failed: {error}");
                None
            })
        }
    };
    let mut exit_kind = if exit_status.is_some() {
        "natural"
    } else {
        guard.signal_owned_group();
        exit_status = guard
            .wait_until(Instant::now() + CLEANUP_LIMIT)
            .unwrap_or_else(|error| {
                eprintln!("PTY child cleanup wait failed: {error}");
                None
            });
        "forced"
    };
    if exit_status.is_none() {
        exit_kind = "unreaped_after_forced_cleanup";
    }
    let quit_recorded = quit_input_record.is_ok();
    let quit_written = quit_input_write.is_ok();
    let exit_wait_completed = matches!(&exit_wait, Ok(PtyWait::Exited(_) | PtyWait::Closed));
    metadata.push_str(&format!(
        "ready_result={ready_result:?}\nstatus_input_record={status_input_record:?}\nstatus_input_write={status_input_write:?}\nstatus_result={status_result:?}\nstatus_text_ok={status_text_ok}\nquit_input_record={quit_input_record:?}\nquit_input_write={quit_input_write:?}\nquit_recorded={quit_recorded}\nquit_written={quit_written}\nexit_wait={exit_wait:?}\nexit_wait_completed={exit_wait_completed}\nexit_kind={exit_kind}\nexit_status={exit_status:?}\n"
    ));
    let after = tcgetattr(&pty.master);
    let termios_restored = after.as_ref().ok().map(|after| *after == baseline);
    metadata.push_str(&format!("termios_restored={termios_restored:?}\nafter_termios={after:?}\nbaseline_termios={baseline:?}\n"));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record PTY outcomes before assertions");
    assert!(
        session_ok && group_ok,
        "child ownership did not match PID; artifacts={}; metadata={metadata}",
        artifacts.path().display()
    );
    assert!(
        ready_ok,
        "initial ready prompt not reached: {ready_result:?}; artifacts={}; captured={:?}",
        artifacts.path().display(),
        String::from_utf8_lossy(&captured)
    );
    assert!(
        status_ready && status_text_ok,
        "status was not completed and displayed: {status_result:?}; artifacts={}; captured={:?}",
        artifacts.path().display(),
        String::from_utf8_lossy(&captured)
    );
    assert_eq!(
        exit_kind,
        "natural",
        "TTY exit was forced rather than natural; artifacts={}; metadata={metadata}",
        artifacts.path().display()
    );
    assert!(
        quit_recorded && quit_written && exit_wait_completed,
        "natural TTY status followed a missing quit record/write or failed exit wait: quit_record={quit_input_record:?}, quit_write={quit_input_write:?}, exit_wait={exit_wait:?}; artifacts={}; metadata={metadata}",
        artifacts.path().display()
    );
    assert!(
        exit_status.is_some_and(|status| status.success()),
        "natural TTY exit failed; artifacts={}; metadata={metadata}",
        artifacts.path().display()
    );
    assert_eq!(
        termios_restored,
        Some(true),
        "complete master Termios state was not restored or observable after natural exit; artifacts={}; metadata={metadata}",
        artifacts.path().display()
    );
    remove_artifacts(artifacts).expect("remove successful PTY case artifacts");
}

#[cfg(unix)]
#[test]
fn empty_ctrl_d_and_partial_ctrl_c_exit_without_submitting_a_mutation() {
    let mut eof = PtySession::spawn(&[], &[], "empty-buffer Ctrl-D EOF");
    let ready = eof.wait_prompt();
    let ready_ok = matches!(&ready, Ok(PtyWait::Predicate));
    let eof_write = if ready_ok {
        eof.send(b"\x04")
    } else {
        Err("Ctrl-D withheld because the empty ready prompt was absent".to_owned())
    };
    eof.finish_without_quit();
    assert!(ready_ok, "empty session did not become ready: {ready:?}");
    assert!(
        eof_write.is_ok(),
        "empty-buffer Ctrl-D failed: {eof_write:?}"
    );
    assert_eq!(
        eof.finished_kind,
        Some("natural"),
        "Ctrl-D needed forced cleanup"
    );
    assert!(
        eof.finished_status
            .is_some_and(|status| status.code() == Some(0))
    );
    assert_eq!(eof.termios_restored, Some(true));
    let eof_stdout = eof.stdout.as_ref().expect("empty EOF stdout capture");
    assert_eq!(
        capture_completion_error("empty Ctrl-D stdout", eof_stdout, true),
        None
    );
    assert!(eof_stdout.bytes.is_empty(), "empty Ctrl-D emitted MIDI");

    let patch = resource("turing-machine-lfo.ron");
    let args = [OsString::from("--patch"), OsString::from(patch.as_os_str())];
    let mut partial = PtySession::spawn(&args, &[], "partial mutation Ctrl-C cancellation");
    let ready = partial.wait_prompt();
    let ready_ok = matches!(&ready, Ok(PtyWait::Predicate));
    let partial_start = partial.captured.len();
    let partial_write = if ready_ok {
        let write = partial.send(b"set tm_main inversion_probability 0.9");
        if write.is_ok() {
            partial.wait_for(|bytes| {
                String::from_utf8_lossy(&visible_terminal(&bytes[partial_start..]))
                    .contains("set tm_main inversion_probability 0.9")
            })
        } else {
            Err("partial command was not written".to_owned())
        }
    } else {
        Err("partial command withheld because the prompt was absent".to_owned())
    };
    let interrupt = if matches!(&partial_write, Ok(PtyWait::Predicate)) {
        partial.send(b"\x03")
    } else {
        Err("Ctrl-C withheld because partial input was not written".to_owned())
    };
    if interrupt.is_ok() {
        partial.finish_without_quit();
    } else {
        partial.finish();
    }
    let partial_text = String::from_utf8_lossy(&partial.captured);
    assert!(ready_ok, "partial session prompt missing: {ready:?}");
    assert!(
        matches!(&partial_write, Ok(PtyWait::Predicate)),
        "partial mutation was not visible before Ctrl-C: {partial_write:?}"
    );
    assert!(interrupt.is_ok(), "raw Ctrl-C failed: {interrupt:?}");
    assert_eq!(
        partial.finished_kind,
        Some("natural"),
        "ordinary raw Ctrl-C should perform its documented full-session cancellation"
    );
    assert!(
        partial
            .finished_status
            .is_some_and(|status| status.success())
    );
    assert_eq!(partial.termios_restored, Some(true));
    assert!(
        !partial_text.contains("tm_main.inversion_probability=0.9"),
        "partial setter produced a mutation result: {partial_text}"
    );
    let partial_stdout = partial
        .stdout
        .as_ref()
        .expect("partial Ctrl-C stdout capture");
    assert_eq!(
        capture_completion_error("partial Ctrl-C stdout", partial_stdout, true),
        None
    );
    assert!(
        partial_stdout.bytes.is_empty(),
        "partial Ctrl-C emitted MIDI"
    );
    assert_eq!(
        partial.finished_kind,
        Some("natural"),
        "partial Ctrl-C session needed forced cleanup"
    );
    assert!(
        partial
            .finished_status
            .is_some_and(|status| status.code() == Some(0))
    );
    assert_eq!(partial.termios_restored, Some(true));
    let partial_stdout = partial
        .stdout
        .as_ref()
        .expect("partial cancellation stdout capture");
    assert_eq!(
        capture_completion_error("partial Ctrl-C stdout", partial_stdout, true),
        None
    );
    assert!(
        partial_stdout.bytes.is_empty(),
        "partial cancellation emitted MIDI"
    );
    partial
        .cleanup()
        .expect("remove partial Ctrl-C artifacts after assertions");
    eof.cleanup()
        .expect("remove empty Ctrl-D artifacts after assertions");
}

#[cfg(unix)]
#[test]
fn controlled_editor_closed_stderr_fails_paint_without_ack() {
    use nix::pty::openpty;
    use nix::sys::termios::tcgetattr;
    use nix::unistd::Pid;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;

    let artifacts = artifact_dir();
    let terminal_path = artifacts.path().join("terminal.raw");
    let input_path = artifacts.path().join("stdin.raw");
    std::fs::write(&terminal_path, []).expect("create raw terminal receipt");
    std::fs::write(&input_path, []).expect("create raw stdin receipt");
    let directory_path = Path::new("/tmp").join(format!(
        "oxurack-ui-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&directory_path).expect("create owned short IPC directory");
    std::fs::set_permissions(&directory_path, std::fs::Permissions::from_mode(0o700))
        .expect("restrict owned IPC directory");
    let owned_directory = OwnedIpcDir(directory_path.clone());
    let data_listener = UnixListener::bind(directory_path.join("d")).expect("bind data listener");
    let control_listener =
        UnixListener::bind(directory_path.join("c")).expect("bind control listener");
    let requested_size = nix::libc::winsize {
        ws_row: 100,
        ws_col: 100,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pty = openpty(Some(&requested_size), None).expect("open controlled worker PTY");
    let baseline = tcgetattr(&pty.master).expect("read baseline master Termios");
    let slave_fd = pty.slave.as_raw_fd();
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .env("TERM", "dumb")
        .arg("--editor-worker")
        .arg(&directory_path)
        .args(["--editor-mode", "tty"])
        .stdin(Stdio::from(
            pty.slave.try_clone().expect("clone worker stdin"),
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: the child becomes the session leader and attaches the owned
    // slave PTY as its controlling terminal before exec.
    unsafe {
        command.pre_exec(move || {
            if nix::libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("spawn controlled editor worker");
    let pid = child.id() as i32;
    let argv = std::iter::once(command.get_program().to_string_lossy().into_owned())
        .chain(
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>();
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid),
        cleanup_group_after_exit: false,
        failure_receipt: Some(artifacts.path().join("child-guard-unwind.txt")),
    };
    drop(pty.slave);
    let mut metadata = format!(
        "stage=child_spawned\nargv={argv:?}\npid={pid}\nprocess_group={pid}\nmode=tty\nTERM=dumb\n"
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record worker ownership before querying process metadata");
    let session = nix::unistd::getsid(Some(Pid::from_raw(pid)));
    let group = nix::unistd::getpgid(Some(Pid::from_raw(pid)));
    metadata.push_str(&format!(
        "observed_session={session:?}\nobserved_group={group:?}\n"
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record process identity before assertions");
    let stdout = guard.child.stdout.take().expect("worker stdout pipe");
    let stdout_reader = thread::spawn({
        let stdout_path = artifacts.path().join("stdout.raw");
        move || read_bounded(stdout, stdout_path)
    });
    let stderr = guard.child.stderr.take().expect("worker stderr pipe");
    let connect_deadline = Instant::now() + Duration::from_secs(3);
    let mut data =
        accept_owned(&data_listener, connect_deadline).expect("accept worker data stream");
    let control =
        accept_owned(&control_listener, connect_deadline).expect("accept worker control stream");
    let mut data_reader = JsonFrameReader::new(data.try_clone().expect("clone data reader"))
        .expect("configure nonblocking data reader");
    let mut control_reader =
        ControlFrameReader::new(control.try_clone().expect("clone control reader"))
            .expect("configure nonblocking control reader");
    let ready = data_reader
        .require("worker Ready", Duration::from_secs(3))
        .expect("read worker Ready");
    let hello = control_reader
        .require("worker Hello", Duration::from_secs(3))
        .expect("read worker Hello");
    let ready_ok = ready
        == serde_json::json!({
            "type": "ready", "version": 3, "process_id": pid, "mode": "tty"
        });
    let hello_ok = hello
        == serde_json::json!({
            "type": "hello", "version": 3, "process_id": pid, "mode": "tty"
        });
    let mut control = control;
    send_json_frame(
        &mut control,
        serde_json::json!({"type":"initial_credits","count":32}),
    )
    .expect("grant bounded initial frontend credits");
    let mut terminal = Vec::new();
    let prompt_result = pump_worker_terminal(
        &pty.master,
        Some(&stderr),
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(5),
    );
    let prompt_ready = prompt_result.is_ok();
    let input_record = std::fs::OpenOptions::new()
        .append(true)
        .open(&input_path)
        .and_then(|mut file| file.write_all(b"status\r"));
    let input_write = if prompt_ready && input_record.is_ok() {
        pty_write_until(
            &pty.master,
            b"status\r",
            Instant::now() + Duration::from_secs(5),
        )
    } else {
        Err("status withheld because worker prompt or receipt failed".to_owned())
    };
    let request = if input_write.is_ok() {
        data_reader
            .require("Request 1", Duration::from_secs(3))
            .ok()
    } else {
        None
    };
    let request_ok = request.as_ref().is_some_and(|request| {
        request == &serde_json::json!({"type":"request","id":1,"line":"status"})
    });
    drop(stderr); // Intentionally close the parent-side stderr reader after Ready/Request 1.
    let protected = send_json_frame(
        &mut data,
        serde_json::json!({
            "type":"protected", "id":1, "status":"ok", "disposition":"completed",
            "text":"oxurack: controlled failed-paint outcome"
        }),
    );

    let mut controls = Vec::new();
    let mut primary_error = None;
    let mut control_reader_error = None;
    let mut control_reader_eof = false;
    let exit_wait_started = Instant::now();
    let exit_deadline = exit_wait_started + Duration::from_secs(3);
    let mut status = None;
    let mut control_reader_eof_within_deadline = false;
    let mut control_reader_residual_bytes = None;
    while Instant::now() < exit_deadline && !control_reader_eof {
        if status.is_none() {
            match guard.child.try_wait() {
                Ok(Some(found)) => status = Some(found),
                Ok(None) => {}
                Err(error) => {
                    primary_error
                        .get_or_insert_with(|| format!("query worker exit status: {error}"));
                }
            }
        }

        let remaining = exit_deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        match control_reader.receive(remaining.min(Duration::from_millis(20))) {
            Ok(Some(message)) => controls.push(message),
            Ok(None) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                control_reader_eof = true;
                control_reader_eof_within_deadline = Instant::now() < exit_deadline;
                let residual = control_reader.reader.buffer.len();
                control_reader_residual_bytes = Some(residual);
                if residual > 0 {
                    primary_error.get_or_insert_with(|| {
                        format!("control reader EOF with {residual} buffered frame bytes")
                    });
                } else if !control_reader_eof_within_deadline {
                    primary_error.get_or_insert_with(|| {
                        "control reader EOF arrived after the original observation deadline"
                            .to_owned()
                    });
                }
                break;
            }
            Err(error) => {
                let message = format!("control reader: {error}");
                control_reader_error = Some(message.clone());
                primary_error.get_or_insert(message);
                break;
            }
        }
    }

    if !control_reader_eof {
        primary_error.get_or_insert_with(|| {
            "control reader did not reach EOF within the original observation deadline".to_owned()
        });
    }
    if status.is_none() {
        match guard.wait_until(exit_deadline) {
            Ok(found) => status = found,
            Err(error) => {
                primary_error
                    .get_or_insert_with(|| format!("wait for worker exit status: {error}"));
            }
        }
    }
    let mut main_forced_cleanup = false;
    let mut main_cleanup_wait_error = None;
    if status.is_none() {
        main_forced_cleanup = true;
        guard.signal_owned_group();
        status = match guard.wait_until(Instant::now() + CLEANUP_LIMIT) {
            Ok(found) => found,
            Err(error) => {
                main_cleanup_wait_error = Some(error.to_string());
                None
            }
        };
    }
    let mut reader_forced_cleanup = false;
    let mut reader_cleanup_wait_error = None;
    let first_reader_deadline = Instant::now() + CLEANUP_LIMIT;
    if !wait_thread_finished(&stdout_reader, first_reader_deadline) {
        reader_forced_cleanup = true;
        guard.signal_owned_group();
        if status.is_none() {
            status = match guard.wait_until(Instant::now() + CLEANUP_LIMIT) {
                Ok(found) => found,
                Err(error) => {
                    reader_cleanup_wait_error = Some(error.to_string());
                    None
                }
            };
        }
        let _ = wait_thread_finished(&stdout_reader, Instant::now() + CLEANUP_LIMIT);
    }
    let reader_joined = stdout_reader.is_finished();
    let (stdout_result, reader_join_panicked) = if reader_joined {
        match stdout_reader.join() {
            Ok(result) => (Some(result), false),
            Err(_) => (None, true),
        }
    } else {
        (None, false)
    };
    let termios_after = tcgetattr(&pty.master);
    let exit_wait_elapsed = exit_wait_started.elapsed();
    let restored = termios_after
        .as_ref()
        .ok()
        .is_some_and(|after| *after == baseline);
    let completion_facts = CompletionFacts {
        status_observed: status.is_some(),
        expected_exit: status
            .as_ref()
            .is_some_and(|status| status.code() == Some(1)),
        primary_error: primary_error.clone(),
        capture: stdout_result.clone(),
        reader_joined: reader_joined && !reader_join_panicked,
        forced_rescue: main_forced_cleanup || reader_forced_cleanup,
    };
    let finalization_error = completion_error(&completion_facts);
    let paint_ack_count = controls
        .iter()
        .filter(|message| *message == &serde_json::json!({"type":"paint_ack","id":1}))
        .count();
    let stdout_empty = stdout_result.as_ref().is_some_and(|output| {
        output.bytes.is_empty() && !output.overflow && output.error.is_none()
    });
    metadata.push_str(&format!(
        "ready={ready:?}\nhello={hello:?}\nready_ok={ready_ok}\nhello_ok={hello_ok}\nprompt_result={prompt_result:?}\nprompt_ready={prompt_ready}\ninput_record={input_record:?}\ninput_write={input_write:?}\nrequest={request:?}\nrequest_ok={request_ok}\nstderr_reader_closed=true\nprotected_send={protected:?}\ncontrols={controls:?}\ncontrol_reader_eof={control_reader_eof}\ncontrol_reader_eof_within_deadline={control_reader_eof_within_deadline}\ncontrol_reader_residual_bytes={control_reader_residual_bytes:?}\ncontrol_reader_error={control_reader_error:?}\nprimary_error={primary_error:?}\nexit_wait_elapsed={exit_wait_elapsed:?}\nexit_status={status:?}\nmain_forced_cleanup={main_forced_cleanup}\nmain_cleanup_wait_error={main_cleanup_wait_error:?}\ntermios_after={termios_after:?}\ntermios_restored={restored}\nstdout_reader_joined={reader_joined}\nstdout_reader_panicked={reader_join_panicked}\nreader_forced_cleanup={reader_forced_cleanup}\nreader_cleanup_wait_error={reader_cleanup_wait_error:?}\nstdout={stdout_result:?}\ncompletion_facts={completion_facts:?}\nfinalization_error={finalization_error:?}\n"
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record failure outcome before assertions");
    println!(
        "closed-stderr observation: request1={request_ok} protected={} exit_code={:?} control_frames={} eof={control_reader_eof} eof_within_3s={control_reader_eof_within_deadline} residual_bytes={control_reader_residual_bytes:?} control_error={control_reader_error:?} primary_error={primary_error:?} main_rescue={main_forced_cleanup} reader_rescue={reader_forced_cleanup} paint_ack1_count={paint_ack_count} stdout_empty={stdout_empty} termios_restored={restored} policy_error={finalization_error:?}",
        protected.is_ok(),
        status.as_ref().and_then(ExitStatus::code),
        controls.len(),
    );

    assert!(
        ready_ok && hello_ok,
        "unexpected worker handshake; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        prompt_ready,
        "worker did not paint initial prompt; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        request_ok,
        "worker did not admit actual status Request 1; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        protected.is_ok(),
        "failed-paint Protected frame was not delivered; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        control_reader_eof
            && control_reader_eof_within_deadline
            && control_reader_residual_bytes == Some(0)
            && control_reader_error.is_none(),
        "control reader did not observe complete error-free EOF within the original deadline; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        finalization_error.is_none(),
        "failed-paint completion policy rejected natural exit; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        reader_joined && !reader_join_panicked && !reader_forced_cleanup,
        "failed-paint stdout reader required forced cleanup; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        status
            .as_ref()
            .is_some_and(|status| status.code() == Some(1)),
        "closed stderr did not terminate helper with exit1; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        !controls
            .iter()
            .any(|message| message == &serde_json::json!({"type":"paint_ack","id":1})),
        "failed presentation emitted PaintAck1; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        stdout_result
            .as_ref()
            .is_some_and(|output| output.bytes.is_empty()
                && !output.overflow
                && output.error.is_none()),
        "worker wrote stdout or failed capture; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        restored,
        "failed paint did not restore full master Termios; {}\n{metadata}",
        artifacts.path().display()
    );
    drop(data_reader);
    drop(control_reader);
    drop(data);
    drop(control);
    drop(data_listener);
    drop(control_listener);
    drop(owned_directory);
    remove_artifacts(artifacts).expect("remove successful failed-paint artifacts");
}

#[cfg(unix)]
#[test]
fn controlled_editor_full_book_preserves_parent_owned_credit_and_cancel_order() {
    use nix::pty::openpty;
    use nix::sys::termios::tcgetattr;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;

    let artifacts = artifact_dir();
    let terminal_path = artifacts.path().join("terminal.raw");
    let input_path = artifacts.path().join("stdin.raw");
    let stdout_path = artifacts.path().join("stdout.raw");
    std::fs::write(&terminal_path, []).expect("create full-book terminal receipt");
    std::fs::write(&input_path, []).expect("create full-book input receipt");
    let directory_path = Path::new("/tmp").join(format!(
        "oxurack-ui-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&directory_path).expect("create full-book IPC directory");
    std::fs::set_permissions(&directory_path, std::fs::Permissions::from_mode(0o700))
        .expect("restrict full-book IPC directory");
    let owned_directory = OwnedIpcDir(directory_path.clone());
    let data_listener = UnixListener::bind(directory_path.join("d")).expect("bind data listener");
    let control_listener =
        UnixListener::bind(directory_path.join("c")).expect("bind control listener");
    let requested_size = nix::libc::winsize {
        ws_row: 100,
        ws_col: 100,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pty = openpty(Some(&requested_size), None).expect("open full-book worker PTY");
    let baseline = tcgetattr(&pty.master).expect("read full-book master Termios");
    let slave_fd = pty.slave.as_raw_fd();
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .env("TERM", "dumb")
        .arg("--editor-worker")
        .arg(&directory_path)
        .args(["--editor-mode", "tty"])
        .stdin(Stdio::from(
            pty.slave.try_clone().expect("clone worker stdin"),
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::from(
            pty.slave.try_clone().expect("clone worker stderr"),
        ));
    // SAFETY: this self-host helper attaches its owned slave as the controlling
    // terminal; the child becomes the foreground session/process-group leader.
    unsafe {
        command.pre_exec(move || {
            if nix::libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("spawn controlled full-book editor");
    let pid = child.id() as i32;
    let argv = std::iter::once(command.get_program().to_string_lossy().into_owned())
        .chain(
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>();
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid),
        cleanup_group_after_exit: false,
        failure_receipt: Some(artifacts.path().join("child-guard-unwind.txt")),
    };
    drop(pty.slave);
    let mut metadata = format!(
        "stage=child_spawned\nargv={argv:?}\npid={pid}\nprocess_group={pid}\nmode=tty\nTERM=dumb\ngeometry=100x100\ninitial_termios={baseline:?}\n"
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record full-book child identity");
    let stdout = guard.child.stdout.take().expect("worker stdout pipe");
    let stdout_reader = thread::spawn(move || read_bounded(stdout, stdout_path));
    let stderr = guard.child.stderr.take();
    let connect_deadline = Instant::now() + Duration::from_secs(3);
    let mut data = accept_owned(&data_listener, connect_deadline).expect("accept worker data");
    let control = accept_owned(&control_listener, connect_deadline).expect("accept worker control");
    let mut data_reader = JsonFrameReader::new(data.try_clone().expect("clone data reader"))
        .expect("configure nonblocking data reader");
    let mut control_reader =
        ControlFrameReader::new(control.try_clone().expect("clone control reader"))
            .expect("configure nonblocking control reader");
    let ready = data_reader
        .require("worker Ready", Duration::from_secs(3))
        .expect("read worker Ready");
    let hello = control_reader
        .require("worker Hello", Duration::from_secs(3))
        .expect("read worker Hello");
    let ready_expected =
        serde_json::json!({"type":"ready","version":3,"process_id":pid,"mode":"tty"});
    let hello_expected =
        serde_json::json!({"type":"hello","version":3,"process_id":pid,"mode":"tty"});
    let handshake_ok = ready == ready_expected && hello == hello_expected;
    let mut control = control;
    send_json_frame(
        &mut control,
        serde_json::json!({"type":"initial_credits","count":32}),
    )
    .expect("grant the source-prescribed 32 initial credits");
    let mut terminal = Vec::new();
    pump_worker_terminal(
        &pty.master,
        stderr.as_ref(),
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(5),
    )
    .expect("wait for initial full-book prompt");

    let mut ordered_requests = Vec::new();
    let mut prompt_order_ok = true;
    for request_id in 1..=32 {
        let line = format!("get tm_main parameter_{request_id:02}");
        let request_start = terminal.len();
        record_pty_input(&input_path, line.as_bytes()).expect("record full-book command");
        record_pty_input(&input_path, b"\r").expect("record full-book Enter");
        pty_write_until(
            &pty.master,
            format!("{line}\r").as_bytes(),
            Instant::now() + Duration::from_secs(5),
        )
        .expect("write ordered full-book request");
        let request = data_reader
            .require(&format!("Request {request_id}"), Duration::from_secs(5))
            .expect("read ordered full-book Request");
        let expected = serde_json::json!({"type":"request","id":request_id,"line":line});
        let request_ok = request == expected;
        ordered_requests.push((request_id, request_ok));
        let prompt = if request_id == 32 {
            b"[busy; edit retained]> ".as_slice()
        } else {
            b"[ready]> ".as_slice()
        };
        let wait = pump_worker_terminal_until(
            &pty.master,
            stderr.as_ref(),
            &mut terminal,
            &terminal_path,
            Instant::now() + Duration::from_secs(5),
            |bytes| visible_terminal(&bytes[request_start..]).ends_with(prompt),
        );
        prompt_order_ok &= wait.is_ok();
        if !request_ok || wait.is_err() {
            break;
        }
    }

    let held_start = terminal.len();
    record_pty_input(&input_path, b"status\r").expect("record held request 33");
    pty_write_until(
        &pty.master,
        b"status\r",
        Instant::now() + Duration::from_secs(5),
    )
    .expect("type held request 33");
    let held_prompt = pump_worker_terminal_until(
        &pty.master,
        stderr.as_ref(),
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(5),
        |bytes| visible_terminal(&bytes[held_start..]).ends_with(b"[busy; edit retained]> status"),
    );
    let held_no_request = data_reader.receive(Duration::from_millis(150)).ok() == Some(None)
        && data_reader.buffer.is_empty();

    let protected1 = send_json_frame(
        &mut data,
        serde_json::json!({
            "type":"protected","id":1,"status":"ok","disposition":"completed",
            "text":"oxurack: controlled protected result 1"
        }),
    );
    let protected_start = terminal.len();
    let painted1 = pump_worker_terminal_until(
        &pty.master,
        stderr.as_ref(),
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(5),
        |bytes| {
            visible_terminal(&bytes[protected_start..])
                .windows(b"controlled protected result 1".len())
                .any(|window| window == b"controlled protected result 1")
        },
    );
    let paint_ack1 = control_reader
        .require("child PaintAck 1", Duration::from_secs(3))
        .ok();
    let first_paint_ack_ok = paint_ack1
        .as_ref()
        .is_some_and(|message| *message == serde_json::json!({"type":"paint_ack","id":1}));
    record_pty_input(&input_path, b"\r").expect("record retry Enter before parent ACK");
    let retry_before_parent_ack =
        pty_write_until(&pty.master, b"\r", Instant::now() + Duration::from_secs(3));
    let child_ack_did_not_release_credit = data_reader.receive(Duration::from_millis(150)).ok()
        == Some(None)
        && data_reader.buffer.is_empty();
    let parent_ack1 = send_json_frame(&mut control, serde_json::json!({"type":"paint_ack","id":1}));
    let retry_start = terminal.len();
    let retry_ready = pump_worker_terminal_until(
        &pty.master,
        stderr.as_ref(),
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(5),
        |bytes| visible_terminal(&bytes[retry_start..]).ends_with(b"[ready]> status"),
    );
    record_pty_input(&input_path, b"\r").expect("record retained request retry Enter");
    pty_write_until(&pty.master, b"\r", Instant::now() + Duration::from_secs(3))
        .expect("submit the exactly-once retained request");
    let request33 = data_reader
        .require("retry Request 33", Duration::from_secs(3))
        .ok();
    let request33_ok = request33.as_ref().is_some_and(|message| {
        *message == serde_json::json!({"type":"request","id":33,"line":"status"})
    });
    let no_duplicate33 = data_reader.receive(Duration::from_millis(150)).ok() == Some(None)
        && data_reader.buffer.is_empty();

    let partial_line = b"get tm_main inversion_probability";
    let partial_start = terminal.len();
    record_pty_input(&input_path, partial_line).expect("record partial full-book line");
    pty_write_until(
        &pty.master,
        partial_line,
        Instant::now() + Duration::from_secs(3),
    )
    .expect("type partial full-book line");
    let partial_painted = pump_worker_terminal_until(
        &pty.master,
        stderr.as_ref(),
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(3),
        |bytes| {
            visible_terminal(&bytes[partial_start..])
                .ends_with(b"[busy; edit retained]> get tm_main inversion_probability")
        },
    );
    record_pty_input(&input_path, b"\x03").expect("record full-book raw Ctrl-C");
    pty_write_until(
        &pty.master,
        b"\x03",
        Instant::now() + Duration::from_secs(3),
    )
    .expect("send full-book raw Ctrl-C");
    let cancel = control_reader
        .require("raw Ctrl-C Cancel", Duration::from_secs(3))
        .ok();
    let cancel_ok = cancel.as_ref().is_some_and(|message| {
        *message == serde_json::json!({"type":"cancel","reason":"frontend_ctrl_c"})
    });
    let no_request34 = data_reader.receive(Duration::from_millis(150)).ok() == Some(None)
        && data_reader.buffer.is_empty();
    let stop_admission =
        send_json_frame(&mut control, serde_json::json!({"type":"stop_admission"}));

    let mut cancellation_acks = Vec::new();
    for request_id in 2..=33 {
        let send = send_json_frame(
            &mut data,
            serde_json::json!({
                "type":"protected","id":request_id,
                "status":"cancelled_before_execution","disposition":"not_started",
                "text":format!("oxurack: controlled cancellation {request_id}")
            }),
        );
        let ack = wait_worker_frame_pumping(
            &mut control_reader,
            &pty.master,
            stderr.as_ref(),
            &mut terminal,
            &terminal_path,
            &mut guard,
            WorkerFrameWait {
                label: &format!("cancelled child PaintAck {request_id}"),
                timeout: Duration::from_secs(5),
            },
        )
        .ok();
        let ack_ok = ack.as_ref().is_some_and(|message| {
            *message == serde_json::json!({"type":"paint_ack","id":request_id})
        });
        cancellation_acks.push((request_id, send.is_ok(), ack_ok));
        if !send.is_ok() || !ack_ok {
            break;
        }
        send_json_frame(
            &mut control,
            serde_json::json!({"type":"paint_ack","id":request_id}),
        )
        .expect("release parent credit after cancellation PaintAck");
    }
    let shutdown = send_json_frame(&mut control, serde_json::json!({"type":"shutdown"}));
    let exit_deadline = Instant::now() + Duration::from_secs(8);
    let mut status = None;
    let mut pump_error = None;
    while Instant::now() < exit_deadline {
        if let Some(found) = guard
            .child
            .try_wait()
            .expect("poll full-book helper status")
        {
            status = Some(found);
            break;
        }
        if let Err(error) =
            pump_worker_terminal_once(&pty.master, stderr.as_ref(), &mut terminal, &terminal_path)
        {
            pump_error = Some(error);
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let mut reader_forced_cleanup = false;
    if !wait_thread_finished(&stdout_reader, Instant::now() + CLEANUP_LIMIT) {
        reader_forced_cleanup = true;
        guard.signal_owned_group();
        if status.is_none() {
            status = guard
                .wait_until(Instant::now() + CLEANUP_LIMIT)
                .unwrap_or_else(|error| {
                    eprintln!("protocol child cleanup wait failed: {error}");
                    None
                });
        }
        let _ = wait_thread_finished(&stdout_reader, Instant::now() + CLEANUP_LIMIT);
    }
    let stdout_joined = stdout_reader.is_finished();
    let stdout_capture = if stdout_joined {
        stdout_reader.join().ok()
    } else {
        None
    };
    let termios_after = tcgetattr(&pty.master);
    let termios_restored = termios_after
        .as_ref()
        .ok()
        .is_some_and(|after| *after == baseline);
    let group_probe = owned_process_group_exists(pid);
    metadata.push_str(&format!(
        "ready={ready:?}\nhello={hello:?}\nhandshake_ok={handshake_ok}\nprogress_epochs={:?}\nordered_requests={ordered_requests:?}\nprompt_order_ok={prompt_order_ok}\nheld_start={held_start}\nheld_prompt={held_prompt:?}\nheld_no_request={held_no_request}\nprotected1={protected1:?}\npainted1={painted1:?}\npaint_ack1={paint_ack1:?}\nfirst_paint_ack_ok={first_paint_ack_ok}\nretry_before_parent_ack={retry_before_parent_ack:?}\nchild_ack_did_not_release_credit={child_ack_did_not_release_credit}\nparent_ack1={parent_ack1:?}\nretry_ready={retry_ready:?}\nrequest33={request33:?}\nrequest33_ok={request33_ok}\nno_duplicate33={no_duplicate33}\npartial_painted={partial_painted:?}\ncancel={cancel:?}\ncancel_ok={cancel_ok}\nno_request34={no_request34}\nstop_admission={stop_admission:?}\ncancellation_acks={cancellation_acks:?}\nshutdown={shutdown:?}\nstatus={status:?}\npump_error={pump_error:?}\nreader_forced_cleanup={reader_forced_cleanup}\nstdout_joined={stdout_joined}\nstdout_capture={stdout_capture:?}\ntermios_after={termios_after:?}\ntermios_restored={termios_restored}\nowned_group_after_exit={group_probe:?}\nterminal_bytes={}\n",
        control_reader.progress_epochs,
        terminal.len()
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record full-book outcome before assertions");

    assert!(
        handshake_ok,
        "worker handshake mismatch; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        !control_reader.progress_epochs.is_empty(),
        "renderer progress frames were not observed; {metadata}"
    );
    assert_eq!(
        ordered_requests.len(),
        32,
        "full-book request count; {metadata}"
    );
    assert!(
        ordered_requests.iter().all(|(_, ok)| *ok),
        "request order/payload mismatch; {metadata}"
    );
    assert!(
        prompt_order_ok,
        "full-book prompt sequence mismatch; {metadata}"
    );
    assert!(
        held_prompt.is_ok() && held_no_request,
        "33rd line was not held without ID advance; {metadata}"
    );
    assert!(
        protected1.is_ok() && painted1.is_ok(),
        "protected outcome 1 did not paint; {metadata}"
    );
    assert!(first_paint_ack_ok, "child PaintAck 1 missing; {metadata}");
    assert!(
        retry_before_parent_ack.is_ok() && child_ack_did_not_release_credit,
        "child ACK alone restored parent-owned credit; {metadata}"
    );
    assert!(
        parent_ack1.is_ok() && retry_ready.is_ok() && request33_ok && no_duplicate33,
        "parent ACK did not enable exactly one retained Request 33; {metadata}"
    );
    assert!(
        partial_painted.is_ok() && cancel_ok && no_request34,
        "raw Ctrl-C did not cancel the partial line before Request 34; {metadata}"
    );
    assert!(
        stop_admission.is_ok(),
        "could not stop admission; {metadata}"
    );
    assert_eq!(
        cancellation_acks.len(),
        32,
        "pending full-book outcomes; {metadata}"
    );
    assert!(
        cancellation_acks
            .iter()
            .all(|(_, sent, acked)| *sent && *acked),
        "not every cancellation outcome was painted and ACKed; {metadata}"
    );
    assert!(
        shutdown.is_ok(),
        "could not request helper shutdown; {metadata}"
    );
    assert!(
        pump_error.is_none(),
        "terminal pump failed: {pump_error:?}; {metadata}"
    );
    assert!(
        status
            .as_ref()
            .is_some_and(|status| status.code() == Some(0)),
        "helper did not exit naturally with code0; {metadata}"
    );
    assert!(
        stdout_joined && !reader_forced_cleanup,
        "stdout reader required forced cleanup; {metadata}"
    );
    assert!(
        stdout_capture
            .as_ref()
            .is_some_and(|capture| capture.bytes.is_empty()
                && !capture.overflow
                && capture.error.is_none()),
        "controlled TTY helper wrote stdout or had incomplete capture; {metadata}"
    );
    assert!(
        termios_restored,
        "controlled helper did not restore full master Termios; {metadata}"
    );
    assert_eq!(
        group_probe,
        Ok(false),
        "controlled helper process group remained or was unobservable; {metadata}"
    );

    drop(data_reader);
    drop(control_reader);
    drop(data);
    drop(control);
    drop(data_listener);
    drop(control_listener);
    drop(stderr);
    drop(owned_directory);
    remove_artifacts(artifacts).expect("remove successful full-book artifacts");
}

#[cfg(unix)]
#[test]
fn controlled_editor_child_sigint_sends_urgent_cancel_without_admitting_partial_line() {
    use nix::pty::openpty;
    use nix::sys::termios::tcgetattr;
    use nix::unistd::Pid;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;

    let artifacts = artifact_dir();
    let terminal_path = artifacts.path().join("terminal.raw");
    let input_path = artifacts.path().join("stdin.raw");
    let stdout_path = artifacts.path().join("stdout.raw");
    std::fs::write(&terminal_path, []).expect("create terminal receipt");
    std::fs::write(&input_path, []).expect("create stdin receipt");
    let directory_path = Path::new("/tmp").join(format!(
        "oxurack-ui-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&directory_path).expect("create owned editor IPC directory");
    std::fs::set_permissions(&directory_path, std::fs::Permissions::from_mode(0o700))
        .expect("restrict owned editor IPC directory");
    let owned_directory = OwnedIpcDir(directory_path.clone());
    let data_listener = UnixListener::bind(directory_path.join("d")).expect("bind data listener");
    let control_listener =
        UnixListener::bind(directory_path.join("c")).expect("bind control listener");
    let size = nix::libc::winsize {
        ws_row: 100,
        ws_col: 100,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pty = openpty(Some(&size), None).expect("open controlled editor PTY");
    let baseline = tcgetattr(&pty.master).expect("read baseline master Termios");
    let slave_fd = pty.slave.as_raw_fd();
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .env("TERM", "dumb")
        .arg("--editor-worker")
        .arg(&directory_path)
        .args(["--editor-mode", "tty"])
        .stdin(Stdio::from(
            pty.slave.try_clone().expect("clone editor stdin"),
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::from(
            pty.slave.try_clone().expect("clone editor stderr"),
        ));
    // SAFETY: this test-owned child becomes a session leader and attaches
    // the owned slave PTY as its controlling terminal before exec.
    unsafe {
        command.pre_exec(move || {
            if nix::libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("spawn controlled SIGINT editor");
    let pid = child.id() as i32;
    let argv = std::iter::once(command.get_program().to_string_lossy().into_owned())
        .chain(
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>();
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid),
        cleanup_group_after_exit: false,
        failure_receipt: Some(artifacts.path().join("child-guard-unwind.txt")),
    };
    drop(pty.slave);
    let mut metadata = format!(
        "stage=child_spawned\nargv={argv:?}\npid={pid}\nprocess_group={pid}\nmode=tty\nTERM=dumb\ngeometry=100x100\ninitial_termios={baseline:?}\n"
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record child ownership before fallible setup");
    let session = nix::unistd::getsid(Some(Pid::from_raw(pid)));
    let process_group = nix::unistd::getpgid(Some(Pid::from_raw(pid)));
    metadata.push_str(&format!(
        "observed_session={session:?}\nobserved_group={process_group:?}\n"
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record child session and group");
    let stdout = guard.child.stdout.take().expect("editor stdout pipe");
    let stdout_reader = thread::spawn(move || read_bounded(stdout, stdout_path));
    let stdout_stderr = None;
    let connect_deadline = Instant::now() + Duration::from_secs(3);
    let mut data = accept_owned(&data_listener, connect_deadline).expect("accept editor data");
    let control = accept_owned(&control_listener, connect_deadline).expect("accept editor control");
    let mut data_reader = JsonFrameReader::new(data.try_clone().expect("clone data reader"))
        .expect("configure nonblocking data reader");
    let mut control_reader =
        ControlFrameReader::new(control.try_clone().expect("clone control reader"))
            .expect("configure nonblocking control reader");
    let ready = data_reader
        .require("SIGINT Ready", Duration::from_secs(3))
        .expect("read SIGINT Ready");
    let hello = control_reader
        .require("SIGINT Hello", Duration::from_secs(3))
        .expect("read SIGINT Hello");
    let handshake_ok = ready
        == serde_json::json!({"type":"ready","version":3,"process_id":pid,"mode":"tty"})
        && hello == serde_json::json!({"type":"hello","version":3,"process_id":pid,"mode":"tty"});
    let mut control = control;
    let credits = send_json_frame(
        &mut control,
        serde_json::json!({"type":"initial_credits","count":32}),
    );
    let mut terminal = Vec::new();
    let prompt = pump_worker_terminal_until(
        &pty.master,
        stdout_stderr.as_ref(),
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(5),
        |bytes| visible_terminal(bytes).ends_with(b"[ready]> "),
    );
    let status_write = pty_write_until(
        &pty.master,
        b"status\r",
        Instant::now() + Duration::from_secs(5),
    );
    let request = if prompt.is_ok() && status_write.is_ok() {
        data_reader
            .require("SIGINT Request 1", Duration::from_secs(3))
            .ok()
    } else {
        None
    };
    let request_ok = request.as_ref().is_some_and(|message| {
        *message == serde_json::json!({"type":"request","id":1,"line":"status"})
    });
    let partial = b"set tm_main inversion_probability 0.";
    let partial_write = if request_ok {
        pty_write_until(
            &pty.master,
            partial,
            Instant::now() + Duration::from_secs(3),
        )
    } else {
        Err("partial mutation withheld because Request 1 was not admitted".to_owned())
    };
    let child_sigint = if partial_write.is_ok() {
        nix::sys::signal::kill(Pid::from_raw(pid), nix::sys::signal::Signal::SIGINT)
            .map_err(|error| error.to_string())
    } else {
        Err("child SIGINT withheld because partial input was not written".to_owned())
    };
    let cancel = if child_sigint.is_ok() {
        control_reader
            .require("urgent child SIGINT Cancel", Duration::from_secs(3))
            .ok()
    } else {
        None
    };
    let cancel_ok = cancel.as_ref().is_some_and(|message| {
        *message == serde_json::json!({"type":"cancel","reason":"frontend_sigint"})
    });
    let no_request2 = data_reader.receive(Duration::from_millis(150)).ok() == Some(None)
        && data_reader.buffer.is_empty();
    let raw_ctrl_c = if cancel_ok {
        pty_write_until(
            &pty.master,
            b"\x03",
            Instant::now() + Duration::from_secs(3),
        )
    } else {
        Err("raw Ctrl-C withheld because urgent Cancel was absent".to_owned())
    };
    let marker = "oxurack: child SIGINT protected result";
    let protected = if raw_ctrl_c.is_ok() {
        send_json_frame(
            &mut data,
            serde_json::json!({
                "type":"protected","id":1,"status":"ok","disposition":"completed","text":marker
            }),
        )
        .map_err(|error| error.to_string())
    } else {
        Err("protected outcome withheld because raw Ctrl-C failed".to_owned())
    };
    let marker_start = terminal.len();
    let painted = if protected.is_ok() {
        pump_worker_terminal_until(
            &pty.master,
            stdout_stderr.as_ref(),
            &mut terminal,
            &terminal_path,
            Instant::now() + Duration::from_secs(5),
            |bytes| {
                visible_terminal(&bytes[marker_start..])
                    .windows(marker.len())
                    .any(|window| window == marker.as_bytes())
            },
        )
    } else {
        Err("protected marker withheld because its frame was not sent".to_owned())
    };
    let paint_ack = if painted.is_ok() {
        control_reader
            .require("PaintAck 1 after visible marker", Duration::from_secs(3))
            .ok()
    } else {
        None
    };
    let paint_ack_ok = paint_ack
        .as_ref()
        .is_some_and(|message| *message == serde_json::json!({"type":"paint_ack","id":1}));
    let parent_ack = if paint_ack_ok {
        send_json_frame(&mut control, serde_json::json!({"type":"paint_ack","id":1}))
            .map_err(|error| error.to_string())
    } else {
        Err("parent PaintAck withheld until child ACK and visible marker".to_owned())
    };
    let no_request_after_cancel = data_reader.receive(Duration::from_millis(150)).ok()
        == Some(None)
        && data_reader.buffer.is_empty();
    let shutdown = if parent_ack.is_ok() && no_request2 && no_request_after_cancel {
        send_json_frame(&mut control, serde_json::json!({"type":"shutdown"}))
            .map_err(|error| error.to_string())
    } else {
        Err("Shutdown withheld because cancellation/admission oracle failed".to_owned())
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut status = None;
    let mut pump_error = None;
    while Instant::now() < deadline {
        match guard.child.try_wait() {
            Ok(Some(found)) => {
                status = Some(found);
                break;
            }
            Ok(None) => {}
            Err(error) => {
                pump_error = Some(error.to_string());
                break;
            }
        }
        if let Err(error) = pump_worker_terminal_once(
            &pty.master,
            stdout_stderr.as_ref(),
            &mut terminal,
            &terminal_path,
        ) {
            pump_error = Some(error);
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let mut forced_reader_cleanup = false;
    if !wait_thread_finished(&stdout_reader, Instant::now() + CLEANUP_LIMIT) {
        forced_reader_cleanup = true;
        guard.signal_owned_group();
        if status.is_none() {
            status = guard
                .wait_until(Instant::now() + CLEANUP_LIMIT)
                .unwrap_or_else(|error| {
                    eprintln!("protocol child reader-cleanup wait failed: {error}");
                    None
                });
        }
        let _ = wait_thread_finished(&stdout_reader, Instant::now() + CLEANUP_LIMIT);
    }
    let stdout_joined = stdout_reader.is_finished();
    let stdout_capture = if stdout_joined {
        stdout_reader.join().ok()
    } else {
        None
    };
    let termios_after = tcgetattr(&pty.master);
    let termios_restored = termios_after
        .as_ref()
        .ok()
        .is_some_and(|after| *after == baseline);
    let group_after = owned_process_group_exists(pid);
    metadata.push_str(&format!(
        "ready={ready:?}\nhello={hello:?}\nhandshake_ok={handshake_ok}\ncredits={credits:?}\nprompt={prompt:?}\nstatus_write={status_write:?}\nrequest={request:?}\nrequest_ok={request_ok}\npartial_write={partial_write:?}\nchild_sigint={child_sigint:?}\ncancel={cancel:?}\ncancel_ok={cancel_ok}\nno_request2={no_request2}\nraw_ctrl_c={raw_ctrl_c:?}\nprotected={protected:?}\npainted={painted:?}\npaint_ack={paint_ack:?}\nparent_ack={parent_ack:?}\nno_request_after_cancel={no_request_after_cancel}\nshutdown={shutdown:?}\nstatus={status:?}\npump_error={pump_error:?}\nforced_reader_cleanup={forced_reader_cleanup}\nstdout_joined={stdout_joined}\nstdout_capture={stdout_capture:?}\ntermios_after={termios_after:?}\ntermios_restored={termios_restored}\nowned_group_after_exit={group_after:?}\nterminal_bytes={}\n",
        terminal.len()
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record child SIGINT outcome before assertions");

    assert!(handshake_ok, "worker handshake mismatch; {metadata}");
    assert!(credits.is_ok(), "initial credits failed; {metadata}");
    assert!(prompt.is_ok(), "worker prompt missing; {metadata}");
    assert!(request_ok, "Request 1 was not admitted; {metadata}");
    assert!(
        partial_write.is_ok(),
        "partial line was not typed; {metadata}"
    );
    assert!(
        child_sigint.is_ok(),
        "child SIGINT was not delivered; {metadata}"
    );
    assert!(
        cancel_ok,
        "child SIGINT did not send urgent Cancel; {metadata}"
    );
    assert!(
        no_request2,
        "partial line became Request 2 after child SIGINT; {metadata}"
    );
    assert!(raw_ctrl_c.is_ok(), "repeated raw Ctrl-C failed; {metadata}");
    assert!(protected.is_ok(), "Protected 1 frame failed; {metadata}");
    assert!(
        painted.is_ok(),
        "unique Protected 1 marker was not painted; {metadata}"
    );
    assert!(paint_ack_ok, "child PaintAck 1 missing; {metadata}");
    assert!(parent_ack.is_ok(), "parent credit ACK failed; {metadata}");
    assert!(
        no_request_after_cancel,
        "cancelled line was later admitted; {metadata}"
    );
    assert!(shutdown.is_ok(), "graceful Shutdown failed; {metadata}");
    assert!(
        pump_error.is_none(),
        "terminal pump failed: {pump_error:?}; {metadata}"
    );
    assert!(
        status
            .as_ref()
            .is_some_and(|status| status.code() == Some(0)),
        "worker did not exit naturally with code 0; {metadata}"
    );
    assert!(
        stdout_joined && !forced_reader_cleanup,
        "stdout reader needed forced cleanup; {metadata}"
    );
    assert!(
        stdout_capture
            .as_ref()
            .is_some_and(|capture| capture.bytes.is_empty()
                && !capture.overflow
                && capture.error.is_none()),
        "stdout was not complete and empty; {metadata}"
    );
    assert!(
        termios_restored,
        "master Termios was not restored; {metadata}"
    );
    assert_eq!(
        group_after,
        Ok(false),
        "owned worker group remained; {metadata}"
    );
    drop(control);
    drop(data);
    drop(data_listener);
    drop(control_listener);
    drop(owned_directory);
    remove_artifacts(artifacts).expect("remove child SIGINT evidence after assertions");
}

#[cfg(unix)]
#[test]
fn controlled_editor_healthy_fatal_is_rendered_before_natural_cleanup() {
    use nix::pty::openpty;
    use nix::sys::termios::tcgetattr;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;

    let artifacts = artifact_dir();
    let terminal_path = artifacts.path().join("terminal.raw");
    let input_path = artifacts.path().join("stdin.raw");
    let stdout_path = artifacts.path().join("stdout.raw");
    std::fs::write(&terminal_path, []).expect("create Fatal terminal receipt");
    std::fs::write(&input_path, []).expect("create Fatal input receipt");
    let directory_path = Path::new("/tmp").join(format!(
        "oxurack-ui-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&directory_path).expect("create Fatal IPC directory");
    std::fs::set_permissions(&directory_path, std::fs::Permissions::from_mode(0o700))
        .expect("restrict Fatal IPC directory");
    let owned_directory = OwnedIpcDir(directory_path.clone());
    let data_listener = UnixListener::bind(directory_path.join("d")).expect("bind Fatal data");
    let control_listener =
        UnixListener::bind(directory_path.join("c")).expect("bind Fatal control");
    let requested_size = nix::libc::winsize {
        ws_row: 100,
        ws_col: 100,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pty = openpty(Some(&requested_size), None).expect("open Fatal worker PTY");
    let baseline = tcgetattr(&pty.master).expect("read Fatal baseline Termios");
    let slave_fd = pty.slave.as_raw_fd();
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .env("TERM", "dumb")
        .arg("--editor-worker")
        .arg(&directory_path)
        .args(["--editor-mode", "tty"])
        .stdin(Stdio::from(
            pty.slave.try_clone().expect("clone Fatal stdin"),
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::from(
            pty.slave.try_clone().expect("clone Fatal stderr"),
        ));
    // SAFETY: the helper owns this controlling PTY session and process group.
    unsafe {
        command.pre_exec(move || {
            if nix::libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().expect("spawn controlled Fatal editor");
    let pid = child.id() as i32;
    let argv = std::iter::once(command.get_program().to_string_lossy().into_owned())
        .chain(
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>();
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid),
        cleanup_group_after_exit: false,
        failure_receipt: Some(artifacts.path().join("child-guard-unwind.txt")),
    };
    drop(pty.slave);
    let mut metadata = format!(
        "stage=child_spawned\nargv={argv:?}\npid={pid}\nprocess_group={pid}\nmode=tty\nTERM=dumb\ngeometry=100x100\ninitial_termios={baseline:?}\n"
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record Fatal child identity");
    let stdout = guard.child.stdout.take().expect("Fatal stdout pipe");
    let stdout_reader = thread::spawn(move || read_bounded(stdout, stdout_path));
    let connect_deadline = Instant::now() + Duration::from_secs(3);
    let data = accept_owned(&data_listener, connect_deadline).expect("accept Fatal data");
    let mut control =
        accept_owned(&control_listener, connect_deadline).expect("accept Fatal control");
    let mut data_reader = JsonFrameReader::new(data.try_clone().expect("clone Fatal data reader"))
        .expect("configure Fatal data reader");
    let mut control_reader =
        ControlFrameReader::new(control.try_clone().expect("clone Fatal control reader"))
            .expect("configure Fatal control reader");
    let ready = data_reader
        .require("Fatal worker Ready", Duration::from_secs(3))
        .expect("read Fatal worker Ready");
    let hello = control_reader
        .require("Fatal worker Hello", Duration::from_secs(3))
        .expect("read Fatal worker Hello");
    let handshake_ok = ready
        == serde_json::json!({"type":"ready","version":3,"process_id":pid,"mode":"tty"})
        && hello == serde_json::json!({"type":"hello","version":3,"process_id":pid,"mode":"tty"});
    send_json_frame(
        &mut control,
        serde_json::json!({"type":"initial_credits","count":32}),
    )
    .expect("grant Fatal initial credits");
    let mut terminal = Vec::new();
    pump_worker_terminal(
        &pty.master,
        None,
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_secs(5),
    )
    .expect("wait for Fatal helper prompt");
    let reason = "CDC-CORRECTION03-HEALTHY-FATAL-REASON";
    let fatal_send = send_json_frame(
        &mut control,
        serde_json::json!({"type":"fatal","reason":reason}),
    );
    let shutdown_send = send_json_frame(&mut control, serde_json::json!({"type":"shutdown"}));
    let exit_deadline = Instant::now() + Duration::from_secs(8);
    let mut status = None;
    let mut pump_error = None;
    while Instant::now() < exit_deadline {
        if let Some(found) = guard.child.try_wait().expect("poll Fatal status") {
            status = Some(found);
            break;
        }
        if let Err(error) =
            pump_worker_terminal_once(&pty.master, None, &mut terminal, &terminal_path)
        {
            pump_error = Some(error);
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let fatal_rendered = pump_worker_terminal_until(
        &pty.master,
        None,
        &mut terminal,
        &terminal_path,
        Instant::now() + Duration::from_millis(250),
        |bytes| {
            visible_terminal(bytes)
                .windows(reason.len())
                .any(|window| window == reason.as_bytes())
        },
    );
    let mut reader_forced_cleanup = false;
    if !wait_thread_finished(&stdout_reader, Instant::now() + CLEANUP_LIMIT) {
        reader_forced_cleanup = true;
        guard.signal_owned_group();
        if status.is_none() {
            status = guard
                .wait_until(Instant::now() + CLEANUP_LIMIT)
                .unwrap_or_else(|error| {
                    eprintln!("protocol child forced-cleanup wait failed: {error}");
                    None
                });
        }
        let _ = wait_thread_finished(&stdout_reader, Instant::now() + CLEANUP_LIMIT);
    }
    let stdout_joined = stdout_reader.is_finished();
    let stdout_capture = if stdout_joined {
        stdout_reader.join().ok()
    } else {
        None
    };
    let termios_after = tcgetattr(&pty.master);
    let termios_restored = termios_after
        .as_ref()
        .ok()
        .is_some_and(|after| *after == baseline);
    let group_probe = owned_process_group_exists(pid);
    metadata.push_str(&format!(
        "ready={ready:?}\nhello={hello:?}\nhandshake_ok={handshake_ok}\nprogress_epochs={:?}\nfatal_reason={reason}\nfatal_send={fatal_send:?}\nshutdown_send={shutdown_send:?}\nfatal_rendered={fatal_rendered:?}\nstatus={status:?}\npump_error={pump_error:?}\nreader_forced_cleanup={reader_forced_cleanup}\nstdout_joined={stdout_joined}\nstdout_capture={stdout_capture:?}\ntermios_after={termios_after:?}\ntermios_restored={termios_restored}\nowned_group_after_exit={group_probe:?}\nterminal_bytes={}\n",
        control_reader.progress_epochs,
        terminal.len()
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record healthy Fatal outcome before assertions");
    assert!(handshake_ok, "Fatal handshake failed; {metadata}");
    assert!(
        fatal_send.is_ok() && shutdown_send.is_ok(),
        "Fatal/shutdown control frame failed; {metadata}"
    );
    assert!(
        fatal_rendered.is_ok(),
        "healthy Fatal reason was not rendered; {metadata}"
    );
    assert!(
        pump_error.is_none(),
        "Fatal terminal pump failed; {metadata}"
    );
    assert!(
        status
            .as_ref()
            .is_some_and(|status| status.code() == Some(1)),
        "healthy Fatal did not exit1; {metadata}"
    );
    assert!(
        stdout_joined && !reader_forced_cleanup,
        "Fatal stdout reader required forced cleanup; {metadata}"
    );
    assert!(
        stdout_capture
            .as_ref()
            .is_some_and(|capture| capture.bytes.is_empty()
                && !capture.overflow
                && capture.error.is_none()),
        "healthy Fatal wrote stdout or capture was incomplete; {metadata}"
    );
    assert!(
        termios_restored,
        "healthy Fatal did not restore full Termios; {metadata}"
    );
    assert_eq!(
        group_probe,
        Ok(false),
        "healthy Fatal group remained/unobservable; {metadata}"
    );

    drop(data_reader);
    drop(control_reader);
    drop(data);
    drop(control);
    drop(data_listener);
    drop(control_listener);
    drop(owned_directory);
    remove_artifacts(artifacts).expect("remove successful Fatal artifacts");
}

#[cfg(unix)]
fn foreground_no_result_pressure_case(combined_stdout: bool) {
    use nix::unistd::{Pid, getpgid, getsid};

    let patch = resource("turing-machine-midi.ron");
    let label = if combined_stdout {
        "combined held terminal and stdout with no result"
    } else {
        "held terminal with no result"
    };
    let mut run = HostedPtySession::spawn_with_no_result_pressure(&patch, label, combined_stdout);
    assert!(run.terminal_prefilled);
    assert_eq!(run.stdout_prefilled, combined_stdout);
    assert!(
        run.captured.is_empty(),
        "host read terminal prefill before rack exit"
    );
    assert!(!run.prefilled_terminal.is_empty());
    assert_eq!(run.prefilled_stdout.is_empty(), !combined_stdout);

    let host = Pid::from_raw(run.host_pid as i32);
    let rack = Pid::from_raw(run.rack_pid as i32);
    let host_sid = getsid(Some(host));
    let host_group = getpgid(Some(host));
    let rack_sid = getsid(Some(rack));
    let rack_group = getpgid(Some(rack));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let startup_deadline = run.started_at + Duration::from_secs(2);
    let mut child_inventory;
    let mut children_raw;
    let mut workers;
    let mut startup_poll_error = None;
    loop {
        (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
            .unwrap_or_else(|error| panic!("startup process inventory failed: {error}"));
        let have_both = workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
            && workers
                .iter()
                .any(|row| row.command.contains("--trace-worker"));
        if have_both || Instant::now() >= startup_deadline {
            break;
        }
        match owned_process_exists(run.rack_pid) {
            Ok(true) => thread::sleep(Duration::from_millis(10)),
            Ok(false) => break,
            Err(error) => {
                startup_poll_error = Some(error);
                break;
            }
        }
    }
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &children_raw.stdout,
    )
    .expect("preserve no-result editor and trace process inventory");
    let topology_ok = host_sid.ok() == Some(host)
        && host_group.ok() == Some(host)
        && rack_sid.ok() == Some(host)
        && rack_group.ok() == Some(host)
        && foreground.ok() == Some(host)
        && run.rack_pid != run.host_pid
        && startup_poll_error.is_none()
        && child_inventory.status.success()
        && children_raw.status.success()
        && worker_dirs.iter().all(Option::is_some)
        && workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
        && workers
            .iter()
            .any(|row| row.command.contains("--trace-worker"));
    run.metadata.push_str(&format!(
        "host_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nworkers={workers:?}\nworker_dirs={worker_dirs:?}\nstartup_poll_error={startup_poll_error:?}\nstartup_elapsed={:?}\nterminal_prefill_bytes={}\nstdout_prefill_bytes={}\nfirst_terminal_read=after-rack-exit\nfirst_stdout_read=after-rack-exit\n",
        run.started_at.elapsed(),
        run.prefilled_terminal.len(),
        run.prefilled_stdout.len(),
    ));

    assert!(
        topology_ok,
        "no-result setup failed to observe actual editor and trace workers: {}",
        run.metadata
    );
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register actual no-result workers before recovery observation");
    let cleanup = observe_hosted_cleanup_with_pty_pump(
        &mut run,
        &helper_pids,
        &worker_dirs,
        "foreground no-result recovery with unread prefilled streams",
        false,
    );
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt).expect("serialize no-result cleanup witness"),
    )
    .expect("preserve no-result cleanup observer receipt");
    let status_deadline = run.started_at + Duration::from_secs(4);
    let rack_status = run
        .wait_for_rack_status_until(status_deadline, false)
        .expect("wait for bounded no-result rack exit without reading held streams");
    let rack_elapsed = run.started_at.elapsed();
    run.metadata.push_str(&format!(
        "cleanup_witness={}\ncleanup_poll_error={:?}\nrack_status={rack_status:?}\nrack_elapsed={rack_elapsed:?}\n",
        cleanup.witness, cleanup.poll_error,
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve no-result status before releasing held streams");
    assert!(
        topology_ok,
        "no-result case lost foreground-host topology: {}",
        run.metadata
    );
    assert!(
        cleanup.witness,
        "no-result case missed rack-live helper/Termios cleanup witness"
    );
    assert!(
        cleanup.poll_error.is_none(),
        "no-result observer failed: {:?}",
        cleanup.poll_error
    );
    assert_eq!(
        rack_status.code,
        Some(1),
        "no-result recovery did not exit1"
    );
    assert_eq!(rack_status.signal, None, "no-result rack was signaled");
    assert!(!rack_status.success);
    assert!(
        rack_elapsed <= Duration::from_secs(4),
        "no-result recovery exceeded four seconds: {rack_elapsed:?}"
    );
    assert!(
        run.captured.is_empty(),
        "terminal bytes were consumed before rack exit: {} bytes",
        run.captured.len()
    );

    run.release_stdout_reader();
    let (receipt_text, receipt) = run
        .wait_for_rack_receipt_unread()
        .expect("capture no-result rack exit and stdout receipt");
    run.metadata
        .push_str(&format!("rack_receipt={receipt_text}\n"));
    assert_eq!(receipt.code, Some(1));
    assert_eq!(receipt.stdout_reader_started, Some(true));
    assert_eq!(receipt.stdout_reader_completed, Some(true));
    assert_eq!(receipt.stdout_reader_joined, Some(true));
    assert_eq!(receipt.stdout_overflow, Some(false));
    assert_eq!(receipt.stdout_error, None);
    let stdout_path = run.artifacts.path().join("product-midi.stdout.raw");
    let actual_stdout = std::fs::read(&stdout_path).expect("read captured no-result stdout");
    if combined_stdout {
        assert!(
            actual_stdout.starts_with(&run.prefilled_stdout),
            "combined-output stdout lost exact held prefill prefix"
        );
    } else {
        assert!(
            actual_stdout.is_empty(),
            "idle no-result case wrote MIDI stdout bytes"
        );
    }
    run.release_after_observer();
    let terminal_raw = std::fs::read(&run.raw_path).expect("read post-exit PTY capture");
    assert!(
        terminal_raw.starts_with(&run.prefilled_terminal),
        "terminal did not retain exact held prefill prefix through rack exit"
    );
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(owned_group_empty, "foreground host group retained members");
    let retained = run.retain_artifacts(if combined_stdout {
        "shutdown-combined-no-result"
    } else {
        "shutdown-no-result"
    });
    println!(
        "foreground no-result {}: host/rack/workers={}/{}/{workers:?}, terminal prefill={} bytes, stdout prefill={} bytes, no pre-exit reads, rack exit1 in {rack_elapsed:?}, live cleanup={}, terminal prefix={}, stdout bytes={}, host/termios/group={:?}/{:?}/{}, evidence={}",
        if combined_stdout {
            "combined"
        } else {
            "terminal-only"
        },
        run.host_pid,
        run.rack_pid,
        run.prefilled_terminal.len(),
        run.prefilled_stdout.len(),
        cleanup.witness,
        terminal_raw.starts_with(&run.prefilled_terminal),
        actual_stdout.len(),
        run.host_status,
        run.termios_restored,
        owned_group_empty,
        retained.display(),
    );
    run.cleanup()
        .expect("remove successful no-result artifacts");
}

#[cfg(unix)]
#[test]
fn foreground_no_result_stall_recovers_with_terminal_unread() {
    foreground_no_result_pressure_case(false);
}

#[cfg(unix)]
#[test]
fn foreground_no_result_stall_preserves_combined_output_prefixes() {
    foreground_no_result_pressure_case(true);
}

#[cfg(unix)]
#[test]
fn foreground_partial_edit_and_raw_interrupt_recover_under_terminal_pressure() {
    use nix::unistd::{Pid, getpgid, getsid};
    use std::os::unix::fs::OpenOptionsExt;

    let patch = resource("turing-machine-midi.ron");
    let mut run = HostedPtySession::spawn(
        &patch,
        "partial command then raw ETX under PTY output pressure",
    );
    run.wait_prompt().expect("wait for real rack ready prompt");
    let host = Pid::from_raw(run.host_pid as i32);
    let rack = Pid::from_raw(run.rack_pid as i32);
    let host_sid = getsid(Some(host));
    let host_group = getpgid(Some(host));
    let rack_sid = getsid(Some(rack));
    let rack_group = getpgid(Some(rack));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("owned process query failed: {error}"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &children_raw.stdout,
    )
    .expect("preserve raw-interrupt worker inventory");
    let topology_ok = host_sid.ok() == Some(host)
        && host_group.ok() == Some(host)
        && rack_sid.ok() == Some(host)
        && rack_group.ok() == Some(host)
        && foreground.ok() == Some(host)
        && run.rack_pid != run.host_pid
        && child_inventory.status.success()
        && children_raw.status.success()
        && worker_dirs.iter().all(Option::is_some)
        && workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
        && workers
            .iter()
            .any(|row| row.command.contains("--trace-worker"));
    run.metadata.push_str(&format!(
        "host_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nworkers={workers:?}\nworker_dirs={worker_dirs:?}\nproduct_slave_blocking={}\n",
        run.product_slave_blocking,
    ));
    assert!(
        topology_ok,
        "raw-interrupt case lost foreground host/workers: {}",
        run.metadata
    );
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register actual raw-interrupt workers before setup");

    let getter_start = run.captured.len();
    run.send(b"get tm_main inversion_probability\r")
        .expect("request initial fixture getter");
    run.wait_for(|bytes| {
        bytes[getter_start..]
            .windows(b"tm_main.inversion_probability=0.125".len())
            .any(|window| window == b"tm_main.inversion_probability=0.125")
    })
    .expect("observe current MIDI fixture q=0.125");
    run.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[getter_start..]))
        .expect("wait for fresh ready prompt after initial getter");

    let watch_start = run.captured.len();
    run.send(b"watch on\r").expect("enable observation watch");
    run.wait_for(|bytes| {
        bytes[watch_start..]
            .windows(b"observation watch on".len())
            .any(|window| window == b"observation watch on")
            && empty_ready_prompt_is_current(&bytes[watch_start..])
    })
    .expect("observe watch ACK and a new ready prompt");

    let partial_start = run.captured.len();
    run.send(b"set tm_main inversion_probability 0.9")
        .expect("type an unfinished parameter edit");
    run.wait_for(|bytes| {
        bytes[partial_start..]
            .windows(b"0.9".len())
            .any(|window| window == b"0.9")
    })
    .expect("observe the unsubmitted partial edit");
    let partial_visible = visible_terminal(&run.captured[partial_start..]);
    assert!(
        !partial_visible
            .windows(b"tm_main.inversion_probability=0.9".len())
            .any(|window| window == b"tm_main.inversion_probability=0.9"),
        "partial set line was submitted before the pressure trigger"
    );

    let harness_slave = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(nix::libc::O_NOCTTY | nix::libc::O_NONBLOCK)
        .open(&run.slave_path)
        .expect("open an independent nonblocking PTY slave description");
    // SAFETY: F_GETFL reads flags from this owned harness slave descriptor.
    let harness_flags = unsafe { nix::libc::fcntl(harness_slave.as_raw_fd(), nix::libc::F_GETFL) };
    assert!(
        harness_flags >= 0 && harness_flags & nix::libc::O_NONBLOCK != 0,
        "fresh harness slave is not nonblocking: flags={harness_flags}"
    );
    let terminal_prefill = prefill_pty_fd(harness_slave.as_raw_fd(), b'F')
        .expect("fill output queue through fresh slave file description");
    assert!(!terminal_prefill.is_empty());
    std::fs::write(
        run.artifacts.path().join("terminal.prefill.raw"),
        &terminal_prefill,
    )
    .expect("preserve exact partial-interrupt output prefill");
    drop(harness_slave);
    run.metadata.push_str(&format!(
        "partial_edit={:?}\nterminal_pressure_bytes={}\nharness_slave_flags={harness_flags}\nproduct_slave_blocking={}\ninterrupt_input=x then raw-03\n",
        String::from_utf8_lossy(&partial_visible),
        terminal_prefill.len(),
        run.product_slave_blocking,
    ));

    let pressure_started = Instant::now();
    let pressure_deadline = pressure_started + Duration::from_secs(4);
    run.send(b"x")
        .expect("send frozen raw-interrupt prefix byte");
    run.send(&[0x03])
        .expect("send raw ETX byte without newline");
    let cleanup = observe_hosted_cleanup_until(
        &mut run,
        &helper_pids,
        &worker_dirs,
        "partial line and raw ETX with terminal output queue held",
        false,
        pressure_deadline,
    );
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt)
            .expect("serialize raw-interrupt cleanup witness"),
    )
    .expect("preserve raw-interrupt observer receipt");
    let rack_status = run
        .wait_for_rack_status_until(pressure_deadline, false)
        .expect("wait for raw-interrupt rack exit without draining held PTY");
    let elapsed = pressure_started.elapsed();
    run.metadata.push_str(&format!(
        "cleanup_witness={}\ncleanup_poll_error={:?}\nrack_status={rack_status:?}\npressure_elapsed={elapsed:?}\n",
        cleanup.witness, cleanup.poll_error,
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve raw-interrupt rack status before release");
    assert!(
        cleanup.witness,
        "raw-interrupt missed live helper/Termios cleanup witness"
    );
    assert!(
        cleanup.poll_error.is_none(),
        "raw-interrupt observer failed: {:?}",
        cleanup.poll_error
    );
    assert_eq!(
        rack_status.code,
        Some(1),
        "raw-interrupt recovery did not exit1"
    );
    assert_eq!(rack_status.signal, None, "raw-interrupt rack was signaled");
    assert!(
        elapsed <= Duration::from_secs(4),
        "raw-interrupt exceeded four seconds: {elapsed:?}"
    );

    let (receipt_text, receipt) = run
        .wait_for_rack_receipt_unread()
        .expect("capture raw-interrupt rack receipt without reading terminal");
    run.metadata
        .push_str(&format!("rack_receipt={receipt_text}\n"));
    assert_eq!(receipt.code, Some(1));
    assert_eq!(receipt.stdout_reader_completed, Some(true));
    assert_eq!(receipt.stdout_reader_joined, Some(true));
    assert_eq!(receipt.stdout_overflow, Some(false));
    assert_eq!(receipt.stdout_error, None);
    let stdout = std::fs::read(run.artifacts.path().join("product-midi.stdout.raw"))
        .expect("read raw-interrupt MIDI stdout capture");
    assert!(
        stdout.is_empty(),
        "raw-interrupt no-result case emitted MIDI bytes"
    );
    run.release_after_observer();
    let terminal = std::fs::read(&run.raw_path).expect("read post-exit raw-interrupt PTY bytes");
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(
        owned_group_empty,
        "raw-interrupt foreground group retained members"
    );
    let retained = run.retain_artifacts("shutdown-partial-raw03");
    println!(
        "partial/raw-byte recovery: host/rack/workers={}/{}/{workers:?}, q getter=0.125, watch ACK observed, unsubmitted edit retained, fresh-slave prefill={} bytes, blocking product slave={}, sent x then raw03, no PTY read during recovery, rack exit1 at {elapsed:?}, live cleanup={}, terminal bytes after release={}, MIDI bytes={}, host/Termios/group={:?}/{:?}/{}, evidence={}",
        run.host_pid,
        run.rack_pid,
        terminal_prefill.len(),
        run.product_slave_blocking,
        cleanup.witness,
        terminal.len(),
        stdout.len(),
        run.host_status,
        run.termios_restored,
        owned_group_empty,
        retained.display(),
    );
    run.cleanup()
        .expect("remove successful raw-interrupt artifacts");
}

#[cfg(unix)]
fn queued_terminal_output(master: &OwnedFd) -> io::Result<i32> {
    let mut queued = 0;
    // SAFETY: TIOCOUTQ writes one integer to the live PTY master descriptor.
    let result = unsafe { nix::libc::ioctl(master.as_raw_fd(), nix::libc::TIOCOUTQ, &mut queued) };
    if result == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(queued)
    }
}

#[cfg(unix)]
#[test]
fn foreground_host_direct_sigint_recovers_idle_blocked_editor() {
    use nix::unistd::{Pid, getpgid, getsid};

    let patch = resource("turing-machine-midi.ron");
    let mut run = HostedPtySession::spawn(&patch, "idle foreground-host parent-only SIGINT");
    let ready = run.wait_prompt();
    let terminal_capture_before_pressure = run.captured.len();
    let host_pid = Pid::from_raw(run.host_pid as i32);
    let rack_pid = Pid::from_raw(run.rack_pid as i32);
    let host_sid = getsid(Some(host_pid));
    let host_group = getpgid(Some(host_pid));
    let rack_sid = getsid(Some(rack_pid));
    let rack_group = getpgid(Some(rack_pid));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("owned process query failed: {error}"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    let topology_ok = matches!(ready, Ok(PtyWait::Predicate))
        && host_sid.ok() == Some(host_pid)
        && host_group.ok() == Some(host_pid)
        && rack_sid.ok() == Some(host_pid)
        && rack_group.ok() == Some(host_pid)
        && foreground.ok() == Some(host_pid)
        && run.rack_pid != run.host_pid
        && child_inventory.status.success()
        && children_raw.status.success()
        && workers.len() == 2
        && worker_dirs.iter().all(Option::is_some);
    run.metadata.push_str(&format!(
        "ready={ready:?}\nhost_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nworkers={workers:?}\nworker_dirs={worker_dirs:?}\n"
    ));
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register idle helpers before blocked-output stimulus");

    run.send(b"help\r")
        .expect("write help before withholding PTY reads");
    let queue_deadline = Instant::now() + Duration::from_millis(800);
    let mut queued = 0;
    while queued < 1024 && Instant::now() < queue_deadline {
        queued = queued_terminal_output(&run.master).expect("query TIOCOUTQ");
        thread::sleep(Duration::from_millis(10));
    }
    let queue_before = queued_terminal_output(&run.master).expect("record pre-cancel TIOCOUTQ");
    thread::sleep(Duration::from_millis(100));
    let queue_after = queued_terminal_output(&run.master).expect("record stable TIOCOUTQ");
    run.metadata.push_str(&format!(
        "help_write=ok\nqueue_before={queue_before}\nqueue_after={queue_after}\nterminal_capture_before_pressure={terminal_capture_before_pressure}\nterminal_read_after_pressure_before_rack_exit=false\n"
    ));
    assert!(
        topology_ok,
        "idle foreground-host topology: {}",
        run.metadata
    );
    assert!(
        queue_before >= 1024 && queue_after == queue_before,
        "PTY output queue did not reach and hold the threshold: {queue_before}->{queue_after}"
    );
    assert!(
        run.guard
            .child
            .try_wait()
            .expect("query rack before SIGINT")
            .is_none(),
        "rack exited before direct parent-only SIGINT"
    );
    for pid in &helper_pids {
        assert!(
            owned_process_exists(*pid).is_ok_and(|exists| exists),
            "registered helper {pid} was absent before direct SIGINT"
        );
    }

    let recovery_deadline = Instant::now() + Duration::from_secs(4);
    let observer_ticket = run
        .arm_cleanup_observation(
            "idle direct rack SIGINT under blocked stderr",
            recovery_deadline,
        )
        .expect("arm parent-live observer before direct SIGINT");
    nix::sys::signal::kill(rack_pid, nix::sys::signal::Signal::SIGINT)
        .expect("send SIGINT only to the rack process");
    let cancel_at = Instant::now();
    let cleanup = run.wait_cleanup_observation(&observer_ticket, recovery_deadline, false);
    let rack_status = run
        .wait_for_rack_status_until(recovery_deadline, false)
        .expect("wait for rack SIGINT recovery without reading terminal output");
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt)
            .expect("serialize idle direct-SIGINT cleanup observations"),
    )
    .expect("preserve idle parent-live cleanup witness");
    let elapsed = cancel_at.elapsed();
    run.metadata.push_str(&format!(
        "rack_status={rack_status:?}\ncleanup_witness={}\ncleanup_poll_error={:?}\nelapsed_since_sigint={elapsed:?}\n",
        cleanup.witness, cleanup.poll_error
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve direct-SIGINT rack result before release");
    assert!(
        cleanup.witness,
        "missing rack-live helper/path/Termios bracket"
    );
    assert!(
        cleanup.poll_error.is_none(),
        "cleanup observer: {:?}",
        cleanup.poll_error
    );
    assert_eq!(rack_status.code, Some(1));
    assert_eq!(rack_status.signal, None);
    assert!(!rack_status.success);
    assert!(elapsed >= Duration::from_millis(150));
    assert_eq!(
        run.captured.len(),
        terminal_capture_before_pressure,
        "PTY output was drained after the queue-pressure stimulus"
    );

    let (receipt_text, receipt) = run
        .wait_for_rack_receipt_unread()
        .expect("capture exit receipt without terminal pump");
    run.metadata
        .push_str(&format!("rack_receipt={receipt_text}\n"));
    run.release_after_observer();
    let stdout = std::fs::read(run.artifacts.path().join("product-midi.stdout.raw"))
        .expect("read idle direct-SIGINT MIDI output after exit");
    run.metadata.push_str(&format!(
        "stdout_bytes={}\nfinal_host_status={:?}\ntermios_restored={:?}\n",
        stdout.len(),
        run.host_status,
        run.termios_restored
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve direct-SIGINT final status");
    assert_eq!(receipt.stdout_reader_started, Some(true));
    assert_eq!(receipt.stdout_reader_completed, Some(true));
    assert_eq!(receipt.stdout_reader_joined, Some(true));
    assert_eq!(receipt.stdout_overflow, Some(false));
    assert_eq!(receipt.stdout_error, None);
    assert!(stdout.is_empty(), "idle recovery emitted MIDI bytes");
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(run.metadata.contains("owned_group_empty=true"));
    let retained = run.retain_artifacts("idle-direct-sigint");
    println!(
        "idle foreground-host recovery: host/rack={}/{}, workers={workers:?}, TIOCOUTQ={queue_before}->{queue_after}, direct rack SIGINT exit1, live cleanup={}, elapsed={elapsed:?}, empty MIDI, host/Termios={:?}/{:?}, evidence={}",
        run.host_pid,
        run.rack_pid,
        cleanup.witness,
        run.host_status,
        run.termios_restored,
        retained.display()
    );
    run.cleanup()
        .expect("remove successful idle direct-SIGINT artifacts");
}

#[cfg(unix)]
#[test]
fn public_closed_midi_reader_reaps_workers_and_restores_terminal_before_parent_exit() {
    let patch = resource("turing-machine-midi.ron");
    let mut run = HostedPtySession::spawn_with_closed_stdout(
        &patch,
        "public closed MIDI stdout reader under foreground host",
    );
    assert!(
        run.closed_stdout,
        "test host did not close the product stdout reader"
    );
    run.wait_prompt().expect("wait for real rack ready prompt");
    let expected_host = nix::unistd::Pid::from_raw(run.host_pid as i32);
    let host_sid = nix::unistd::getsid(Some(expected_host));
    let host_group = nix::unistd::getpgid(Some(expected_host));
    let rack_sid = nix::unistd::getsid(Some(nix::unistd::Pid::from_raw(run.rack_pid as i32)));
    let rack_group = nix::unistd::getpgid(Some(nix::unistd::Pid::from_raw(run.rack_pid as i32)));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("owned process query failed: {error}"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &children_raw.stdout,
    )
    .expect("preserve hosted closed-reader worker inventory");
    let topology_ok = host_sid.ok() == Some(expected_host)
        && host_group.ok() == Some(expected_host)
        && rack_sid.ok() == Some(expected_host)
        && rack_group.ok() == Some(expected_host)
        && foreground.ok() == Some(expected_host)
        && run.rack_pid != run.host_pid
        && child_inventory.status.success()
        && children_raw.status.success()
        && worker_dirs.iter().all(Option::is_some)
        && workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
        && workers
            .iter()
            .any(|row| row.command.contains("--trace-worker"));
    run.metadata.push_str(&format!(
        "stdout_reader=closed before rack spawn\nhost_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nworkers={workers:?}\nworker_dirs={worker_dirs:?}\n",
    ));
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register closed-reader workers before play stimulus");
    run.send(b"set clock_main bpm 1000.0\r")
        .expect("set bounded fast clock");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.bpm=1000".len())
            .any(|window| window == b"clock_main.bpm=1000")
    })
    .expect("observe fast clock update");
    run.send(b"set clock_main ppqn 30\r")
        .expect("set bounded fast clock ppqn");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.ppqn=30".len())
            .any(|window| window == b"clock_main.ppqn=30")
    })
    .expect("observe fast clock ppqn update");
    run.send(b"play\r").expect("play with stdout reader closed");
    run.wait_for(|bytes| {
        bytes
            .windows(b"playing from sample 0".len())
            .any(|window| window == b"playing from sample 0")
    })
    .expect("observe play admission before the first MIDI write");
    let cleanup = observe_hosted_cleanup(
        &mut run,
        &helper_pids,
        &worker_dirs,
        "closed stdout reader failure",
    );
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt)
            .expect("serialize closed-reader cleanup witness"),
    )
    .expect("preserve hosted closed-reader observer receipt");
    let (receipt_text, receipt) = run
        .wait_for_rack_receipt()
        .expect("capture explicit closed-reader rack exit");
    let terminal = trace_failure_report(&run.captured).to_ascii_lowercase();
    run.metadata.push_str(&format!(
        "cleanup_witness={}\ncleanup_poll_error={:?}\nrack_receipt={receipt_text}\nterminal={terminal}\n",
        cleanup.witness,
        cleanup.poll_error,
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve closed-reader exit before host release");
    assert!(
        topology_ok,
        "closed-reader case lost foreground-host topology: {}",
        run.metadata
    );
    assert!(
        cleanup.witness,
        "closed-reader shutdown omitted rack-live cleanup witness"
    );
    assert!(
        cleanup.poll_error.is_none(),
        "closed-reader PTY observation failed: {:?}",
        cleanup.poll_error
    );
    assert_eq!(
        receipt.code,
        Some(1),
        "closed stdout reader did not produce explicit exit1"
    );
    assert_eq!(receipt.signal, None, "closed-reader product was signaled");
    assert_eq!(receipt.stdout_reader_started, Some(false));
    assert_eq!(receipt.stdout_reader_completed, None);
    assert_eq!(receipt.stdout_reader_joined, None);
    assert!(
        !terminal.contains("panic"),
        "closed stdout reader rendered a panic: {terminal}"
    );
    assert!(
        !run.artifacts
            .path()
            .join("product-midi.stdout.raw")
            .exists()
    );
    run.release_stdout_reader();
    run.release_after_observer();
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(owned_group_empty, "foreground host group retained members");
    let retained = run.retain_artifacts("trace-closed-reader");
    println!(
        "closed-reader public route: host={} rack={} workers={workers:?}, rack exit=1, parent-live cleanup={}, panic=false, reader started=false, host={:?}, termios={:?}, evidence={}",
        run.host_pid,
        run.rack_pid,
        cleanup.witness,
        run.host_status,
        run.termios_restored,
        retained.display(),
    );
    run.cleanup()
        .expect("remove successful closed-reader artifacts");
}

#[cfg(unix)]
fn actual_worker_death_case(kind: &str) {
    assert!(matches!(kind, "editor" | "trace"));
    let patch = resource("turing-machine-midi.ron");
    let mut run = PtySession::spawn(
        &[OsString::from("--patch"), OsString::from(patch.as_os_str())],
        &[("OXURACK_RACK_LIVE_TEST_POST_REAP_MS", "150")],
        &format!("public {kind} worker death"),
    );
    let prompt = run.wait_prompt();
    let parent_pid = run.guard.child.id();
    let (child_snapshot, process_snapshot, workers) = scoped_child_processes(parent_pid)
        .unwrap_or_else(|error| panic!("worker-death process inventory failed: {error}"));
    std::fs::write(
        run.artifacts.path().join("children-before-play.ps.raw"),
        &process_snapshot.stdout,
    )
    .expect("preserve worker process snapshot");
    let editor = workers
        .iter()
        .find(|row| row.command.contains("--editor-worker"));
    let trace = workers
        .iter()
        .find(|row| row.command.contains("--trace-worker"));
    let worker_dirs = [
        editor.and_then(|row| worker_directory(&row.command, "--editor-worker")),
        trace.and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    let victim_pid = match kind {
        "editor" => editor.map(|row| row.pid),
        "trace" => trace.map(|row| row.pid),
        _ => unreachable!(),
    };
    run.metadata.push_str(&format!(
        "startup_prompt={prompt:?}\npgrep_exit={:?}\nps_exit={:?}\nchildren_before_play={workers:?}\nworker_dirs={worker_dirs:?}\nvictim_kind={kind}\nvictim_pid={victim_pid:?}\n",
        child_snapshot.status,
        process_snapshot.status,
    ));
    std::fs::write(run.artifacts.path().join("process.txt"), &run.metadata)
        .expect("record direct worker identities before assertions");

    let setup = (|| {
        prompt?;
        if !child_snapshot.status.success() || !process_snapshot.status.success() {
            return Err(format!(
                "scoped process inventory failed: pgrep={:?}, ps={:?}",
                child_snapshot.status, process_snapshot.status
            ));
        }
        if editor.is_none() || trace.is_none() || worker_dirs.iter().any(Option::is_none) {
            return Err(format!(
                "expected actual editor and trace workers, saw {workers:?}"
            ));
        }
        run.send(b"set clock_main bpm 1000.0\r")?;
        run.wait_for(|bytes| {
            bytes
                .windows(b"clock_main.bpm=1000".len())
                .any(|w| w == b"clock_main.bpm=1000")
        })?;
        run.send(b"set clock_main ppqn 30\r")?;
        run.wait_for(|bytes| {
            bytes
                .windows(b"clock_main.ppqn=30".len())
                .any(|w| w == b"clock_main.ppqn=30")
        })?;
        run.send(b"play\r")?;
        run.wait_for(|bytes| {
            bytes
                .windows(b"playing from sample 0".len())
                .any(|w| w == b"playing from sample 0")
        })?;
        Ok(())
    })();
    let before_kill = Instant::now();
    let kill_result = match victim_pid {
        Some(pid) => {
            // SAFETY: pid was read from the direct-child snapshot of this exact owned rack,
            // and its command line carries the requested worker mode.
            let result = unsafe { nix::libc::kill(pid as i32, nix::libc::SIGKILL) };
            if result == 0 {
                Ok(())
            } else {
                Err(io::Error::last_os_error().to_string())
            }
        }
        None => Err("requested worker PID was absent".to_owned()),
    };
    run.metadata.push_str(&format!(
        "play_setup={setup:?}\nkill_result={kill_result:?}\n"
    ));

    let mut parent_live_cleanup = false;
    let mut observation_attempts = Vec::new();
    let mut observation_error = None;
    let witness_deadline = Instant::now() + Duration::from_secs(3);
    while setup.is_ok() && kill_result.is_ok() && Instant::now() < witness_deadline {
        let started = wall_clock_epoch_ms();
        let before = run.guard.child.try_wait();
        let helper_probes = workers
            .iter()
            .map(|row| (row.pid, owned_process_exists(row.pid)))
            .collect::<Vec<_>>();
        let path_probes = worker_dirs
            .iter()
            .map(|path| path.as_ref().map(|path| (path.clone(), path.try_exists())))
            .collect::<Vec<_>>();
        let current = nix::sys::termios::tcgetattr(&run.master);
        let after = run.guard.child.try_wait();
        let helpers_absent = helper_probes.len() == 2
            && helper_probes
                .iter()
                .all(|(_, probe)| matches!(probe, Ok(false)));
        let paths_absent = path_probes.len() == 2
            && path_probes.iter().all(|probe| {
                probe
                    .as_ref()
                    .is_some_and(|(_, exists)| matches!(exists, Ok(false)))
            });
        let restored = current
            .as_ref()
            .is_ok_and(|current| *current == run.baseline);
        let before_live = matches!(&before, Ok(None));
        let after_live = matches!(&after, Ok(None));
        let witness = cleanup_bracket_witness(
            before_live,
            after_live,
            helpers_absent,
            paths_absent,
            restored,
        );
        observation_attempts.push(serde_json::json!({
            "started_epoch_ms": started,
            "finished_epoch_ms": wall_clock_epoch_ms(),
            "owner_pid": parent_pid,
            "rack_pid": parent_pid,
            "rack_child_before": format!("{before:?}"),
            "rack_child_after": format!("{after:?}"),
            "rack_live_before": before_live,
            "rack_live_after": after_live,
            "helper_probes": helper_probes.iter().map(|(pid, probe)| serde_json::json!({"pid": pid, "signal_zero": format!("{probe:?}"), "absent": matches!(probe, Ok(false))})).collect::<Vec<_>>(),
            "paths": path_probes.iter().map(|probe| match probe {
                Some((path, result)) => serde_json::json!({"path": path, "try_exists": format!("{result:?}"), "absent": matches!(result, Ok(false))}),
                None => serde_json::json!({"error": "worker path was missing"}),
            }).collect::<Vec<_>>(),
            "baseline_termios": format!("{:?}", run.baseline),
            "current_termios": format!("{current:?}"),
            "termios_equal": restored,
            "witness": witness,
        }));
        if witness {
            parent_live_cleanup = true;
            break;
        }
        if !after_live {
            break;
        }
        if let Err(error) = fixed_duration_pump(run.pump_for(Duration::from_millis(5))) {
            observation_error = Some(error);
            break;
        }
    }
    let observation_attempt_count = observation_attempts.len();
    let observation_receipt = serde_json::json!({
        "origin": "direct-owner worker-death cleanup",
        "deadline_ms": 3000,
        "attempt_count": observation_attempt_count,
        "witness": parent_live_cleanup,
        "poll_error": observation_error,
        "attempts": observation_attempts,
    });
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&observation_receipt)
            .expect("serialize direct-owner cleanup witness"),
    )
    .expect("preserve direct-owner cleanup observation");
    run.metadata.push_str(&format!(
        "parent_live_cleanup={parent_live_cleanup}\nobserver_poll_error={observation_error:?}\nobserver_attempt_count={observation_attempt_count}\n"
    ));
    run.finish_without_quit_expect_exit_code(1);
    let status = run.finished_status;
    let restored_after_exit = run.termios_restored;
    run.metadata.push_str(&format!(
        "final_exit={status:?}\ntermios_restored_after_exit={restored_after_exit:?}\nelapsed_ms={:.1}\n",
        before_kill.elapsed().as_secs_f64() * 1000.0,
    ));
    std::fs::write(run.artifacts.path().join("process.txt"), &run.metadata)
        .expect("preserve worker-death outcome before assertions");

    assert!(
        setup.is_ok(),
        "worker death setup failed; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        kill_result.is_ok(),
        "owned worker signal failed; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        parent_live_cleanup,
        "worker death did not reap helpers/paths and restore terminal while parent remained live; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        status
            .as_ref()
            .is_some_and(|status| status.code() == Some(1)),
        "actual worker death did not produce exit 1; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        restored_after_exit == Some(true),
        "full terminal state was not restored after worker-death reap; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    println!(
        "public {kind} worker death: parent_pid={parent_pid}, editor_pid={:?}, trace_pid={:?}, signaled_{kind}_pid={victim_pid:?}, parent_live_cleanup={parent_live_cleanup}, worker_dirs={worker_dirs:?}, exit={status:?}, termios_after_exit={restored_after_exit:?}, elapsed_ms={:.1}",
        editor.map(|row| row.pid),
        trace.map(|row| row.pid),
        before_kill.elapsed().as_secs_f64() * 1000.0,
    );
    run.cleanup()
        .expect("remove successful worker-death artifacts");
}

#[cfg(unix)]
#[test]
fn public_editor_worker_death_reaps_and_restores_terminal() {
    actual_worker_death_case("editor");
}

#[cfg(unix)]
#[test]
fn public_trace_worker_death_reaps_and_restores_terminal() {
    actual_worker_death_case("trace");
}

#[cfg(unix)]
fn worker_directory(command: &str, flag: &str) -> Option<PathBuf> {
    let tokens = command.split_whitespace().collect::<Vec<_>>();
    let index = tokens.iter().position(|token| *token == flag)?;
    tokens.get(index + 1).map(PathBuf::from)
}

#[cfg(unix)]
fn decode_owned_group_probe(result: Result<(), nix::errno::Errno>) -> Result<bool, String> {
    match result {
        Ok(()) => Ok(true),
        Err(nix::errno::Errno::ESRCH) => Ok(false),
        Err(error) => Err(format!("signal-zero owned process-group probe: {error}")),
    }
}

#[cfg(unix)]
fn owned_process_group_exists(group: i32) -> Result<bool, String> {
    decode_owned_group_probe(nix::sys::signal::killpg(
        nix::unistd::Pid::from_raw(group),
        None,
    ))
}

#[cfg(unix)]
fn owned_process_exists(pid: u32) -> Result<bool, String> {
    decode_owned_group_probe(nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(pid as i32),
        None,
    ))
}

#[cfg(unix)]
#[test]
fn owned_group_probe_distinguishes_absent_present_and_unobservable() {
    use nix::errno::Errno;

    assert_eq!(decode_owned_group_probe(Ok(())), Ok(true));
    assert_eq!(decode_owned_group_probe(Err(Errno::ESRCH)), Ok(false));
    assert!(decode_owned_group_probe(Err(Errno::EPERM)).is_err());
}

#[cfg(unix)]
#[test]
fn hosted_metadata_write_failure_reaps_only_its_owned_rack_group() {
    use nix::pty::openpty;
    use std::os::unix::process::{CommandExt, ExitStatusExt};

    let artifacts = artifact_dir();
    let metadata_path = artifacts.path().join("missing-parent/product.meta.raw");
    let failure_receipt_path = artifacts.path().join("metadata-failure.receipt");
    let start_receipt_path = artifacts.path().join("control.start.txt");
    let pty_raw_path = artifacts.path().join("control.pty.raw");
    std::fs::write(&pty_raw_path, []).expect("create control PTY raw capture");
    let patch = resource("turing-machine-midi.ron");
    let requested_size = nix::libc::winsize {
        ws_row: 100,
        ws_col: 100,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pty = openpty(Some(&requested_size), None).expect("open 100x100 metadata-failure PTY");
    let slave_fd = pty.slave.as_raw_fd();
    let executable = std::env::current_exe().expect("locate Rust test binary");
    let argv = [
        "--exact",
        "owned_pty_host_adapter",
        "--ignored",
        "--nocapture",
    ];
    let mut command = Command::new(&executable);
    command
        .args(argv)
        .env("OXURACK_TEST_HOST_METADATA", &metadata_path)
        .env("OXURACK_TEST_HOST_PATCH", &patch)
        .env("OXURACK_TEST_HOST_FAIL_METADATA", "yes")
        .env("OXURACK_TEST_HOST_FAILURE_RECEIPT", &failure_receipt_path)
        .env("OXURACK_TEST_HOST_STDOUT_MODE", "drain")
        .env("TERM", "xterm-256color")
        .stdin(Stdio::from(
            pty.slave.try_clone().expect("clone control PTY stdin"),
        ))
        .stdout(Stdio::null())
        .stderr(Stdio::from(
            pty.slave.try_clone().expect("clone control PTY stderr"),
        ));
    // SAFETY: the test owns this foreground session and its controlling PTY.
    unsafe {
        command.pre_exec(move || {
            if nix::libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            if nix::libc::tcsetpgrp(slave_fd, nix::libc::getpgrp()) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command
        .spawn()
        .expect("spawn owned host for metadata-failure cleanup control");
    drop(command);
    let host_pid = child.id();
    let mut guard = ChildGuard {
        child,
        process_group: Some(host_pid as i32),
        cleanup_group_after_exit: true,
        failure_receipt: Some(artifacts.path().join("panic-cleanup.txt")),
    };
    drop(pty.slave);
    let start_receipt = format!(
        "stage=host_spawned\nexecutable={}\nargv={:?}\nhost_pid={host_pid}\nhost_pgid={host_pid}\npty_rows=100\npty_cols=100\nmetadata_path={}\nfailure_receipt_path={}\npty_raw_path={}\nmode=metadata-write-failure;stdout=drain;TERM=xterm-256color\n",
        executable.display(),
        argv,
        metadata_path.display(),
        failure_receipt_path.display(),
        pty_raw_path.display(),
    );
    std::fs::write(&start_receipt_path, &start_receipt)
        .expect("durably record host identity and invocation before waiting");
    let mut pty_output = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(4);
    let pty_outcome = pty_capture_until(
        &pty.master,
        &mut guard,
        &mut pty_output,
        &pty_raw_path,
        |_| false,
        deadline,
    );
    let mut wait_error = None;
    let mut host_status = match pty_outcome {
        Ok(PtyWait::Exited(status)) => Some(status),
        Ok(PtyWait::Closed) => guard.wait_until(deadline).unwrap_or_else(|error| {
            wait_error = Some(error.to_string());
            None
        }),
        Ok(PtyWait::Predicate) => None,
        Err(ref error) => {
            wait_error = Some(error.clone());
            None
        }
    };
    if host_status.is_none() {
        guard.signal_owned_group();
        host_status = guard
            .wait_until(Instant::now() + CLEANUP_LIMIT)
            .unwrap_or_else(|error| {
                wait_error.get_or_insert_with(|| error.to_string());
                None
            });
    }
    let failure_receipt = std::fs::read_to_string(&failure_receipt_path);
    let failure_text = failure_receipt.as_deref().unwrap_or("");
    let rack_pid = failure_receipt
        .as_deref()
        .unwrap_or("")
        .lines()
        .find_map(|line| line.strip_prefix("rack_pid=")?.parse::<u32>().ok());
    let absence_deadline = Instant::now() + Duration::from_secs(2);
    let mut absence_attempts = Vec::new();
    let (group_probe, rack_probe) = loop {
        let group = owned_process_group_exists(host_pid as i32);
        let rack = rack_pid.map(owned_process_exists);
        absence_attempts.push(format!("group={group:?};rack={rack:?}"));
        if group == Ok(false) && rack == Some(Ok(false)) {
            break (group, rack);
        }
        if Instant::now() >= absence_deadline {
            break (group, rack);
        }
        thread::sleep(Duration::from_millis(10));
    };
    let report = format!(
        "start_receipt={start_receipt}\npty_outcome={pty_outcome:?}\npty_wait_error={wait_error:?}\npty_bytes={}\nhost_status={host_status:?}\nhost_signal={:?}\nowned_group_probe={group_probe:?}\nrack_pid={rack_pid:?}\nrack_pid_probe={rack_probe:?}\nworker_pids=unobserved\nabsence_attempts={absence_attempts:?}\nrack_exit_status=unobserved\npost-kill_termios=unobserved\nfailure_receipt={failure_receipt:?}\n",
        pty_output.len(),
        host_status.as_ref().and_then(|status| status.signal()),
    );
    std::fs::write(artifacts.path().join("control.process.txt"), &report)
        .expect("preserve metadata-failure cleanup outcome");
    let retained = artifact_dir();
    for name in [
        "control.start.txt",
        "control.pty.raw",
        "control.process.txt",
        "metadata-failure.receipt",
    ] {
        let source = artifacts.path().join(name);
        if source.is_file() {
            std::fs::copy(&source, retained.path().join(name))
                .expect("retain metadata-failure control evidence");
        }
    }
    println!(
        "metadata failure control receipt: temp={} retained={} report={report}",
        artifacts.path().display(),
        retained.path().display(),
    );
    let host_status = host_status.expect("metadata-failure host exits within bounded cleanup");
    assert_eq!(host_status.signal(), Some(nix::libc::SIGKILL));
    assert!(
        wait_error.is_none(),
        "bounded PTY wait failed: {wait_error:?}"
    );
    assert!(
        failure_receipt.is_ok(),
        "adapter receipt missing: {failure_receipt:?}"
    );
    assert!(failure_text.contains(&format!("host_pid={host_pid}")));
    assert!(failure_text.contains(&format!("owned_group={host_pid}")));
    assert!(failure_text.contains("worker_pids=unobserved"));
    assert!(failure_text.contains("metadata_error=Err("));
    assert_eq!(
        rack_probe,
        Some(Ok(false)),
        "metadata-failure rack PID remained live"
    );
    assert_eq!(
        group_probe,
        Ok(false),
        "metadata-failure owned group remained"
    );
    println!(
        "host metadata-write failure control: host/rack={host_pid}/{rack_pid:?}, host signal=SIGKILL from owned-group guard, rack/group absent, workers unobserved; rack exit/Termios unobserved, evidence={}",
        retained.display(),
    );
    guard.disarm_group_cleanup();
    remove_artifacts(artifacts).expect("remove successful metadata-failure temp artifacts");
}

#[cfg(unix)]
fn hosted_worker_death_case(kind: &str) {
    use nix::unistd::{Pid, getpgid, getsid};
    assert!(matches!(kind, "editor" | "trace"));
    let patch = resource("turing-machine-midi.ron");
    let mut run = HostedPtySession::spawn(&patch, &format!("hosted public {kind} worker death"));
    let host_sid = getsid(Some(Pid::from_raw(run.host_pid as i32)));
    let host_group = getpgid(Some(Pid::from_raw(run.host_pid as i32)));
    let rack_sid = getsid(Some(Pid::from_raw(run.rack_pid as i32)));
    let rack_group = getpgid(Some(Pid::from_raw(run.rack_pid as i32)));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let prompt = run.wait_prompt();
    let (child_snapshot, process_snapshot, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("hosted worker process inventory failed: {error}"));
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &process_snapshot.stdout,
    )
    .expect("preserve actual rack child inventory");
    let editor = workers
        .iter()
        .find(|row| row.command.contains("--editor-worker"));
    let trace = workers
        .iter()
        .find(|row| row.command.contains("--trace-worker"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        editor.and_then(|row| worker_directory(&row.command, "--editor-worker")),
        trace.and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    let victim_pid = match kind {
        "editor" => editor.map(|row| row.pid),
        "trace" => trace.map(|row| row.pid),
        _ => unreachable!(),
    };
    run.metadata.push_str(&format!(
        "host_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground_pgid={foreground:?}\nrack_prompt={prompt:?}\npgrep_exit={:?}\nps_exit={:?}\nrack_workers={workers:?}\nworker_dirs={worker_dirs:?}\nvictim_kind={kind}\nvictim_pid={victim_pid:?}\n",
        child_snapshot.status,
        process_snapshot.status,
    ));

    let setup = (|| {
        prompt?;
        let expected_host_pgid = Pid::from_raw(run.host_pid as i32);
        if host_sid.ok() != Some(expected_host_pgid)
            || host_group.ok() != Some(expected_host_pgid)
            || rack_sid.ok() != Some(expected_host_pgid)
            || rack_group.ok() != Some(expected_host_pgid)
            || foreground.ok() != Some(expected_host_pgid)
            || run.rack_pid == run.host_pid
        {
            return Err(format!(
                "host/rack session, process-group, or foreground relationship differed: host={}/{} rack={}/{} foreground={foreground:?}",
                run.host_pid, run.host_pid, run.rack_pid, run.rack_pid
            ));
        }
        if !child_snapshot.status.success() || !process_snapshot.status.success() {
            return Err(format!(
                "rack child inventory failed: pgrep={:?}, ps={:?}",
                child_snapshot.status, process_snapshot.status
            ));
        }
        if editor.is_none() || trace.is_none() || worker_dirs.iter().any(Option::is_none) {
            return Err(format!(
                "expected direct editor and trace workers, saw {workers:?}"
            ));
        }
        run.register_cleanup_observation(&helper_pids, &worker_dirs)?;
        run.send(b"set clock_main bpm 1000.0\r")?;
        run.wait_for(|bytes| {
            bytes
                .windows(b"clock_main.bpm=1000".len())
                .any(|w| w == b"clock_main.bpm=1000")
        })?;
        run.send(b"set clock_main ppqn 30\r")?;
        run.wait_for(|bytes| {
            bytes
                .windows(b"clock_main.ppqn=30".len())
                .any(|w| w == b"clock_main.ppqn=30")
        })?;
        run.send(b"play\r")?;
        run.wait_for(|bytes| {
            bytes
                .windows(b"playing from sample 0".len())
                .any(|w| w == b"playing from sample 0")
        })?;
        Ok(())
    })();
    let kill_result = match victim_pid {
        Some(pid) => {
            // SAFETY: pid was recorded as a direct child of this exact rack PID,
            // and its command line identifies the requested owned worker.
            let result = unsafe { nix::libc::kill(pid as i32, nix::libc::SIGKILL) };
            if result == 0 {
                Ok(())
            } else {
                Err(io::Error::last_os_error().to_string())
            }
        }
        None => Err("requested worker PID was absent".to_owned()),
    };
    run.metadata.push_str(&format!(
        "play_setup={setup:?}\nkill_result={kill_result:?}\n"
    ));

    let cleanup = if setup.is_ok() && kill_result.is_ok() {
        observe_hosted_cleanup_until(
            &mut run,
            &helper_pids,
            &worker_dirs,
            "after owned editor/trace worker signal",
            true,
            Instant::now() + Duration::from_secs(3),
        )
    } else {
        HostedCleanupObservation {
            receipt: serde_json::json!({
                "origin": "after owned editor/trace worker signal",
                "witness": false,
                "terminal_error": "worker setup or signal failed before cleanup observation",
                "attempt_count": 0,
            }),
            witness: false,
            poll_error: Some("worker setup or signal failed before observation".to_owned()),
        }
    };
    let observer_bytes = serde_json::to_vec_pretty(&cleanup.receipt)
        .expect("serialize owner-local cleanup observation");
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        &observer_bytes,
    )
    .expect("preserve bounded timestamped observer attempts");
    run.metadata.push_str(&format!(
        "rack_parent_live_cleanup={}\nobserver_poll_error={:?}\nobserver_receipt={} bytes\n",
        cleanup.witness,
        cleanup.poll_error,
        observer_bytes.len(),
    ));
    let rack_receipt_result = run.wait_for_rack_receipt();
    run.metadata
        .push_str(&format!("rack_receipt_result={rack_receipt_result:?}\n"));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve hosted worker-death result before assertions");

    assert!(
        setup.is_ok(),
        "hosted worker death setup failed; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        kill_result.is_ok(),
        "targeted worker signal failed; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        cleanup.witness,
        "rack did not reap workers/paths and restore terminal while rack remained live; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        cleanup.poll_error.is_none(),
        "PTY polling failed during cleanup observation: {:?}",
        cleanup.poll_error
    );
    let (_, rack_exit) = rack_receipt_result.as_ref().expect("bounded rack receipt");
    assert_eq!(
        rack_exit.code,
        Some(1),
        "rack exit code; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert_eq!(
        rack_exit.signal,
        None,
        "rack signal status; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        !rack_exit.success,
        "rack reported success after worker death; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert_eq!(
        rack_exit.stdout_reader_completed,
        Some(true),
        "MIDI stdout reader completion; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert_eq!(
        rack_exit.stdout_reader_joined,
        Some(true),
        "MIDI stdout reader join; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert_eq!(
        rack_exit.stdout_overflow,
        Some(false),
        "MIDI stdout overflow; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert_eq!(
        rack_exit.stdout_error,
        None,
        "MIDI stdout capture error; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        rack_exit.stdout_bytes.is_some(),
        "MIDI stdout byte count absent; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    run.release_after_observer();
    let restored_after_exit = run.termios_restored;
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve host completion and owned-group cleanup before assertions");
    assert!(
        run.host_status.is_some_and(|status| status.success()),
        "Rust foreground host failed; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        owned_group_empty,
        "owned process group retained members after host reap; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        restored_after_exit == Some(true),
        "master Termios not restored after hosted rack exit; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    println!(
        "foreground-host public {kind} death: host/rack/editor/trace={}/{}/{:?}/{:?}, victim={victim_pid:?}, SID/PGID/TPGID={host_sid:?}/{rack_sid:?}/{foreground:?}, rack-live cleanup={}, rack exit={:?}, stdout bytes={:?}, final Termios={restored_after_exit:?}, owned group empty={owned_group_empty}",
        run.host_pid,
        run.rack_pid,
        editor.map(|row| row.pid),
        trace.map(|row| row.pid),
        cleanup.witness,
        rack_exit.code,
        rack_exit.stdout_bytes,
    );
    run.cleanup()
        .expect("remove successful hosted worker-death artifacts");
}

#[cfg(unix)]
#[test]
fn foreground_host_editor_worker_death_reaps_and_restores_terminal() {
    hosted_worker_death_case("editor");
}

#[cfg(unix)]
#[test]
fn foreground_host_trace_worker_death_reaps_and_restores_terminal() {
    hosted_worker_death_case("trace");
}

#[cfg(unix)]
fn status_sample_after(bytes: &[u8]) -> Option<u64> {
    let plain = visible_terminal(bytes);
    let completion = b"global BPM is patch metadata";
    let completion_at = plain
        .windows(completion.len())
        .position(|window| window == completion)?;
    let patch_at = plain[..completion_at]
        .windows(b"patch=".len())
        .rposition(|window| window == b"patch=")?;
    let line_end = plain[patch_at..]
        .iter()
        .position(|byte| matches!(byte, b'\r' | b'\n'))
        .map_or(completion_at, |offset| patch_at + offset);
    let line = &plain[patch_at..line_end];
    if !line.starts_with(b"patch=")
        || ![
            b" version=".as_slice(),
            b" origin=",
            b" last_save=",
            b" running=",
            b" global_bpm=",
        ]
        .into_iter()
        .all(|field| line.windows(field.len()).any(|window| window == field))
    {
        return None;
    }
    let sample_marker = b" sample=";
    let sample_start = line
        .windows(sample_marker.len())
        .position(|window| window == sample_marker)?
        + sample_marker.len();
    let sample_end = line[sample_start..]
        .iter()
        .position(|byte| !byte.is_ascii_digit())?
        + sample_start;
    if line.get(sample_end..)?.get(..9)? != b" running=" {
        return None;
    }
    if !line
        .windows(b" global_bpm=".len())
        .any(|window| window == b" global_bpm=")
    {
        return None;
    }
    std::str::from_utf8(&line[sample_start..sample_end])
        .ok()?
        .parse()
        .ok()
}

#[cfg(unix)]
#[test]
fn status_sample_requires_complete_fresh_patch_record() {
    let complete = concat!(
        "scope sample=999 captured_epoch=1\r\n",
        "patch=/fixture version=1 origin=Some(File(\"/fixture\")) ",
        "last_save=None sample=300 running=true global_bpm=120\r\n",
        "global BPM is patch metadata\r\n",
    );
    assert_eq!(status_sample_after(complete.as_bytes()), Some(300));
    let cursor_cleared = concat!(
        "[ready]> \u{1b}[?25h\u{1b}[?25l\u{1b}[100;1H\u{1b}[100;1H\u{1b}[J",
        "patch=/fixture version=1 origin=Some(File(\"/fixture\")) ",
        "last_save=None sample=300 running=true global_bpm=120\r\n",
        "global BPM is patch metadata\r\n",
    );
    assert_eq!(status_sample_after(cursor_cleared.as_bytes()), Some(300));
    assert_eq!(
        status_sample_after(
            b"patch=/fixture version=1 origin=Some(File(\"/fixture\")) last_save=None sample=300 running=true global_bpm=120\r\n"
        ),
        None
    );
    assert_eq!(
        status_sample_after(
            b"patch=/fixture version=1 origin=Some(File(\"/fixture\")) last_save=None sample=300 running=true global_bpm=120\r\nglobal BPM is patch metadata\r\n"
        ),
        Some(300)
    );
    assert_eq!(
        status_sample_after(
            b"patch=/fixture version=1 last_save=None sample=300 running=true\r\nglobal BPM is patch metadata\r\n"
        ),
        None
    );
}

#[cfg(unix)]
fn strict_midi_trace_rows(bytes: &[u8]) -> Option<usize> {
    if bytes.is_empty() || !bytes.ends_with(b"\n") {
        return None;
    }
    let rows = bytes
        .split(|byte| *byte == b'\n')
        .filter(|row| !row.is_empty())
        .collect::<Vec<_>>();
    if rows.is_empty()
        || !rows.iter().all(|row| {
            let Some(separator) = row.iter().position(|byte| *byte == b'|') else {
                return false;
            };
            let sample = &row[..separator];
            let midi = &row[separator + 1..];
            !sample.is_empty()
                && sample.iter().all(u8::is_ascii_digit)
                && midi.split(|byte| *byte == b' ').count() == 3
                && midi
                    .split(|byte| *byte == b' ')
                    .all(|byte| byte.len() == 2 && byte.iter().all(u8::is_ascii_hexdigit))
        })
    {
        return None;
    }
    Some(rows.len())
}

#[cfg(unix)]
#[derive(Debug, PartialEq, Eq)]
struct TraceFailureAccounting {
    committed_rows: u64,
    stdout_write_acked_rows: u64,
    queued_not_inflight_rows: u64,
    in_flight_unknown_rows: u64,
    last_ipc_frame_bytes_sent: u64,
    batch_frame_written_without_stdout_ack_rows: u64,
}

#[cfg(unix)]
fn trace_failure_accounting(report: &str) -> Option<TraceFailureAccounting> {
    let summary = report
        .lines()
        .rev()
        .find(|line| line.contains("trace capacity="))?;
    let mut fields = std::collections::BTreeMap::new();
    for field in summary.split_whitespace() {
        if let Some((key, value)) = field.split_once('=')
            && fields.insert(key, value).is_some()
        {
            return None;
        }
    }
    let number = |key: &str| fields.get(key)?.parse::<u64>().ok();
    Some(TraceFailureAccounting {
        committed_rows: number("committed_rows")?,
        stdout_write_acked_rows: number("stdout_write_acked_rows")?,
        queued_not_inflight_rows: number("queued_not_inflight_rows")?,
        in_flight_unknown_rows: number("in_flight_unknown_rows")?,
        last_ipc_frame_bytes_sent: number("last_ipc_frame_bytes_sent")?,
        batch_frame_written_without_stdout_ack_rows: number(
            "batch_frame_written_without_stdout_ACK_rows",
        )?,
    })
}

#[cfg(unix)]
#[test]
fn trace_failure_accounting_requires_one_complete_final_summary() {
    let complete = "trace capacity=128 committed_rows=2 stdout_write_acked_rows=0 queued_not_inflight_rows=0 in_flight_unknown_rows=2 last_ipc_frame_bytes_sent=96 batch_frame_written_without_stdout_ACK_rows=2 shutdown_sent=true helper_exit=Some(0) paths_removed=true";
    assert_eq!(
        trace_failure_accounting(complete),
        Some(TraceFailureAccounting {
            committed_rows: 2,
            stdout_write_acked_rows: 0,
            queued_not_inflight_rows: 0,
            in_flight_unknown_rows: 2,
            last_ipc_frame_bytes_sent: 96,
            batch_frame_written_without_stdout_ack_rows: 2,
        })
    );
    assert_eq!(
        trace_failure_accounting(&format!("{complete}\ntrace capacity=128 committed_rows=3")),
        None,
        "an incomplete newest summary must not fall back to an older complete one"
    );
    assert_eq!(
        trace_failure_accounting(
            "trace capacity=128 committed_rows=2 stdout_write_acked_rows=0\nin_flight_unknown_rows=2 last_ipc_frame_bytes_sent=96 batch_frame_written_without_stdout_ACK_rows=2"
        ),
        None,
        "fields from different summaries must not be combined"
    );
    assert_eq!(
        trace_failure_accounting(
            &complete.replace("in_flight_unknown_rows=2", "in_flight_unknown_rows=x")
        ),
        None,
        "malformed numeric fields fail closed"
    );
}

#[cfg(unix)]
fn trace_failure_report(bytes: &[u8]) -> String {
    String::from_utf8_lossy(&visible_terminal(bytes)).into_owned()
}

#[cfg(unix)]
struct HostedCleanupObservation {
    receipt: serde_json::Value,
    witness: bool,
    poll_error: Option<String>,
}

#[cfg(unix)]
fn observe_hosted_cleanup(
    run: &mut HostedPtySession,
    helper_pids: &[u32],
    worker_dirs: &[Option<PathBuf>],
    origin: &str,
) -> HostedCleanupObservation {
    observe_hosted_cleanup_with_pty_pump(run, helper_pids, worker_dirs, origin, true)
}

#[cfg(unix)]
fn observe_hosted_cleanup_with_pty_pump(
    run: &mut HostedPtySession,
    helper_pids: &[u32],
    worker_dirs: &[Option<PathBuf>],
    origin: &str,
    pump_pty: bool,
) -> HostedCleanupObservation {
    observe_hosted_cleanup_until(
        run,
        helper_pids,
        worker_dirs,
        origin,
        pump_pty,
        Instant::now() + Duration::from_secs(3),
    )
}

#[cfg(unix)]
fn observe_hosted_cleanup_until(
    run: &mut HostedPtySession,
    helper_pids: &[u32],
    worker_dirs: &[Option<PathBuf>],
    origin: &str,
    pump_pty: bool,
    deadline: Instant,
) -> HostedCleanupObservation {
    let registration_matches = run.cleanup_ticket.as_ref().is_some_and(|ticket| {
        helper_pids.len() == 2
            && worker_dirs.len() == 2
            && helper_pids
                .iter()
                .all(|pid| ticket.helper_pids.contains(pid))
            && worker_dirs.iter().all(|path| {
                path.as_ref()
                    .is_some_and(|path| ticket.worker_dirs.contains(path))
            })
    });
    let observation = match if registration_matches {
        run.arm_cleanup_observation(origin, deadline)
    } else {
        Err("cleanup identities were not registered before stimulus".to_owned())
    } {
        Ok(ticket) => run.wait_cleanup_observation(&ticket, deadline, pump_pty),
        Err(error) => HostedCleanupObservation {
            receipt: serde_json::json!({
                "origin": origin,
                "witness": false,
                "terminal_error": error,
                "attempt_count": 0,
            }),
            witness: false,
            poll_error: Some("cleanup registration/arming failed".to_owned()),
        },
    };
    let _ = helper_pids;
    let _ = worker_dirs;
    observation
}

#[cfg(unix)]
fn fixed_duration_pump(result: Result<PtyWait, String>) -> Result<(), String> {
    match result {
        Ok(PtyWait::Predicate) => {
            Err("fixed-duration pump unexpectedly matched its predicate".to_owned())
        }
        Ok(PtyWait::Exited(status)) => Err(format!(
            "PTY child exited during fixed-duration pump: {status:?}"
        )),
        Ok(PtyWait::Closed) => Err("PTY closed during fixed-duration pump".to_owned()),
        Err(error) if error == "PTY operation exceeded the original case deadline" => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(unix)]
#[test]
fn fixed_duration_pump_accepts_only_its_bounded_interval_completion() {
    use std::os::unix::process::ExitStatusExt;

    assert!(
        fixed_duration_pump(Err(
            "PTY operation exceeded the original case deadline".to_owned()
        ))
        .is_ok()
    );
    assert!(fixed_duration_pump(Err("PTY output exceeded 1048576 bytes".to_owned())).is_err());
    assert!(fixed_duration_pump(Err("read PTY master: EIO".to_owned())).is_err());
    assert!(fixed_duration_pump(Ok(PtyWait::Predicate)).is_err());
    assert!(fixed_duration_pump(Ok(PtyWait::Closed)).is_err());
    assert!(fixed_duration_pump(Ok(PtyWait::Exited(ExitStatus::from_raw(0)))).is_err());
}

#[cfg(unix)]
fn hosted_status_sample(run: &mut HostedPtySession) -> Result<(u64, Duration), String> {
    let start = run.captured.len();
    let sent_at = Instant::now();
    run.send(b"status\r")?;
    let status_wait = run.wait_for(|bytes| {
        status_sample_after(&bytes[start..]).is_some()
            && response_end(bytes, start, b"global BPM is patch metadata")
                .is_some_and(|end| empty_ready_prompt_is_current(&bytes[end..]))
    })?;
    if !matches!(status_wait, PtyWait::Predicate) {
        return Err(format!(
            "hosted status sample did not reach a live Ready prompt: {status_wait:?}"
        ));
    }
    let sample = status_sample_after(&run.captured[start..])
        .ok_or_else(|| "fresh status reply omitted numeric sample".to_owned())?;
    Ok((sample, sent_at.elapsed()))
}

#[cfg(unix)]
#[test]
fn foreground_host_trace_stdout_release_before_deadline_preserves_midi() {
    use nix::unistd::{Pid, getpgid, getsid};

    let patch = resource("turing-machine-midi.ron");
    let mut run = HostedPtySession::spawn_with_held_stdout(
        &patch,
        "trace stdout held then released before 500ms deadline",
    );
    run.wait_prompt().expect("wait for real rack ready prompt");
    let expected_host = Pid::from_raw(run.host_pid as i32);
    let host_sid = getsid(Some(expected_host));
    let host_group = getpgid(Some(expected_host));
    let rack_sid = getsid(Some(Pid::from_raw(run.rack_pid as i32)));
    let rack_group = getpgid(Some(Pid::from_raw(run.rack_pid as i32)));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("owned process query failed: {error}"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &children_raw.stdout,
    )
    .expect("preserve trace pressure helper PIDs");
    let topology_ok = host_sid.ok() == Some(expected_host)
        && host_group.ok() == Some(expected_host)
        && rack_sid.ok() == Some(expected_host)
        && rack_group.ok() == Some(expected_host)
        && foreground.ok() == Some(expected_host)
        && run.rack_pid != run.host_pid
        && child_inventory.status.success()
        && children_raw.status.success()
        && worker_dirs.iter().all(Option::is_some)
        && workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
        && workers
            .iter()
            .any(|row| row.command.contains("--trace-worker"));
    run.metadata.push_str(&format!(
        "host_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nchild_inventory={:?}\nchildren={workers:?}\nworker_dirs={worker_dirs:?}\n",
        child_inventory.status,
    ));
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register trace-release workers before play stimulus");
    run.send(b"set clock_main bpm 1000.0\r")
        .expect("set bounded fast clock");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.bpm=1000".len())
            .any(|w| w == b"clock_main.bpm=1000")
    })
    .expect("observe fast clock update");
    run.send(b"set clock_main ppqn 30\r")
        .expect("set bounded fast clock ppqn");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.ppqn=30".len())
            .any(|w| w == b"clock_main.ppqn=30")
    })
    .expect("observe fast clock ppqn update");
    run.send(b"play\r").expect("start trace with stdout held");
    run.wait_for(|bytes| {
        bytes
            .windows(b"playing from sample 0".len())
            .any(|w| w == b"playing from sample 0")
    })
    .expect("observe play admission");
    let play_started = Instant::now();
    let (first, first_elapsed) = hosted_status_sample(&mut run).expect("first fresh status sample");
    let (second, second_elapsed) =
        hosted_status_sample(&mut run).expect("second fresh status sample");
    let second_after_play = play_started.elapsed();
    assert!(
        second > first,
        "sample did not advance while stdout stayed held: {first} -> {second}"
    );
    assert!(
        second_after_play < Duration::from_millis(500),
        "status samples missed the 500ms service deadline: {second_after_play:?}"
    );
    assert!(
        run.held_stdout,
        "trace release case did not retain held-reader mode"
    );
    assert!(
        !run.prefilled_stdout.is_empty(),
        "harness did not prefill stdout before EAGAIN"
    );
    run.release_stdout_reader();
    match run.pump_for(Duration::from_millis(50)) {
        Ok(_) => {}
        Err(error) if error == "PTY operation exceeded the original case deadline" => {}
        Err(error) => panic!("released trace PTY capture failed: {error}"),
    }
    run.send(b"quit\r").expect("quit after releasing stdout");
    let cleanup = observe_hosted_cleanup(
        &mut run,
        &helper_pids,
        &worker_dirs,
        "natural quit after trace stdout release",
    );
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt)
            .expect("serialize released-trace rack-live cleanup witness"),
    )
    .expect("preserve released-trace cleanup observer receipt");
    let (receipt_text, receipt) = run
        .wait_for_rack_receipt_unread()
        .expect("capture natural rack exit receipt");
    run.metadata.push_str(&format!("trace_release_samples={first},{second}\ntrace_release_elapsed={first_elapsed:?},{second_elapsed:?},{second_after_play:?}\ncleanup_witness={}\ncleanup_poll_error={:?}\nrack_receipt={receipt_text}\n", cleanup.witness, cleanup.poll_error));
    run.release_after_observer();
    let midi = std::fs::read(run.artifacts.path().join("product-midi.stdout.raw"))
        .expect("read complete product MIDI pipe capture");
    let product = midi
        .strip_prefix(run.prefilled_stdout.as_slice())
        .expect("known harness prefill remained the exact stdout prefix");
    let rows = strict_midi_trace_rows(product);
    let first_row = product
        .split(|byte| *byte == b'\n')
        .find(|row| !row.is_empty());
    let last_row = product
        .split(|byte| *byte == b'\n')
        .rev()
        .find(|row| !row.is_empty());
    run.metadata.push_str(&format!(
        "prefill_bytes={}\nproduct_midi_bytes={}\nproduct_midi_rows={rows:?}\nproduct_first_row={first_row:?}\nproduct_last_row={last_row:?}\n",
        run.prefilled_stdout.len(),
        product.len(),
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve released trace outcome before assertions");
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    assert_eq!(
        receipt.code,
        Some(0),
        "rack did not exit cleanly after release"
    );
    assert!(
        topology_ok,
        "trace pressure case did not use the frozen foreground-host topology: {}",
        run.metadata
    );
    assert!(receipt.success, "rack receipt marked successful exit false");
    assert!(
        cleanup.witness,
        "released trace missed rack-live helper-reap/full-Termios bracket"
    );
    assert!(
        cleanup.poll_error.is_none(),
        "released trace cleanup observation failed: {:?}",
        cleanup.poll_error
    );
    assert_eq!(receipt.stdout_reader_completed, Some(true));
    assert_eq!(receipt.stdout_reader_joined, Some(true));
    assert_eq!(receipt.stdout_overflow, Some(false));
    assert_eq!(receipt.stdout_error, None);
    assert!(
        rows.is_some_and(|rows| rows > 0),
        "released trace did not produce strict nonempty MIDI rows"
    );
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(
        owned_group_empty,
        "foreground host process group retained members"
    );
    let retained = run.retain_artifacts("trace-released");
    println!(
        "trace released: host={} rack={} workers={workers:?}, samples={first}->{second} at {first_elapsed:?}/{second_elapsed:?} ({:?} from play), prefill={} bytes, product={} bytes/{} rows first={first_row:?} last={last_row:?}, rack exit={:?}, reader complete/joined={:?}/{:?}, host exit={:?}, termios={:?}, evidence={}",
        run.host_pid,
        run.rack_pid,
        second_after_play,
        run.prefilled_stdout.len(),
        product.len(),
        rows.unwrap_or_default(),
        receipt.code,
        receipt.stdout_reader_completed,
        receipt.stdout_reader_joined,
        run.host_status,
        run.termios_restored,
        retained.display(),
    );
    run.cleanup()
        .expect("remove successful held/released trace artifacts");
}

#[cfg(unix)]
#[test]
fn foreground_host_held_stdout_fails_without_early_drain() {
    use nix::unistd::{Pid, getpgid, getsid};

    let patch = resource("turing-machine-midi.ron");
    let mut run = HostedPtySession::spawn_with_held_stdout(
        &patch,
        "trace stdout remains prefilled until automatic failure",
    );
    run.wait_prompt().expect("wait for real rack ready prompt");
    let expected_host = Pid::from_raw(run.host_pid as i32);
    let host_sid = getsid(Some(expected_host));
    let host_group = getpgid(Some(expected_host));
    let rack_sid = getsid(Some(Pid::from_raw(run.rack_pid as i32)));
    let rack_group = getpgid(Some(Pid::from_raw(run.rack_pid as i32)));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("owned process query failed: {error}"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &children_raw.stdout,
    )
    .expect("preserve actual trace/editor helper PIDs");
    let topology_ok = host_sid.ok() == Some(expected_host)
        && host_group.ok() == Some(expected_host)
        && rack_sid.ok() == Some(expected_host)
        && rack_group.ok() == Some(expected_host)
        && foreground.ok() == Some(expected_host)
        && run.rack_pid != run.host_pid
        && child_inventory.status.success()
        && children_raw.status.success()
        && worker_dirs.iter().all(Option::is_some)
        && workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
        && workers
            .iter()
            .any(|row| row.command.contains("--trace-worker"));
    run.metadata.push_str(&format!(
        "host_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nchild_inventory={:?}\nworkers={workers:?}\nworker_dirs={worker_dirs:?}\nstdout_prefill_bytes={}\n",
        child_inventory.status,
        run.prefilled_stdout.len(),
    ));
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register held-stdout workers before play stimulus");
    run.send(b"set clock_main bpm 1000.0\r")
        .expect("set bounded fast clock");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.bpm=1000".len())
            .any(|window| window == b"clock_main.bpm=1000")
    })
    .expect("observe fast clock update");
    run.send(b"set clock_main ppqn 30\r")
        .expect("set bounded fast clock ppqn");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.ppqn=30".len())
            .any(|window| window == b"clock_main.ppqn=30")
    })
    .expect("observe fast clock ppqn update");
    run.send(b"play\r").expect("play while stdout pipe is full");
    run.wait_for(|bytes| {
        bytes
            .windows(b"playing from sample 0".len())
            .any(|window| window == b"playing from sample 0")
    })
    .expect("observe play admission");
    let play_started = Instant::now();
    let (first, first_elapsed) = hosted_status_sample(&mut run).expect("first fresh status sample");
    let (second, second_elapsed) =
        hosted_status_sample(&mut run).expect("second fresh status sample");
    let second_after_play = play_started.elapsed();
    let sample_progressed = second > first;
    let samples_before_deadline = second_after_play < Duration::from_millis(500);

    let cleanup = observe_hosted_cleanup_until(
        &mut run,
        &helper_pids,
        &worker_dirs,
        "automatic held-stdout deadline failure",
        true,
        Instant::now() + Duration::from_secs(3),
    );
    let parent_live_cleanup = cleanup.witness;
    let observer_poll_error = cleanup.poll_error.clone();
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt).expect("serialize cleanup observer attempts"),
    )
    .expect("preserve bounded held-failure cleanup observations");
    let failure_terminal = trace_failure_report(&run.captured);
    let accounting = trace_failure_accounting(&failure_terminal);
    let status_receipt = run
        .wait_for_rack_status()
        .expect("capture automatic rack failure status before releasing stdout");
    run.metadata.push_str(&format!(
        "play_samples={first},{second}\nstatus_elapsed={first_elapsed:?},{second_elapsed:?}\nsecond_after_play={second_after_play:?}\nsample_progressed={sample_progressed}\nsamples_before_deadline={samples_before_deadline}\nparent_live_cleanup={parent_live_cleanup}\nobserver_poll_error={observer_poll_error:?}\nstatus_receipt={status_receipt:?}\naccounting={accounting:?}\nfailure_terminal={failure_terminal}\n"
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve held-failure status before releasing stdout");
    assert!(
        topology_ok,
        "held trace case did not use foreground-host topology: {}",
        run.metadata
    );
    assert!(
        sample_progressed,
        "sample did not advance under held stdout: {first} -> {second}"
    );
    assert!(
        samples_before_deadline,
        "fresh status samples missed 500ms: {second_after_play:?}"
    );
    assert!(
        parent_live_cleanup,
        "helpers/paths/Termios were not cleaned while rack remained live"
    );
    assert!(
        observer_poll_error.is_none(),
        "PTY polling failed during held-failure observation: {observer_poll_error:?}"
    );
    assert!(
        failure_terminal
            .contains("oldest committed trace row exceeded 500ms observed-service deadline"),
        "held stdout did not trigger the automatic service-deadline failure: {failure_terminal}"
    );
    assert_eq!(
        status_receipt.code,
        Some(1),
        "held trace failure was not exit 1"
    );
    assert_eq!(
        status_receipt.signal, None,
        "held trace failure was signaled instead of natural"
    );
    let accounting =
        accounting.expect("held failure omitted one complete final accounting summary");
    assert_eq!(accounting.stdout_write_acked_rows, 0);
    assert!(accounting.in_flight_unknown_rows >= 1);
    assert!(accounting.committed_rows >= 1);
    assert!(accounting.queued_not_inflight_rows <= accounting.committed_rows);
    assert!(accounting.last_ipc_frame_bytes_sent > 0);
    assert!(accounting.batch_frame_written_without_stdout_ack_rows >= 1);
    assert!(failure_terminal.contains("paths_removed=true"));
    assert!(
        failure_terminal.contains("helper_exit=") && !failure_terminal.contains("helper_exit=None")
    );
    assert!(
        !run.artifacts
            .path()
            .join("product-midi.stdout.raw")
            .exists(),
        "reader drained held stdout before explicit release"
    );
    run.release_stdout_reader();
    let (receipt_text, receipt) = run
        .wait_for_rack_receipt_unread()
        .expect("capture held-failure stdout after explicit release");
    run.metadata
        .push_str(&format!("final_receipt={receipt_text}\n"));
    run.release_after_observer();
    let stdout = std::fs::read(run.artifacts.path().join("product-midi.stdout.raw"))
        .expect("read held-failure stdout after product exit");
    let exact_prefill = stdout == run.prefilled_stdout;
    run.metadata.push_str(&format!(
        "stdout_read_after_exit=true\nstdout_bytes={}\nstdout_exact_prefill={exact_prefill}\nfinal_host_status={:?}\ntermios_restored_after_exit={:?}\n",
        stdout.len(),
        run.host_status,
        run.termios_restored,
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve complete held-failure result");
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    assert_eq!(receipt.code, Some(1));
    assert_eq!(receipt.stdout_reader_completed, Some(true));
    assert_eq!(receipt.stdout_reader_joined, Some(true));
    assert_eq!(receipt.stdout_overflow, Some(false));
    assert_eq!(receipt.stdout_error, None);
    assert_eq!(receipt.stdout_bytes, Some(run.prefilled_stdout.len()));
    assert!(
        exact_prefill,
        "held failure wrote beyond known full-pipe prefill"
    );
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(
        owned_group_empty,
        "foreground host process group retained members"
    );
    let retained = run.retain_artifacts("trace-held-failure");
    println!(
        "trace held failure: host={} rack={} workers={workers:?}, samples={first}->{second} at {first_elapsed:?}/{second_elapsed:?}, observed cleanup while rack alive={parent_live_cleanup}, status={:?}, stdout remained unread until exit and equals {} byte prefill, host={:?}, termios={:?}, evidence={}",
        run.host_pid,
        run.rack_pid,
        status_receipt.code,
        run.prefilled_stdout.len(),
        run.host_status,
        run.termios_restored,
        retained.display(),
    );
    run.cleanup()
        .expect("remove successful held-failure trace artifacts");
}

#[cfg(unix)]
#[test]
fn foreground_host_watch_partial_input_parent_sigint_cleans_up() {
    use nix::unistd::{Pid, getpgid, getsid};

    let patch = resource("turing-machine-midi.ron");
    let mut run = HostedPtySession::spawn_with_held_stdout(
        &patch,
        "held stdout plus watch/partial input and parent SIGINT",
    );
    run.wait_prompt().expect("wait for real rack ready prompt");
    let expected_host = Pid::from_raw(run.host_pid as i32);
    let host_sid = getsid(Some(expected_host));
    let host_group = getpgid(Some(expected_host));
    let rack_sid = getsid(Some(Pid::from_raw(run.rack_pid as i32)));
    let rack_group = getpgid(Some(Pid::from_raw(run.rack_pid as i32)));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("owned process query failed: {error}"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &children_raw.stdout,
    )
    .expect("preserve actual trace/editor helper PIDs");
    let topology_ok = host_sid.ok() == Some(expected_host)
        && host_group.ok() == Some(expected_host)
        && rack_sid.ok() == Some(expected_host)
        && rack_group.ok() == Some(expected_host)
        && foreground.ok() == Some(expected_host)
        && run.rack_pid != run.host_pid
        && child_inventory.status.success()
        && children_raw.status.success()
        && worker_dirs.iter().all(Option::is_some)
        && workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
        && workers
            .iter()
            .any(|row| row.command.contains("--trace-worker"));
    run.metadata.push_str(&format!(
        "host_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nchild_inventory={:?}\nworkers={workers:?}\nworker_dirs={worker_dirs:?}\nstdout_prefill_bytes={}\n",
        child_inventory.status,
        run.prefilled_stdout.len(),
    ));
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register SIGINT workers before play stimulus");
    run.send(b"set clock_main bpm 1000.0\r")
        .expect("set bounded fast clock");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.bpm=1000".len())
            .any(|window| window == b"clock_main.bpm=1000")
    })
    .expect("observe fast clock update");
    run.send(b"set clock_main ppqn 30\r")
        .expect("set bounded fast clock ppqn");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.ppqn=30".len())
            .any(|window| window == b"clock_main.ppqn=30")
    })
    .expect("observe fast clock ppqn update");
    run.send(b"play\r").expect("play while stdout pipe is full");
    run.wait_for(|bytes| {
        bytes
            .windows(b"playing from sample 0".len())
            .any(|window| window == b"playing from sample 0")
    })
    .expect("observe play admission");
    let play_started = Instant::now();
    run.send(b"watch on\r").expect("enable observation watch");
    run.wait_for(|bytes| {
        bytes
            .windows(b"observation watch on".len())
            .any(|window| window == b"observation watch on")
    })
    .expect("observe watch-on reply");
    let partial_offset = run.captured.len();
    run.send(b"sta").expect("type partial status command");
    run.wait_for(|bytes| visible_terminal(bytes).ends_with(b"> sta"))
        .expect("observe painted partial status input");
    let partial_painted = run.captured.len() > partial_offset;
    let setup_elapsed = play_started.elapsed();
    // SAFETY: rack_pid is the recorded direct product child of this exact host.
    let sigint_result = unsafe { nix::libc::kill(run.rack_pid as i32, nix::libc::SIGINT) };
    let signal_error = (sigint_result != 0).then(|| io::Error::last_os_error().to_string());
    let cleanup = observe_hosted_cleanup(
        &mut run,
        &helper_pids,
        &worker_dirs,
        "held stdout, watch, painted partial sta, then direct rack SIGINT",
    );
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt).expect("serialize bounded cleanup witness"),
    )
    .expect("preserve combined cancellation observer receipt");
    let status = run
        .wait_for_rack_status()
        .expect("capture SIGINT rack status before stdout release");
    let partial_terminal = trace_failure_report(&run.captured[partial_offset..]);
    run.metadata.push_str(&format!(
        "setup_elapsed={setup_elapsed:?}\npartial_painted={partial_painted}\nsigint_result={sigint_result}\nsigint_error={signal_error:?}\ncleanup_witness={}\ncleanup_poll_error={:?}\nrack_status={status:?}\nterminal_after_partial={partial_terminal}\n",
        cleanup.witness,
        cleanup.poll_error,
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve cancellation state before releasing stdout");
    assert!(
        topology_ok,
        "SIGINT case did not use foreground-host topology: {}",
        run.metadata
    );
    assert!(
        setup_elapsed < Duration::from_millis(450),
        "combined setup missed the 450ms cancellation interval: {setup_elapsed:?}"
    );
    assert!(partial_painted, "partial sta was not painted before SIGINT");
    assert_eq!(sigint_result, 0, "signal only the exact recorded rack PID");
    assert!(
        signal_error.is_none(),
        "rack SIGINT failed: {signal_error:?}"
    );
    assert!(
        cleanup.witness,
        "helpers/paths/Termios were not cleaned while rack stayed live"
    );
    assert!(
        cleanup.poll_error.is_none(),
        "cleanup observation PTY polling failed: {:?}",
        cleanup.poll_error
    );
    assert_eq!(
        status.code,
        Some(1),
        "rack SIGINT did not produce natural exit 1"
    );
    assert_eq!(
        status.signal, None,
        "rack was killed by a signal instead of handling SIGINT"
    );
    assert!(
        !run.artifacts
            .path()
            .join("product-midi.stdout.raw")
            .exists(),
        "held stdout was drained before rack exit"
    );
    assert!(
        partial_terminal.contains("change=Reset"),
        "cleanup Reset was not rendered after partial input: {partial_terminal}"
    );
    assert!(
        !partial_terminal.contains("watch page remained unacknowledged"),
        "watch ACK debt remained after cancellation: {partial_terminal}"
    );
    run.release_stdout_reader();
    let (receipt_text, receipt) = run
        .wait_for_rack_receipt_unread()
        .expect("capture stdout after rack SIGINT and reader release");
    run.metadata
        .push_str(&format!("final_receipt={receipt_text}\n"));
    run.release_after_observer();
    let stdout = std::fs::read(run.artifacts.path().join("product-midi.stdout.raw"))
        .expect("read captured combined-cancellation stdout");
    let exact_prefill = stdout == run.prefilled_stdout;
    run.metadata.push_str(&format!(
        "stdout_read_after_exit=true\nstdout_bytes={}\nstdout_exact_prefill={exact_prefill}\nfinal_host_status={:?}\ntermios_restored_after_exit={:?}\n",
        stdout.len(),
        run.host_status,
        run.termios_restored,
    ));
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve combined cancellation final result");
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    assert_eq!(receipt.code, Some(1));
    assert_eq!(receipt.stdout_reader_completed, Some(true));
    assert_eq!(receipt.stdout_reader_joined, Some(true));
    assert_eq!(receipt.stdout_bytes, Some(run.prefilled_stdout.len()));
    assert_eq!(receipt.stdout_overflow, Some(false));
    assert_eq!(receipt.stdout_error, None);
    assert!(
        exact_prefill,
        "combined cancellation wrote beyond full-pipe prefill"
    );
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(
        owned_group_empty,
        "foreground host process group retained members"
    );
    let retained = run.retain_artifacts("trace-watch-partial-sigint");
    println!(
        "trace combined cancellation: host={} rack={} workers={workers:?}, setup={setup_elapsed:?}, partial sta painted={}, rack status={:?}, cleanup while live={}, Reset/no-ACK oracle passed, stdout exact {} byte prefill after exit, host={:?}, termios={:?}, evidence={}",
        run.host_pid,
        run.rack_pid,
        partial_painted,
        status.code,
        cleanup.witness,
        run.prefilled_stdout.len(),
        run.host_status,
        run.termios_restored,
        retained.display(),
    );
    run.cleanup()
        .expect("remove successful combined cancellation artifacts");
}

#[cfg(unix)]
#[test]
fn foreground_host_slow_stderr_consumer_keeps_stdout_and_commands_live() {
    use nix::unistd::{Pid, getpgid, getsid};

    let patch = resource("turing-machine-midi.ron");
    let mut run =
        HostedPtySession::spawn(&patch, "slow PTY stderr consumer with active MIDI drain");
    run.wait_prompt().expect("wait for real rack ready prompt");
    let expected_host = Pid::from_raw(run.host_pid as i32);
    let host_sid = getsid(Some(expected_host));
    let host_group = getpgid(Some(expected_host));
    let rack_sid = getsid(Some(Pid::from_raw(run.rack_pid as i32)));
    let rack_group = getpgid(Some(Pid::from_raw(run.rack_pid as i32)));
    let foreground = nix::unistd::tcgetpgrp(&run.master);
    let (child_inventory, children_raw, workers) = scoped_child_processes(run.rack_pid)
        .unwrap_or_else(|error| panic!("owned process query failed: {error}"));
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let worker_dirs = [
        workers
            .iter()
            .find(|row| row.command.contains("--editor-worker"))
            .and_then(|row| worker_directory(&row.command, "--editor-worker")),
        workers
            .iter()
            .find(|row| row.command.contains("--trace-worker"))
            .and_then(|row| worker_directory(&row.command, "--trace-worker")),
    ];
    let topology_ok = host_sid.ok() == Some(expected_host)
        && host_group.ok() == Some(expected_host)
        && rack_sid.ok() == Some(expected_host)
        && rack_group.ok() == Some(expected_host)
        && foreground.ok() == Some(expected_host)
        && run.rack_pid != run.host_pid
        && child_inventory.status.success()
        && children_raw.status.success()
        && worker_dirs.iter().all(Option::is_some)
        && workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
        && workers
            .iter()
            .any(|row| row.command.contains("--trace-worker"));
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &children_raw.stdout,
    )
    .expect("preserve slow-stderr helper PID inventory");
    run.metadata.push_str(&format!(
        "host_sid={host_sid:?}\nhost_group={host_group:?}\nrack_sid={rack_sid:?}\nrack_group={rack_group:?}\nforeground={foreground:?}\nworkers={workers:?}\nworker_dirs={worker_dirs:?}\n",
    ));
    run.register_cleanup_observation(&helper_pids, &worker_dirs)
        .expect("register slow-stderr workers before play stimulus");
    run.send(b"set clock_main bpm 1000.0\r")
        .expect("set bounded fast clock");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.bpm=1000".len())
            .any(|window| window == b"clock_main.bpm=1000")
    })
    .expect("observe fast clock update");
    run.send(b"set clock_main ppqn 30\r")
        .expect("set bounded fast clock ppqn");
    run.wait_for(|bytes| {
        bytes
            .windows(b"clock_main.ppqn=30".len())
            .any(|window| window == b"clock_main.ppqn=30")
    })
    .expect("observe fast clock ppqn update");
    run.send(b"play\r")
        .expect("start MIDI while stderr consumer is active");
    run.wait_for(|bytes| {
        bytes
            .windows(b"playing from sample 0".len())
            .any(|window| window == b"playing from sample 0")
    })
    .expect("observe play admission");
    let (first_sample, first_elapsed) =
        hosted_status_sample(&mut run).expect("first status sample before stderr hold");
    let initial_status_count = run
        .captured
        .windows(b"global BPM is patch metadata".len())
        .filter(|window| *window == b"global BPM is patch metadata")
        .count();
    let hold_started = Instant::now();
    for _ in 0..8 {
        run.send(b"status\r")
            .expect("queue status while PTY stderr is unread");
    }
    thread::sleep(Duration::from_millis(250));
    let held_elapsed = hold_started.elapsed();
    let response_deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < response_deadline
        && run
            .captured
            .windows(b"global BPM is patch metadata".len())
            .filter(|window| *window == b"global BPM is patch metadata")
            .count()
            < initial_status_count + 8
    {
        if let Err(error) = run.pump_for_poll(Duration::from_millis(10)) {
            panic!("PTY read failed while draining queued status replies: {error}");
        }
    }
    let observed_statuses = run
        .captured
        .windows(b"global BPM is patch metadata".len())
        .filter(|window| *window == b"global BPM is patch metadata")
        .count()
        .saturating_sub(initial_status_count);
    let (second_sample, second_elapsed) =
        hosted_status_sample(&mut run).expect("second status sample after stderr hold");
    let status_progressed = second_sample > first_sample;
    run.send(b"quit\r")
        .expect("quit healthy slow-stderr control");
    let cleanup = observe_hosted_cleanup(
        &mut run,
        &helper_pids,
        &worker_dirs,
        "healthy quit while host drains MIDI and resumes PTY stderr",
    );
    std::fs::write(
        run.artifacts.path().join("live-observer-attempts.json"),
        serde_json::to_vec_pretty(&cleanup.receipt).expect("serialize cleanup witness"),
    )
    .expect("preserve slow-stderr shutdown observation");
    let (receipt_text, receipt) = run
        .wait_for_rack_receipt()
        .expect("capture natural slow-stderr rack exit receipt");
    run.metadata.push_str(&format!(
        "first_sample={first_sample}\nsecond_sample={second_sample}\nstatus_elapsed={first_elapsed:?},{second_elapsed:?}\nheld_elapsed={held_elapsed:?}\nobserved_statuses={observed_statuses}\ncleanup_witness={}\ncleanup_poll_error={:?}\nrack_receipt={receipt_text}\n",
        cleanup.witness,
        cleanup.poll_error,
    ));
    run.release_after_observer();
    let midi = std::fs::read(run.artifacts.path().join("product-midi.stdout.raw"))
        .expect("read concurrently drained MIDI stdout");
    let rows = strict_midi_trace_rows(&midi);
    std::fs::write(run.artifacts.path().join("host.process.txt"), &run.metadata)
        .expect("preserve slow-stderr result before assertions");
    let owned_group_empty = run.metadata.contains("owned_group_empty=true");
    assert!(
        topology_ok,
        "slow-stderr case lost foreground-host topology"
    );
    assert!(held_elapsed >= Duration::from_millis(250));
    assert_eq!(
        observed_statuses, 8,
        "slow PTY consumer lost or duplicated queued status outcomes"
    );
    assert!(
        status_progressed,
        "sample did not advance across slow PTY consumption"
    );
    assert!(
        cleanup.witness,
        "healthy shutdown omitted rack-live cleanup witness"
    );
    assert!(
        cleanup.poll_error.is_none(),
        "PTY polling failed during shutdown: {:?}",
        cleanup.poll_error
    );
    assert_eq!(receipt.code, Some(0));
    assert_eq!(receipt.stdout_reader_completed, Some(true));
    assert_eq!(receipt.stdout_reader_joined, Some(true));
    assert_eq!(receipt.stdout_overflow, Some(false));
    assert_eq!(receipt.stdout_error, None);
    assert!(
        rows.is_some_and(|rows| rows > 0),
        "healthy slow-stderr control had no strict MIDI rows"
    );
    assert_eq!(
        run.host_status.as_ref().map(ExitStatus::success),
        Some(true)
    );
    assert_eq!(run.termios_restored, Some(true));
    assert!(owned_group_empty, "foreground host group retained members");
    let retained = run.retain_artifacts("trace-slow-stderr");
    println!(
        "trace slow stderr: host={} rack={} workers={workers:?}, held={held_elapsed:?}, status outcomes={observed_statuses}/8, samples={first_sample}->{second_sample}, MIDI={} bytes/{} rows, rack/host exit=0, cleanup={}/{}, termios={:?}, evidence={}",
        run.host_pid,
        run.rack_pid,
        midi.len(),
        rows.unwrap_or_default(),
        cleanup.witness,
        owned_group_empty,
        run.termios_restored,
        retained.display(),
    );
    run.cleanup()
        .expect("remove successful slow-stderr artifacts");
}

#[cfg(unix)]
fn status_sample_values(stderr: &[u8]) -> Vec<u64> {
    let plain = visible_terminal(stderr);
    let text = String::from_utf8_lossy(&plain);
    text.match_indices("sample=")
        .filter_map(|(start, _)| {
            let begin = start + "sample=".len();
            let digits = text[begin..].bytes().take_while(u8::is_ascii_digit).count();
            (digits > 0)
                .then(|| text[begin..begin + digits].parse().ok())
                .flatten()
        })
        .collect()
}

#[cfg(unix)]
#[test]
fn pipe_mode_playing_command_flood_completes_and_reaps_helpers() {
    use std::os::unix::process::CommandExt;

    let artifacts = artifact_dir();
    let patch = resource("turing-machine-midi.ron");
    let commands = format!(
        "set clock_main bpm 1000.0\nset clock_main ppqn 30\nplay\n{}quit\n",
        "status\n".repeat(64)
    )
    .into_bytes();
    std::fs::write(
        artifacts.path().join("argv.txt"),
        format!("oxurack\n--patch\n{}\n", patch.display()),
    )
    .expect("record exact command-flood argv");
    std::fs::write(artifacts.path().join("stdin.raw"), &commands)
        .expect("preserve one-write command-flood input");
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .args(["--patch"])
        .arg(&patch)
        .env("TERM", "xterm-256color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // SAFETY: setpgid creates a process group owned by this exact child for bounded cleanup.
    unsafe {
        command.pre_exec(|| {
            if nix::libc::setpgid(0, 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command
        .spawn()
        .expect("spawn compiled public oxurack binary");
    drop(command);
    let pid = child.id();
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid as i32),
        cleanup_group_after_exit: true,
        failure_receipt: Some(artifacts.path().join("panic-cleanup.txt")),
    };
    let stdout = guard.child.stdout.take().expect("public MIDI stdout pipe");
    let stderr = guard
        .child
        .stderr
        .take()
        .expect("public diagnostics stderr pipe");
    let mut stdin = guard.child.stdin.take().expect("public command input pipe");
    let (stdout_tx, stdout_rx) = std::sync::mpsc::sync_channel(1);
    let (stderr_tx, stderr_rx) = std::sync::mpsc::sync_channel(1);
    let stdout_thread = thread::spawn({
        let path = artifacts.path().join("stdout.raw");
        move || {
            let _ = stdout_tx.send(read_bounded(stdout, path));
        }
    });
    let stderr_thread = thread::spawn({
        let path = artifacts.path().join("stderr.raw");
        move || {
            let _ = stderr_tx.send(read_bounded(stderr, path));
        }
    });

    let inventory_deadline = Instant::now() + Duration::from_secs(2);
    let mut inventory = None;
    let mut process_snapshot = None;
    let mut workers = Vec::new();
    while Instant::now() < inventory_deadline {
        let (children, processes, rows) = scoped_child_processes(pid)
            .unwrap_or_else(|error| panic!("command-flood process inventory failed: {error}"));
        workers = rows;
        inventory = Some(children);
        process_snapshot = Some(processes);
        if workers
            .iter()
            .any(|row| row.command.contains("--editor-worker"))
            && workers
                .iter()
                .any(|row| row.command.contains("--trace-worker"))
        {
            break;
        }
        match guard.child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {}
            Err(error) => panic!("query command-flood child status: {error}"),
        }
        thread::sleep(Duration::from_millis(10));
    }
    let inventory = inventory.expect("retain direct-child inventory");
    let process_snapshot = process_snapshot.expect("retain scoped child process snapshot");
    std::fs::write(
        artifacts.path().join("children-before-input.ps.raw"),
        &process_snapshot.stdout,
    )
    .expect("preserve exact editor/trace process inventory");
    // The fixed burst is below POSIX's 512-byte minimum PIPE_BUF. Make only
    // this fresh test stdin descriptor nonblocking and preserve the legacy
    // single-write burst oracle (no partial retry can obscure the result).
    let input_nonblocking = set_harness_fd_nonblocking(stdin.as_raw_fd(), "flood stdin");
    let input_write = if commands.len() <= 512 && input_nonblocking.is_ok() {
        stdin.write(&commands)
    } else if commands.len() > 512 {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "fixed one-write burst is {} bytes, above 512",
                commands.len()
            ),
        ))
    } else {
        Err(io::Error::other(
            input_nonblocking.as_ref().unwrap_err().clone(),
        ))
    };
    let input_written = matches!(&input_write, Ok(count) if *count == commands.len());
    let write_error = match input_write {
        Ok(count) if count == commands.len() => None,
        Ok(count) => Some(format!(
            "single stdin write accepted {count} of {} bytes",
            commands.len()
        )),
        Err(error) => Some(error.to_string()),
    };
    drop(stdin);

    let deadline = Instant::now() + PROCESS_LIMIT;
    let mut status = None;
    let mut wait_error = None;
    while Instant::now() < deadline {
        match guard.child.try_wait() {
            Ok(Some(found)) => {
                status = Some(found);
                break;
            }
            Ok(None) => thread::sleep(Duration::from_millis(5)),
            Err(error) => {
                wait_error = Some(error.to_string());
                break;
            }
        }
    }
    let timed_out = status.is_none();
    if timed_out || wait_error.is_some() || write_error.is_some() {
        guard.signal_owned_group();
        if status.is_none() {
            status = guard
                .wait_until(Instant::now() + CLEANUP_LIMIT)
                .unwrap_or_else(|error| {
                    eprintln!("command-flood cleanup wait failed: {error}");
                    None
                });
        }
    }
    let mut stdout_capture = stdout_rx.recv_timeout(CLEANUP_LIMIT).ok();
    let mut stderr_capture = stderr_rx.recv_timeout(CLEANUP_LIMIT).ok();
    if stdout_capture.is_none() || stderr_capture.is_none() {
        guard.signal_owned_group();
        if status.is_none() {
            status = guard
                .wait_until(Instant::now() + CLEANUP_LIMIT)
                .unwrap_or_else(|error| {
                    eprintln!("command-flood reader cleanup wait failed: {error}");
                    None
                });
        }
        if stdout_capture.is_none() {
            stdout_capture = stdout_rx.recv_timeout(CLEANUP_LIMIT).ok();
        }
        if stderr_capture.is_none() {
            stderr_capture = stderr_rx.recv_timeout(CLEANUP_LIMIT).ok();
        }
    }
    let stdout_joined = stdout_thread.is_finished() && stdout_thread.join().is_ok();
    let stderr_joined = stderr_thread.is_finished() && stderr_thread.join().is_ok();
    let helper_pids = workers.iter().map(|row| row.pid).collect::<Vec<_>>();
    let helper_deadline = Instant::now() + Duration::from_secs(2);
    let helper_states = loop {
        let states = helper_pids
            .iter()
            .map(|child_pid| (*child_pid, owned_process_exists(*child_pid)))
            .collect::<Vec<_>>();
        if states.iter().all(|(_, exists)| matches!(exists, Ok(false)))
            || Instant::now() >= helper_deadline
        {
            break states;
        }
        thread::sleep(Duration::from_millis(10));
    };
    let group_probe = owned_process_group_exists(pid as i32);
    let stdout_capture = stdout_capture.unwrap_or(Captured {
        bytes: Vec::new(),
        overflow: true,
        error: Some("bounded stdout reader completion expired".to_owned()),
    });
    let stderr_capture = stderr_capture.unwrap_or(Captured {
        bytes: Vec::new(),
        overflow: true,
        error: Some("bounded stderr reader completion expired".to_owned()),
    });
    let diagnostics = String::from_utf8_lossy(&stderr_capture.bytes);
    let status_count = diagnostics.matches("global BPM is patch metadata").count();
    let samples = status_sample_values(&stderr_capture.bytes);
    let monotonic_samples = samples.windows(2).all(|pair| pair[0] <= pair[1]);
    let rows = strict_midi_trace_rows(&stdout_capture.bytes);
    let stdout_completion_error =
        capture_completion_error("command-flood stdout", &stdout_capture, stdout_joined);
    let stderr_completion_error =
        capture_completion_error("command-flood stderr", &stderr_capture, stderr_joined);
    let metadata = format!(
        "pid={pid}\nprocess_group={pid}\nstatus={status:?}\ntimed_out={timed_out}\ninput_nonblocking={input_nonblocking:?}\ninput_write_complete={input_written}\ninput_bytes={}\nwrite_error={write_error:?}\nwait_error={wait_error:?}\nstdout_joined={stdout_joined}\nstderr_joined={stderr_joined}\nstdout_completion_error={stdout_completion_error:?}\nstderr_completion_error={stderr_completion_error:?}\nchild_inventory={:?}\nchildren={:?}\nworkers={workers:?}\nhelper_states={helper_states:?}\nowned_group={group_probe:?}\nstatus_count={status_count}\nsamples={samples:?}\nmonotonic_samples={monotonic_samples}\nproduct_midi_bytes={}\nproduct_midi_rows={rows:?}\nstdout_capture={:?}\nstderr_capture={:?}\n",
        commands.len(),
        inventory.status,
        process_snapshot.status,
        stdout_capture.bytes.len(),
        Captured {
            bytes: Vec::new(),
            overflow: stdout_capture.overflow,
            error: stdout_capture.error.clone(),
        },
        Captured {
            bytes: Vec::new(),
            overflow: stderr_capture.overflow,
            error: stderr_capture.error.clone(),
        },
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("preserve command-flood status and capture receipts");
    std::fs::write(artifacts.path().join("stdout.bytes"), &stdout_capture.bytes)
        .expect("preserve exact product MIDI bytes");
    std::fs::write(artifacts.path().join("stderr.bytes"), &stderr_capture.bytes)
        .expect("preserve exact diagnostics bytes");
    assert!(
        inventory.status.success()
            && process_snapshot.status.success()
            && workers.len() == 2
            && workers
                .iter()
                .any(|row| row.command.contains("--editor-worker"))
            && workers
                .iter()
                .any(|row| row.command.contains("--trace-worker")),
        "command-flood did not record editor and trace workers: {metadata}"
    );
    assert!(
        input_written,
        "could not write the complete flood in one pipe call: {metadata}"
    );
    assert!(
        !timed_out,
        "playing command flood exceeded watchdog: {metadata}"
    );
    assert!(
        wait_error.is_none(),
        "command-flood wait failed: {metadata}"
    );
    assert!(
        status.as_ref().is_some_and(ExitStatus::success),
        "command flood did not exit0: {metadata}"
    );
    assert!(
        stdout_joined && stderr_joined,
        "command-flood readers did not join: {metadata}"
    );
    assert!(
        stdout_completion_error.is_none() && stderr_completion_error.is_none(),
        "command-flood stream proof had an incomplete capture: {metadata}"
    );
    assert_eq!(
        status_count, 64,
        "command flood completed wrong status count: {metadata}"
    );
    assert_eq!(
        samples.len(),
        64,
        "command flood produced wrong sample count: {metadata}"
    );
    assert!(
        monotonic_samples && samples.first() < samples.last(),
        "status samples did not progress: {metadata}"
    );
    assert!(
        rows.is_some_and(|count| count > 0),
        "stdout was not strict nonempty MIDI: {metadata}"
    );
    assert!(
        helper_states
            .iter()
            .all(|(_, exists)| matches!(exists, Ok(false))),
        "recorded helper remained after rack exit: {helper_states:?}"
    );
    assert_eq!(
        group_probe,
        Ok(false),
        "owned command-flood process group remains or is unobservable: {group_probe:?}"
    );
    let retained = artifact_dir();
    for name in [
        "argv.txt",
        "stdin.raw",
        "stdout.raw",
        "stderr.raw",
        "children-before-input.ps.raw",
        "process.txt",
        "stdout.bytes",
        "stderr.bytes",
    ] {
        let source = artifacts.path().join(name);
        if source.is_file() {
            std::fs::copy(&source, retained.path().join(name))
                .expect("retain command-flood evidence file");
        }
    }
    println!(
        "trace command flood: pid={pid} workers={workers:?}, input={} bytes in one write, outcomes={status_count}/64, samples={:?}->{:?}, MIDI={} bytes/{} rows, status={status:?}, helpers/group absent, evidence={}",
        commands.len(),
        samples.first(),
        samples.last(),
        stdout_capture.bytes.len(),
        rows.unwrap_or_default(),
        retained.path().display(),
    );
    guard.disarm_group_cleanup();
    remove_artifacts(artifacts).expect("remove successful command-flood temp artifacts");
}

#[cfg(unix)]
#[test]
fn public_pipe_closed_stderr_after_getter_reaps_workers_without_stdout_bytes() {
    use std::os::unix::process::CommandExt;

    let artifacts = artifact_dir();
    let patch = resource("turing-machine-lfo.ron");
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .args([OsString::from("--patch"), OsString::from(patch.as_os_str())])
        .env("TERM", "xterm-256color")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let child = command.spawn().expect("spawn public pipe rack");
    let pid = child.id();
    let argv = std::iter::once(command.get_program().to_string_lossy().into_owned())
        .chain(
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned()),
        )
        .collect::<Vec<_>>();
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid as i32),
        cleanup_group_after_exit: true,
        failure_receipt: Some(artifacts.path().join("child-guard-unwind.txt")),
    };
    let mut metadata = format!(
        "stage=child_spawned\nargv={argv:?}\npid={pid}\nprocess_group={pid}\nmode=public_pipe\n"
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record rack ownership before taking pipes");
    let mut stdin = guard.child.stdin.take().expect("public rack stdin");
    let mut stdout = guard.child.stdout.take().expect("public MIDI stdout");
    let mut stderr = guard
        .child
        .stderr
        .take()
        .expect("public diagnostics stderr");
    for fd in [stdout.as_raw_fd(), stderr.as_raw_fd()] {
        // SAFETY: these are owned readers from the just-spawned product pipes.
        let flags = unsafe { nix::libc::fcntl(fd, nix::libc::F_GETFL) };
        assert!(
            flags >= 0,
            "read product pipe flags: {}",
            io::Error::last_os_error()
        );
        assert_eq!(
            unsafe { nix::libc::fcntl(fd, nix::libc::F_SETFL, flags | nix::libc::O_NONBLOCK) },
            0,
            "set product pipe readers nonblocking: {}",
            io::Error::last_os_error()
        );
    }
    let mut stdout_bytes = Vec::new();
    let mut stderr_bytes = Vec::new();
    let mut stdout_eof = false;
    let mut stdout_error = None;
    let startup_command = stdin.write_all(b"get tm_main inversion_probability\n");
    let startup_flush = if startup_command.is_ok() {
        stdin.flush()
    } else {
        Ok(())
    };
    let startup_deadline = Instant::now() + Duration::from_secs(5);
    let mut startup_done = false;
    let mut startup_error = None;
    while Instant::now() < startup_deadline {
        let mut chunk = [0u8; 4096];
        match stderr.read(&mut chunk) {
            Ok(0) => startup_error = Some("stderr reached EOF before startup/getter".to_owned()),
            Ok(count) => stderr_bytes.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => startup_error = Some(error.to_string()),
        }
        match stdout.read(&mut chunk) {
            Ok(0) => stdout_eof = true,
            Ok(count) => stdout_bytes.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => stdout_error = Some(error.to_string()),
        }
        let visible = String::from_utf8_lossy(&stderr_bytes);
        startup_done = visible.contains("paused at sample 0")
            && visible.contains("tm_main.inversion_probability=0.25");
        if startup_done
            || startup_error.is_some()
            || guard
                .child
                .try_wait()
                .expect("query rack during startup")
                .is_some()
        {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let before_close_status = guard.child.try_wait();
    let children = startup_done.then(|| {
        scoped_child_processes(pid)
            .unwrap_or_else(|error| panic!("cleanup process inventory failed: {error}"))
    });
    let worker_rows = children
        .as_ref()
        .map(|(_, _, rows)| rows.clone())
        .unwrap_or_default();
    let editor = worker_rows
        .iter()
        .find(|row| row.command.contains("--editor-worker"));
    let trace = worker_rows
        .iter()
        .find(|row| row.command.contains("--trace-worker"));
    let editor_pid = editor.map(|worker| worker.pid);
    let trace_pid = trace.map(|worker| worker.pid);
    let editor_dir = editor.and_then(|row| worker_directory(&row.command, "--editor-worker"));
    let trace_dir = trace.and_then(|row| worker_directory(&row.command, "--trace-worker"));
    std::fs::write(artifacts.path().join("startup.stderr.raw"), &stderr_bytes)
        .expect("preserve startup/getter bytes before closing stderr");
    let worker_process_raw = children
        .as_ref()
        .map_or(&[][..], |(_, processes, _)| &processes.stdout);
    std::fs::write(artifacts.path().join("workers.ps.raw"), worker_process_raw)
        .expect("preserve exact scoped worker inventory");
    let stderr_closed =
        startup_done && startup_error.is_none() && startup_command.is_ok() && startup_flush.is_ok();
    if stderr_closed {
        drop(stderr);
    }
    let trigger_write = if stderr_closed {
        stdin.write_all(b"status\n")
    } else {
        Err(io::Error::other(
            "status withheld because startup/getter was not observed",
        ))
    };
    let trigger_flush = if trigger_write.is_ok() {
        stdin.flush()
    } else {
        Ok(())
    };
    let exit_deadline = Instant::now() + Duration::from_secs(4);
    let mut exit_status = None;
    let mut wait_error = None;
    while Instant::now() < exit_deadline {
        let mut chunk = [0u8; 4096];
        match stdout.read(&mut chunk) {
            Ok(0) => stdout_eof = true,
            Ok(count) => stdout_bytes.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => stdout_error = Some(error.to_string()),
        }
        match guard.child.try_wait() {
            Ok(Some(status)) => {
                exit_status = Some(status);
                break;
            }
            Ok(None) => {}
            Err(error) => {
                wait_error = Some(error.to_string());
                break;
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
    if exit_status.is_some() {
        for _ in 0..8 {
            let mut chunk = [0u8; 4096];
            match stdout.read(&mut chunk) {
                Ok(0) => {
                    stdout_eof = true;
                    break;
                }
                Ok(count) => stdout_bytes.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => {
                    stdout_error = Some(error.to_string());
                    break;
                }
            }
        }
    }
    let editor_exists = editor_pid.map(owned_process_exists).transpose();
    let trace_exists = trace_pid.map(owned_process_exists).transpose();
    let editor_dir_exists = editor_dir.as_ref().map(|path| path.exists());
    let trace_dir_exists = trace_dir.as_ref().map(|path| path.exists());
    let group_after = owned_process_group_exists(pid as i32);
    metadata.push_str(&format!(
        "startup_command={startup_command:?}\nstartup_flush={startup_flush:?}\nstartup_done={startup_done}\nstartup_error={startup_error:?}\nbefore_close_status={before_close_status:?}\nworker_rows={worker_rows:?}\neditor_pid={editor_pid:?}\ntrace_pid={trace_pid:?}\neditor_dir={editor_dir:?}\ntrace_dir={trace_dir:?}\nstderr_reader_closed={stderr_closed}\ntrigger_write={trigger_write:?}\ntrigger_flush={trigger_flush:?}\nexit_status={exit_status:?}\nwait_error={wait_error:?}\nstdout_eof={stdout_eof}\nstdout_error={stdout_error:?}\nstdout_bytes={}\neditor_exists={editor_exists:?}\ntrace_exists={trace_exists:?}\neditor_dir_exists={editor_dir_exists:?}\ntrace_dir_exists={trace_dir_exists:?}\nowned_group_after_exit={group_after:?}\n",
        stdout_bytes.len()
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("preserve closed-stderr outcome before assertions");
    drop(stdin);
    drop(stdout);

    assert!(
        startup_command.is_ok() && startup_flush.is_ok(),
        "initial getter write failed; {metadata}"
    );
    assert!(
        startup_done,
        "startup notice and initial q getter were not both observed; {metadata}"
    );
    assert!(
        startup_error.is_none(),
        "stderr startup capture failed: {startup_error:?}; {metadata}"
    );
    assert!(
        before_close_status
            .as_ref()
            .is_ok_and(|status| status.is_none()),
        "rack exited before stderr close: {before_close_status:?}; {metadata}"
    );
    assert!(
        stderr_closed,
        "public stderr was not closed after getter; {metadata}"
    );
    assert!(
        editor_pid.is_some() && trace_pid.is_some(),
        "both direct workers were not inventoried; {metadata}"
    );
    assert!(
        editor_dir.is_some() && trace_dir.is_some(),
        "both worker directories were not identified; {metadata}"
    );
    assert!(
        trigger_write.is_ok() && trigger_flush.is_ok(),
        "post-close status trigger failed: {trigger_write:?} {trigger_flush:?}; {metadata}"
    );
    assert!(
        exit_status
            .as_ref()
            .is_some_and(|status| status.code() == Some(1)),
        "closed-stderr route did not exit naturally with code 1; {metadata}"
    );
    assert!(
        wait_error.is_none(),
        "rack wait failed: {wait_error:?}; {metadata}"
    );
    assert_eq!(
        editor_exists,
        Ok(Some(false)),
        "editor remained or became unobservable; {metadata}"
    );
    assert_eq!(
        trace_exists,
        Ok(Some(false)),
        "trace remained or became unobservable; {metadata}"
    );
    assert_eq!(
        editor_dir_exists,
        Some(false),
        "editor IPC path remained; {metadata}"
    );
    assert_eq!(
        trace_dir_exists,
        Some(false),
        "trace IPC path remained; {metadata}"
    );
    assert_eq!(
        group_after,
        Ok(false),
        "rack process group remained; {metadata}"
    );
    assert!(
        stdout_bytes.is_empty() && stdout_eof && stdout_error.is_none(),
        "stdout was not complete and empty; {metadata}"
    );
    drop(children);
    remove_artifacts(artifacts).expect("remove closed-stderr artifacts after assertions");
}

#[test]
fn pipe_eof_large_lines_burst_and_watch_cleanup_remain_ordered() {
    let fixture = cli::fixture();
    let final_line = cli::app_command(&fixture)
        .write_stdin(b"status")
        .output()
        .expect("run unterminated final status line");
    assert!(
        final_line.status.success(),
        "unterminated final status line failed: {:?}",
        final_line.stderr
    );
    let final_stderr = String::from_utf8_lossy(&final_line.stderr);
    assert!(final_stderr.contains("patch=<unloaded>"), "{final_stderr}");
    assert!(final_line.stdout.is_empty(), "status emitted MIDI bytes");
    let mut long_input = Vec::with_capacity(12 * 8193);
    for _ in 0..12 {
        long_input.extend(std::iter::repeat_n(b'x', 8192));
        long_input.push(b'\n');
    }
    let large_eof = cli::app_command(&fixture)
        .write_stdin(long_input)
        .output()
        .expect("run 12 maximum-length command lines");
    assert!(
        large_eof.status.success(),
        "12 maximum-length lines failed: {:?}",
        large_eof.stderr
    );
    let large_stderr = String::from_utf8_lossy(&large_eof.stderr);
    assert_eq!(
        large_stderr.matches("unknown command").count(),
        12,
        "all maximum-length lines must receive a response"
    );
    assert!(large_eof.stdout.is_empty(), "unknown commands emitted MIDI");
    let burst_input = b"help\nstatus\n".repeat(32);
    assert_eq!(burst_input.len(), 384);
    let burst = cli::app_command(&fixture)
        .write_stdin(burst_input.as_slice())
        .output()
        .expect("run alternating help/status command input");
    assert!(
        burst.status.success(),
        "64-command pipe burst failed: {:?}",
        burst.stderr
    );
    let burst_stderr = String::from_utf8_lossy(&burst.stderr);
    let help_positions = burst_stderr
        .match_indices("help | play")
        .map(|(offset, _)| offset)
        .collect::<Vec<_>>();
    let status_positions = burst_stderr
        .match_indices("patch=<unloaded>")
        .map(|(offset, _)| offset)
        .collect::<Vec<_>>();
    assert_eq!(help_positions.len(), 32, "{burst_stderr}");
    assert_eq!(status_positions.len(), 32, "{burst_stderr}");
    assert!(
        help_positions
            .iter()
            .zip(&status_positions)
            .all(|(help, status)| help < status)
            && help_positions
                .windows(2)
                .zip(status_positions.windows(2))
                .all(|(help, status)| status[0] < help[1]),
        "64 alternating help/status responses lost input order"
    );
    assert!(burst.stdout.is_empty(), "help/status burst emitted MIDI");
    let patch = resource("turing-machine-midi.ron");
    let final_watch = cli::app_command(&fixture)
        .args([OsString::from("--patch"), patch.as_os_str().to_owned()])
        .write_stdin(b"watch on\nset tm_main inversion_probability 0.75\n")
        .output()
        .expect("run watch mutation followed by EOF");
    assert!(
        final_watch.status.success(),
        "final watch mutation before EOF failed: {:?}",
        final_watch.stderr
    );
    let watch_stderr = String::from_utf8_lossy(&final_watch.stderr);
    let mutation = watch_stderr
        .find("change=Core(ParameterChanged")
        .expect("final watch mutation was delivered");
    let reset = watch_stderr
        .find("change=Reset { source: DirectApi }")
        .expect("pipe EOF cleanup Reset was delivered");
    assert!(reset > mutation, "cleanup Reset preceded final mutation");
    assert!(
        watch_stderr.contains("inversion_probability"),
        "{watch_stderr}"
    );
    assert!(watch_stderr.contains("0.75"), "{watch_stderr}");
    assert!(final_watch.stdout.is_empty(), "watch mutation emitted MIDI");
    cli::finish_fixture(fixture);
}

#[test]
fn shutdown_rejected_commands_preserve_live_patch_and_watch_state() {
    let fixture = cli::fixture();
    let missing_root = fixture.path().join("missing-save-root");
    std::fs::create_dir(&missing_root).expect("create controlled missing-save root");
    std::fs::remove_dir(&missing_root).expect("remove controlled missing-save root");
    let missing_patch = missing_root.join("missing.ron");
    let missing_save = missing_root.join("live.ron");
    let patch = resource("turing-machine-lfo.ron");
    let commands = format!(
        "watch on\nset tm_main inversion_probability 0.375\nget tm_main inversion_probability\nset tm_main inversion_probability 1.5\nget tm_main inversion_probability\nload {}\nget tm_main inversion_probability\nstatus\nsave {}\nget tm_main inversion_probability\nstatus\nnote edit 0 (\"must not land\", None)\nnote list\nlabel set module missing display_name \"must not land\"\nlabel get rack display_name\nset tm_main inversion_probability 0.5\nget tm_main inversion_probability\nquit\n",
        missing_patch.display(),
        missing_save.display()
    );
    let output = cli::app_command(&fixture)
        .args([OsString::from("--patch"), patch.as_os_str().to_owned()])
        .write_stdin(commands.as_bytes())
        .output()
        .expect("run rejected-command patch lifecycle");
    assert!(
        output.status.success(),
        "rejected-command session failed: {:?}",
        output.stderr
    );
    assert!(
        !missing_save.exists(),
        "failed save created a file under a missing directory"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr
            .matches("tm_main.inversion_probability=0.375")
            .count()
            >= 4,
        "q=0.375 did not survive invalid set/load/save: {stderr}"
    );
    assert!(
        stderr.contains("tm_main.inversion_probability=0.5"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("must not land"),
        "rejected mutation appeared: {stderr}"
    );
    assert!(stderr.contains("oxurack: no notes"), "{stderr}");
    assert!(
        stderr.contains("None"),
        "unchanged label getter omitted None: {stderr}"
    );
    assert!(stderr.contains("observation watch on"), "{stderr}");
    assert!(
        output.stdout.is_empty(),
        "rejected command flow emitted MIDI"
    );
    cli::finish_fixture(fixture);
}

#[test]
fn public_lfo_patch_save_reload_and_finite_play_preserve_patch_data() {
    let artifacts = cli::fixture();
    let source = resource("turing-machine-lfo.ron");
    let saved = artifacts.path().join("saved-lfo.ron");
    let save_input = format!(
        "set tm_main inversion_probability 0.75\nnote add (\"interactive LFO note\", Some(\"Duncan\"))\nsave {}\nquit\n",
        saved.display()
    );
    let save = cli::app_command(&artifacts)
        .args([OsString::from("--patch"), source.as_os_str().to_owned()])
        .write_stdin(save_input.as_bytes())
        .output()
        .expect("save and quit the public LFO patch");
    assert!(
        save.status.success(),
        "public LFO save failed; stderr={:?}",
        save.stderr
    );
    assert!(saved.is_file(), "public save did not create the LFO Patch");
    let saved_text = String::from_utf8_lossy(&save.stderr);
    assert!(
        saved_text.contains("inversion_probability=0.75"),
        "{saved_text}"
    );
    assert!(
        saved_text.contains("note added") && saved_text.contains("saved"),
        "{saved_text}"
    );
    assert!(save.stdout.is_empty(), "save process emitted MIDI");

    let reload = cli::app_command(&artifacts)
        .args([OsString::from("--patch"), saved.as_os_str().to_owned()])
        .write_stdin(b"get tm_main inversion_probability\nnote list\nquit\n")
        .output()
        .expect("reload and inspect the saved LFO patch");
    assert!(
        reload.status.success(),
        "saved LFO reload failed; stderr={:?}",
        reload.stderr
    );
    let reload_text = String::from_utf8_lossy(&reload.stderr);
    assert!(
        reload_text.contains("inversion_probability=0.75"),
        "{reload_text}"
    );
    assert!(
        reload_text.contains("interactive LFO note") && reload_text.contains("Duncan"),
        "{reload_text}"
    );
    assert!(reload.stdout.is_empty(), "read-only reload emitted MIDI");

    let csv = artifacts.path().join("saved-lfo.csv");
    let play = cli::app_command(&artifacts)
        .args([
            OsString::from("run"),
            OsString::from("--patch"),
            OsString::from(saved.as_os_str()),
            OsString::from("--samples"),
            OsString::from("2000"),
            OsString::from("--scope-csv"),
            OsString::from(csv.as_os_str()),
        ])
        .output()
        .expect("run the saved LFO patch for 2000 samples");
    assert!(
        play.status.success(),
        "finite saved LFO run failed; stderr={:?}",
        play.stderr
    );
    let rows = strict_midi_trace_rows(&play.stdout).expect("complete strict saved-LFO MIDI");
    assert!(rows > 0, "saved LFO playback produced no MIDI");
    let csv_text = std::fs::read_to_string(&csv).expect("saved-LFO Scope CSV");
    assert!(
        csv_text.starts_with("sample,record,module,port,value_kind,value,status,data1,data2\n")
    );
    assert!(csv_text.lines().count() > 1, "saved-LFO Scope CSV is empty");

    println!(
        "public LFO save/reload/play: saved q=0.75 and authored Duncan note; fresh load recovered both; finite run emitted {rows} strict MIDI rows and nonempty Scope CSV"
    );
    cli::finish_fixture(artifacts);
}

#[cfg(unix)]
struct HostedRackGuard {
    child: Child,
    owned_group: i32,
    armed: bool,
}

#[cfg(unix)]
impl HostedRackGuard {
    fn new(child: Child, owned_group: i32) -> Self {
        Self {
            child,
            owned_group,
            armed: true,
        }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

#[cfg(unix)]
impl Drop for HostedRackGuard {
    fn drop(&mut self) {
        if self.armed {
            // SAFETY: the foreground host created and owns this process group;
            // it contains only this host, its rack, and that rack's helpers.
            unsafe {
                nix::libc::kill(-self.owned_group, nix::libc::SIGKILL);
            }
        }
    }
}

#[cfg(unix)]
#[derive(Clone, Debug)]
struct CleanupObservationTicket {
    request_id: String,
    request_path: PathBuf,
    receipt_path: PathBuf,
    host_pid: u32,
    rack_pid: u32,
    helper_pids: [u32; 2],
    worker_dirs: [PathBuf; 2],
}

#[cfg(unix)]
#[derive(Clone, Debug)]
struct CleanupObservationRequest {
    ticket: CleanupObservationTicket,
    armed: bool,
    origin: String,
    deadline_epoch_ms: Option<u128>,
    remaining_ms: Option<u64>,
}

#[cfg(unix)]
fn atomic_replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "atomic record has no parent")
    })?;
    let filename = path.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "atomic record has no filename")
    })?;
    let sequence = NEXT_CLEANUP_RECORD.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(
        ".{}.{}.{}.tmp",
        filename.to_string_lossy(),
        std::process::id(),
        sequence
    ));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    if let Err(error) = std::fs::rename(&temporary, path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}

#[cfg(unix)]
fn parse_cleanup_observation_request(
    source: &str,
    expected_host_pid: u32,
    expected_rack_pid: u32,
) -> Result<CleanupObservationRequest, String> {
    let value: serde_json::Value =
        serde_json::from_str(source).map_err(|error| format!("decode cleanup request: {error}"))?;
    let field = |name: &str| {
        value
            .get(name)
            .ok_or_else(|| format!("cleanup request omitted {name}"))
    };
    let text = |name: &str| {
        field(name)?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("cleanup request {name} was not text"))
    };
    let number = |name: &str| {
        field(name)?
            .as_u64()
            .map(u32::try_from)
            .transpose()
            .map_err(|_| format!("cleanup request {name} exceeded u32"))?
            .ok_or_else(|| format!("cleanup request {name} was not an unsigned integer"))
    };
    let request_id = text("request_id")?;
    if request_id.is_empty() {
        return Err("cleanup request identity was empty".to_owned());
    }
    let host_pid = number("host_pid")?;
    let rack_pid = number("rack_pid")?;
    if host_pid != expected_host_pid || rack_pid != expected_rack_pid || host_pid == rack_pid {
        return Err(format!(
            "cleanup request owner mismatch: expected {expected_host_pid}/{expected_rack_pid}, got {host_pid}/{rack_pid}"
        ));
    }
    let helper_values = field("helper_pids")?
        .as_array()
        .ok_or_else(|| "cleanup request helper_pids was not an array".to_owned())?;
    if helper_values.len() != 2 {
        return Err(format!(
            "cleanup request needs exactly two helper PIDs, got {}",
            helper_values.len()
        ));
    }
    let helpers = helper_values
        .iter()
        .map(|value| {
            value
                .as_u64()
                .and_then(|pid| u32::try_from(pid).ok())
                .filter(|pid| *pid > 0 && *pid != host_pid && *pid != rack_pid)
                .ok_or_else(|| "cleanup request helper PID was invalid".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if helpers[0] == helpers[1] {
        return Err("cleanup request helper PIDs were duplicated".to_owned());
    }
    let path_values = field("worker_dirs")?
        .as_array()
        .ok_or_else(|| "cleanup request worker_dirs was not an array".to_owned())?;
    if path_values.len() != 2 {
        return Err(format!(
            "cleanup request needs exactly two worker paths, got {}",
            path_values.len()
        ));
    }
    let paths = path_values
        .iter()
        .map(|value| {
            let path = value
                .as_str()
                .ok_or_else(|| "cleanup request worker path was not text".to_owned())?;
            let path = PathBuf::from(path);
            if !path.is_absolute() {
                return Err("cleanup request worker path was not absolute".to_owned());
            }
            Ok(path)
        })
        .collect::<Result<Vec<_>, String>>()?;
    if paths[0] == paths[1] {
        return Err("cleanup request worker paths were duplicated".to_owned());
    }
    let phase = text("phase")?;
    let armed = match phase.as_str() {
        "registered" => false,
        "armed" => true,
        _ => return Err(format!("cleanup request phase was invalid: {phase}")),
    };
    let origin = value
        .get("origin")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unlabelled cleanup observation")
        .to_owned();
    let deadline_epoch_ms = value
        .get("deadline_epoch_ms")
        .and_then(serde_json::Value::as_u64)
        .map(u128::from);
    let remaining_ms = value
        .get("remaining_ms")
        .and_then(serde_json::Value::as_u64);
    if armed && (deadline_epoch_ms.is_none() || remaining_ms.is_none()) {
        return Err("armed cleanup request omitted its deadline budget".to_owned());
    }
    Ok(CleanupObservationRequest {
        ticket: CleanupObservationTicket {
            request_id,
            request_path: PathBuf::new(),
            receipt_path: PathBuf::new(),
            host_pid,
            rack_pid,
            helper_pids: [helpers[0], helpers[1]],
            worker_dirs: [paths[0].clone(), paths[1].clone()],
        },
        armed,
        origin,
        deadline_epoch_ms,
        remaining_ms,
    })
}

#[cfg(unix)]
fn cleanup_bracket_witness(
    rack_live_before: bool,
    rack_live_after: bool,
    helpers_absent: bool,
    paths_absent: bool,
    termios_equal: bool,
) -> bool {
    rack_live_before && rack_live_after && helpers_absent && paths_absent && termios_equal
}

#[cfg(unix)]
#[test]
fn cleanup_observation_request_requires_two_exact_helpers_and_paths() {
    let valid = serde_json::json!({
        "request_id": "test-1",
        "phase": "armed",
        "origin": "control",
        "host_pid": 10,
        "rack_pid": 11,
        "helper_pids": [12, 13],
        "worker_dirs": ["/tmp/editor-11", "/tmp/trace-11"],
        "deadline_epoch_ms": 1234,
        "remaining_ms": 2500,
    });
    let parsed = parse_cleanup_observation_request(&valid.to_string(), 10, 11)
        .expect("two exact helper identities and owned paths are accepted");
    assert!(parsed.armed);
    assert_eq!(parsed.ticket.helper_pids, [12, 13]);
    assert_eq!(
        parsed.ticket.worker_dirs,
        [
            PathBuf::from("/tmp/editor-11"),
            PathBuf::from("/tmp/trace-11")
        ]
    );

    for invalid in [
        serde_json::json!({
            "request_id": "missing-helper", "phase": "armed", "host_pid": 10,
            "rack_pid": 11, "helper_pids": [12], "worker_dirs": ["/tmp/editor", "/tmp/trace"],
            "deadline_epoch_ms": 1234, "remaining_ms": 2500
        }),
        serde_json::json!({
            "request_id": "duplicate-helper", "phase": "armed", "host_pid": 10,
            "rack_pid": 11, "helper_pids": [12, 12], "worker_dirs": ["/tmp/editor", "/tmp/trace"],
            "deadline_epoch_ms": 1234, "remaining_ms": 2500
        }),
        serde_json::json!({
            "request_id": "relative-path", "phase": "armed", "host_pid": 10,
            "rack_pid": 11, "helper_pids": [12, 13], "worker_dirs": ["editor", "/tmp/trace"],
            "deadline_epoch_ms": 1234, "remaining_ms": 2500
        }),
        serde_json::json!({
            "request_id": "wrong-rack", "phase": "armed", "host_pid": 10,
            "rack_pid": 99, "helper_pids": [12, 13], "worker_dirs": ["/tmp/editor", "/tmp/trace"],
            "deadline_epoch_ms": 1234, "remaining_ms": 2500
        }),
        serde_json::json!({
            "request_id": "missing-deadline", "phase": "armed", "host_pid": 10,
            "rack_pid": 11, "helper_pids": [12, 13], "worker_dirs": ["/tmp/editor", "/tmp/trace"]
        }),
    ] {
        assert!(
            parse_cleanup_observation_request(&invalid.to_string(), 10, 11).is_err(),
            "invalid request was accepted: {invalid}"
        );
    }
}

#[cfg(unix)]
#[test]
fn cleanup_observation_witness_rejects_each_unavailable_predicate() {
    assert!(cleanup_bracket_witness(true, true, true, true, true));
    assert!(!cleanup_bracket_witness(false, true, true, true, true));
    assert!(!cleanup_bracket_witness(true, false, true, true, true));
    assert!(!cleanup_bracket_witness(true, true, false, true, true));
    assert!(!cleanup_bracket_witness(true, true, true, false, true));
    assert!(!cleanup_bracket_witness(true, true, true, true, false));
}

#[cfg(unix)]
fn wall_clock_epoch_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

#[cfg(unix)]
fn cleanup_probe_attempt(
    rack: &mut HostedRackGuard,
    request: &CleanupObservationRequest,
    baseline: &Result<nix::sys::termios::Termios, nix::errno::Errno>,
) -> serde_json::Value {
    let started_ms = wall_clock_epoch_ms();
    let child_before = rack.child.try_wait();
    let helper_probes = request
        .ticket
        .helper_pids
        .iter()
        .map(|pid| {
            let probe = owned_process_exists(*pid);
            serde_json::json!({
                "pid": pid,
                "signal_zero": format!("{probe:?}"),
                "absent": matches!(&probe, Ok(false)),
            })
        })
        .collect::<Vec<_>>();
    let helper_probes_absent = helper_probes
        .iter()
        .all(|probe| probe.get("absent").and_then(serde_json::Value::as_bool) == Some(true));
    let path_probes = request
        .ticket
        .worker_dirs
        .iter()
        .map(|path| {
            let probe = path.try_exists();
            serde_json::json!({
                "path": path,
                "try_exists": format!("{probe:?}"),
                "absent": matches!(&probe, Ok(false)),
            })
        })
        .collect::<Vec<_>>();
    let paths_absent = path_probes
        .iter()
        .all(|probe| probe.get("absent").and_then(serde_json::Value::as_bool) == Some(true));
    // SAFETY: the hosted adapter inherited stdin as the owned controlling PTY
    // slave and keeps that descriptor open through the rack wait.
    let terminal_fd = unsafe { std::os::fd::BorrowedFd::borrow_raw(nix::libc::STDIN_FILENO) };
    let current = nix::sys::termios::tcgetattr(terminal_fd);
    let child_after = rack.child.try_wait();
    let attrs_equal = baseline
        .as_ref()
        .ok()
        .zip(current.as_ref().ok())
        .is_some_and(|(before, after)| before == after);
    let child_live_before = matches!(&child_before, Ok(None));
    let child_live_after = matches!(&child_after, Ok(None));
    let witness = cleanup_bracket_witness(
        child_live_before,
        child_live_after,
        helper_probes_absent,
        paths_absent,
        attrs_equal,
    );
    serde_json::json!({
        "started_epoch_ms": started_ms,
        "finished_epoch_ms": wall_clock_epoch_ms(),
        "owner_pid": request.ticket.host_pid,
        "rack_pid": request.ticket.rack_pid,
        "rack_child_before": format!("{child_before:?}"),
        "rack_child_after": format!("{child_after:?}"),
        "rack_live_before": child_live_before,
        "rack_live_after": child_live_after,
        "helper_probes": helper_probes,
        "paths": path_probes,
        "baseline_termios": format!("{baseline:?}"),
        "current_termios": format!("{current:?}"),
        "termios_equal": attrs_equal,
        "witness": witness,
    })
}

#[cfg(unix)]
fn cleanup_receipt(
    request: &CleanupObservationRequest,
    attempt: Option<serde_json::Value>,
    attempt_count: usize,
    terminal_error: Option<String>,
) -> serde_json::Value {
    let witness = attempt
        .as_ref()
        .and_then(|attempt| attempt.get("witness"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    serde_json::json!({
        "request_id": request.ticket.request_id,
        "origin": request.origin,
        "owner_pid": request.ticket.host_pid,
        "rack_pid": request.ticket.rack_pid,
        "helper_pids": request.ticket.helper_pids,
        "worker_dirs": request.ticket.worker_dirs,
        "deadline_epoch_ms": request.deadline_epoch_ms,
        "remaining_ms": request.remaining_ms,
        "attempt_count": attempt_count,
        "witness": witness,
        "terminal_error": terminal_error,
        "attempt": attempt,
    })
}

#[cfg(unix)]
fn persist_cleanup_receipt(
    request: &CleanupObservationRequest,
    attempt: Option<serde_json::Value>,
    attempt_count: usize,
    terminal_error: Option<String>,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(&cleanup_receipt(
        request,
        attempt,
        attempt_count,
        terminal_error,
    ))
    .map_err(|error| format!("encode cleanup observation receipt: {error}"))?;
    atomic_replace(&request.ticket.receipt_path, &bytes)
        .map_err(|error| format!("atomically write cleanup observation receipt: {error}"))
}

#[cfg(unix)]
fn wait_rack_with_cleanup_observation(
    rack: &mut HostedRackGuard,
    wait_deadline: Instant,
    request_path: &Path,
    receipt_path: &Path,
    host_pid: u32,
    baseline: &Result<nix::sys::termios::Termios, nix::errno::Errno>,
) -> Result<Option<ExitStatus>, String> {
    let mut last_request = None;
    let mut last_attempt = None;
    let mut attempt_count = 0usize;
    let mut receipt_finished = false;
    let mut local_observation_deadline = None;
    loop {
        let status = rack
            .child
            .try_wait()
            .map_err(|error| format!("wait hosted rack child: {error}"))?;
        if !receipt_finished && request_path.exists() {
            let source = std::fs::read_to_string(request_path).map_err(|error| {
                format!("read cleanup request {}: {error}", request_path.display())
            })?;
            let mut request =
                parse_cleanup_observation_request(&source, host_pid, rack.child.id())?;
            request.ticket.request_path = request_path.to_path_buf();
            request.ticket.receipt_path = receipt_path.to_path_buf();
            if request.armed
                && let Some(remaining_ms) = request.remaining_ms
            {
                let observation_deadline = *local_observation_deadline
                    .get_or_insert_with(|| Instant::now() + Duration::from_millis(remaining_ms));
                last_request = Some(request.clone());
                if Instant::now() >= observation_deadline {
                    persist_cleanup_receipt(
                        &request,
                        last_attempt.clone(),
                        attempt_count,
                        Some(
                            "observation deadline expired without a live cleanup bracket"
                                .to_owned(),
                        ),
                    )?;
                    receipt_finished = true;
                } else {
                    let attempt = cleanup_probe_attempt(rack, &request, baseline);
                    attempt_count = attempt_count.saturating_add(1);
                    let witness =
                        attempt.get("witness").and_then(serde_json::Value::as_bool) == Some(true);
                    let child_exited = attempt
                        .get("rack_live_after")
                        .and_then(serde_json::Value::as_bool)
                        == Some(false);
                    let expired = Instant::now() >= observation_deadline;
                    last_attempt = Some(attempt);
                    if witness && !expired {
                        persist_cleanup_receipt(
                            &request,
                            last_attempt.clone(),
                            attempt_count,
                            None,
                        )?;
                        receipt_finished = true;
                    } else if child_exited || status.is_some() {
                        persist_cleanup_receipt(
                            &request,
                            last_attempt.clone(),
                            attempt_count,
                            Some("rack child exited before a live cleanup bracket".to_owned()),
                        )?;
                        receipt_finished = true;
                    } else if expired {
                        persist_cleanup_receipt(
                            &request,
                            last_attempt.clone(),
                            attempt_count,
                            Some(
                                "observation deadline expired without a live cleanup bracket"
                                    .to_owned(),
                            ),
                        )?;
                        receipt_finished = true;
                    }
                }
            }
        }
        if let Some(status) = status {
            if !receipt_finished && let Some(request) = last_request.as_ref() {
                persist_cleanup_receipt(
                    request,
                    last_attempt.clone(),
                    attempt_count,
                    Some("rack child exited before a live cleanup bracket".to_owned()),
                )?;
            }
            return Ok(Some(status));
        }
        if Instant::now() >= wait_deadline {
            if !receipt_finished && let Some(request) = last_request.as_ref() {
                persist_cleanup_receipt(
                    request,
                    last_attempt.clone(),
                    attempt_count,
                    Some("hosted rack wait deadline expired".to_owned()),
                )?;
            }
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(unix)]
#[test]
#[ignore = "invoked as an owned foreground-session host by PTY integration cases"]
fn owned_pty_host_adapter() {
    let metadata_path =
        PathBuf::from(std::env::var_os("OXURACK_TEST_HOST_METADATA").expect("host metadata path"));
    let stdout_path = metadata_path.with_file_name("product-midi.stdout.raw");
    let cleanup_request_path = metadata_path.with_extension("cleanup-request.json");
    let cleanup_receipt_path = metadata_path.with_extension("cleanup-observation.json");
    let patch = std::env::var_os("OXURACK_TEST_HOST_PATCH").expect("host Patch path");
    let release_path = metadata_path.with_extension("release");
    let fail_metadata = std::env::var_os("OXURACK_TEST_HOST_FAIL_METADATA").is_some();
    let stdout_mode = std::env::var("OXURACK_TEST_HOST_STDOUT_MODE").unwrap_or_default();
    let held_stdout = stdout_mode == "held-prefilled";
    let closed_stdout = stdout_mode == "closed-reader";
    let stdout_prefilled =
        std::env::var("OXURACK_TEST_HOST_STDOUT_PREFILL").as_deref() == Ok("yes");
    let host_pid = std::process::id();
    let host_sid = nix::unistd::getsid(None)
        .expect("query host session id")
        .as_raw();
    let host_pgid = nix::unistd::getpgrp().as_raw();
    let foreground = nix::unistd::tcgetpgrp(std::io::stdin())
        .expect("query foreground process group on owned stdin")
        .as_raw();
    let owned_group = host_pgid;
    // SAFETY: stdin is the owned foreground-session PTY slave inherited from
    // the integration test and remains open throughout the hosted rack wait.
    let terminal_fd = unsafe { std::os::fd::BorrowedFd::borrow_raw(nix::libc::STDIN_FILENO) };
    let baseline_termios = nix::sys::termios::tcgetattr(terminal_fd);
    let (stdout_reader, stdout_writer) = if held_stdout || closed_stdout {
        let mut descriptors = [-1; 2];
        // SAFETY: pipe initializes exactly two owned descriptors on success.
        if unsafe { nix::libc::pipe(descriptors.as_mut_ptr()) } == -1 {
            panic!(
                "create controlled product stdout pipe: {}",
                io::Error::last_os_error()
            );
        }
        // SAFETY: both descriptors were just created by pipe and are unique.
        let reader = unsafe { OwnedFd::from_raw_fd(descriptors[0]) };
        // SAFETY: both descriptors were just created by pipe and are unique.
        let writer = unsafe { OwnedFd::from_raw_fd(descriptors[1]) };
        if closed_stdout {
            drop(reader);
            std::fs::write(metadata_path.with_file_name("product-midi.prefill.raw"), [])
                .expect("record deliberately closed stdout reader");
            (None, Some(writer))
        } else if stdout_prefilled {
            // SAFETY: fcntl only changes status flags on this owned pipe writer.
            let original_flags =
                unsafe { nix::libc::fcntl(writer.as_raw_fd(), nix::libc::F_GETFL) };
            assert!(
                original_flags >= 0,
                "read stdout pipe flags: {}",
                io::Error::last_os_error()
            );
            // SAFETY: set O_NONBLOCK on the owned writer for bounded prefill.
            assert_eq!(
                unsafe {
                    nix::libc::fcntl(
                        writer.as_raw_fd(),
                        nix::libc::F_SETFL,
                        original_flags | nix::libc::O_NONBLOCK,
                    )
                },
                0,
                "set nonblocking stdout prefill writer: {}",
                io::Error::last_os_error()
            );
            let chunk = b"HARNESS_PREFILL\n";
            let mut prefill = Vec::new();
            loop {
                // SAFETY: chunk is readable for its full length; writer is an owned pipe endpoint.
                let written = unsafe {
                    nix::libc::write(writer.as_raw_fd(), chunk.as_ptr().cast(), chunk.len())
                };
                if written > 0 {
                    prefill.extend_from_slice(&chunk[..written as usize]);
                    continue;
                }
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::WouldBlock {
                    break;
                }
                panic!("prefill controlled product stdout pipe: {error}");
            }
            assert!(
                !prefill.is_empty(),
                "controlled stdout pipe accepted no prefill"
            );
            // SAFETY: restore the original writer flags before the rack inherits it.
            assert_eq!(
                unsafe { nix::libc::fcntl(writer.as_raw_fd(), nix::libc::F_SETFL, original_flags) },
                0,
                "restore blocking stdout writer: {}",
                io::Error::last_os_error()
            );
            std::fs::write(
                metadata_path.with_file_name("product-midi.prefill.raw"),
                &prefill,
            )
            .expect("preserve exact harness stdout prefill");
            (Some(reader), Some(writer))
        } else {
            std::fs::write(metadata_path.with_file_name("product-midi.prefill.raw"), [])
                .expect("record empty held stdout fixture");
            (Some(reader), Some(writer))
        }
    } else {
        (None, None)
    };
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .args([OsString::from("--patch"), patch])
        .stdin(Stdio::inherit())
        .stdout(match stdout_writer {
            Some(writer) => Stdio::from(writer),
            None => Stdio::piped(),
        })
        .stderr(Stdio::inherit())
        .env("TERM", "xterm-256color")
        .env("OXURACK_RACK_LIVE_TEST_POST_REAP_MS", "150");
    let rack = command.spawn().expect("spawn rack under Rust PTY host");
    // Drop the retained Stdio configuration now: in held-pipe mode it owns
    // another writer descriptor, which would prevent EOF after rack exit.
    drop(command);
    // Own the rack and its inherited foreground group before any fallible
    // receipt write or capture setup.
    let mut rack = HostedRackGuard::new(rack, owned_group);
    let rack_pid = rack.child.id();
    let metadata = format!(
        "host_pid={host_pid}\nhost_sid={host_sid}\nhost_pgid={host_pgid}\nforeground_pgid={foreground}\nrack_pid={rack_pid}\nstdout_mode={}\n",
        if held_stdout {
            if stdout_prefilled {
                "harness-prefilled-pipe"
            } else {
                "harness-held-empty-pipe"
            }
        } else if closed_stdout {
            "reader-closed-before-spawn"
        } else {
            "host-drain-reader"
        }
    );
    let metadata_write = atomic_replace(&metadata_path, metadata.as_bytes());
    if fail_metadata {
        assert!(
            metadata_write.is_err(),
            "injected metadata path unexpectedly succeeded"
        );
        let failure_record = PathBuf::from(
            std::env::var_os("OXURACK_TEST_HOST_FAILURE_RECEIPT")
                .expect("injected failure receipt path"),
        );
        std::fs::write(
            &failure_record,
            format!(
                "stage=metadata_write_failed\nhost_pid={host_pid}\nrack_pid={rack_pid}\nowned_group={owned_group}\nworker_pids=unobserved\nmetadata_path={}\nmetadata_error={metadata_write:?}\n",
                metadata_path.display(),
            ),
        )
        .expect("record host/rack identities before RAII group cleanup");
        // Returning drops HostedRackGuard; its group kill covers the rack and
        // any helpers even though the host itself is the group leader.
        return;
    }
    metadata_write.expect("write rack PID after immediate RAII ownership");
    let (stdout_tx, stdout_rx) = std::sync::mpsc::sync_channel(1);
    let stdout_reader = if closed_stdout {
        None
    } else {
        let stdout: Box<dyn Read + Send> = if held_stdout {
            Box::new(std::fs::File::from(
                stdout_reader.expect("held mode owns the product stdout reader"),
            ))
        } else {
            Box::new(rack.child.stdout.take().expect("rack MIDI stdout pipe"))
        };
        let reader_release_path = release_path.clone();
        Some(thread::spawn(move || {
            if held_stdout {
                while !reader_release_path.is_file() {
                    thread::sleep(Duration::from_millis(5));
                }
            }
            let captured = read_bounded(stdout, stdout_path);
            let _ = stdout_tx.send(captured);
        }))
    };
    let wait_result = wait_rack_with_cleanup_observation(
        &mut rack,
        Instant::now() + PROCESS_LIMIT,
        &cleanup_request_path,
        &cleanup_receipt_path,
        host_pid,
        &baseline_termios,
    );
    let status = wait_result.as_ref().ok().and_then(Option::as_ref);
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    let status_receipt = serde_json::json!({
        "rack_status": status.map(|status| format!("{status:?}")),
        "rack_code": status.and_then(ExitStatus::code),
        "rack_signal": status.and_then(ExitStatusExt::signal),
        "rack_success": status.is_some_and(ExitStatus::success),
    });
    atomic_replace(
        &metadata_path.with_extension("rack-status.json"),
        &serde_json::to_vec_pretty(&status_receipt).expect("serialize rack status receipt"),
    )
    .expect("write actual rack status before stdout capture completion");
    let capture_result = if closed_stdout {
        None
    } else {
        stdout_rx.recv_timeout(CLEANUP_LIMIT).ok()
    };
    let reader_deadline = Instant::now() + CLEANUP_LIMIT;
    while stdout_reader
        .as_ref()
        .is_some_and(|reader| !reader.is_finished())
        && Instant::now() < reader_deadline
    {
        thread::sleep(Duration::from_millis(5));
    }
    let reader_joined =
        stdout_reader.is_none_or(|reader| reader.is_finished() && reader.join().is_ok());
    let receipt = serde_json::json!({
        "rack_status": status.map(|status| format!("{status:?}")),
        "rack_code": status.and_then(ExitStatus::code),
        "rack_signal": status.and_then(ExitStatusExt::signal),
        "rack_success": status.is_some_and(ExitStatus::success),
        "wait_error": wait_result.as_ref().err(),
        "wait_timed_out": matches!(&wait_result, Ok(None)),
        "stdout_reader_started": !closed_stdout,
        "stdout_reader_completed": (!closed_stdout).then_some(capture_result.is_some()),
        "stdout_reader_joined": (!closed_stdout).then_some(reader_joined),
        "stdout_bytes": if closed_stdout { None } else { capture_result.as_ref().map(|captured| captured.bytes.len()) },
        "stdout_overflow": if closed_stdout { None } else { capture_result.as_ref().map(|captured| captured.overflow) },
        "stdout_error": if closed_stdout { None } else { capture_result.as_ref().and_then(|captured| captured.error.clone()) },
    });
    let receipt_write = atomic_replace(
        &metadata_path.with_extension("exit.json"),
        &serde_json::to_vec_pretty(&receipt).expect("serialize rack exit receipt"),
    );
    receipt_write.expect("write bounded rack status and stdout capture receipt");
    let release_deadline = Instant::now() + PROCESS_LIMIT;
    while !release_path.is_file() && Instant::now() < release_deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(
        release_path.is_file(),
        "outer observer did not release the rack group"
    );
    assert!(
        status.is_some(),
        "rack did not exit within the bounded host wait"
    );
    assert!(
        closed_stdout || (capture_result.is_some() && reader_joined),
        "rack stdout capture did not complete cleanly"
    );
    assert!(
        closed_stdout
            || capture_result
                .as_ref()
                .is_some_and(|captured| !captured.overflow && captured.error.is_none()),
        "rack stdout capture reported overflow or an error"
    );
    rack.disarm();
}

#[cfg(unix)]
struct HostedPtySession {
    artifacts: TempDir,
    master: OwnedFd,
    slave_path: PathBuf,
    product_slave_blocking: bool,
    guard: ChildGuard,
    raw_path: PathBuf,
    input_path: PathBuf,
    captured: Vec<u8>,
    baseline: nix::sys::termios::Termios,
    host_pid: u32,
    rack_pid: u32,
    metadata_path: PathBuf,
    cleanup_ticket: Option<CleanupObservationTicket>,
    metadata: String,
    host_status: Option<ExitStatus>,
    termios_restored: Option<bool>,
    held_stdout: bool,
    closed_stdout: bool,
    stdout_prefilled: bool,
    terminal_prefilled: bool,
    prefilled_stdout: Vec<u8>,
    prefilled_terminal: Vec<u8>,
    started_at: Instant,
}

#[cfg(unix)]
fn prefill_pty_slave(slave: &OwnedFd) -> io::Result<Vec<u8>> {
    prefill_pty_fd(slave.as_raw_fd(), b'H')
}

#[cfg(unix)]
fn prefill_pty_fd(fd: i32, byte: u8) -> io::Result<Vec<u8>> {
    // SAFETY: F_GETFL reads flags from this owned PTY slave descriptor.
    let original_flags = unsafe { nix::libc::fcntl(fd, nix::libc::F_GETFL) };
    if original_flags == -1 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: O_NONBLOCK is temporary and restored before the child is spawned.
    if unsafe {
        nix::libc::fcntl(
            fd,
            nix::libc::F_SETFL,
            original_flags | nix::libc::O_NONBLOCK,
        )
    } == -1
    {
        return Err(io::Error::last_os_error());
    }
    let result = (|| {
        let chunk = [byte; 4096];
        let mut filled = Vec::new();
        loop {
            // SAFETY: chunk is readable and the PTY descriptor is owned by this test.
            let written = unsafe { nix::libc::write(fd, chunk.as_ptr().cast(), chunk.len()) };
            if written > 0 {
                filled.extend_from_slice(&chunk[..written as usize]);
                continue;
            }
            if written == -1 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::WouldBlock {
                    break;
                }
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "PTY slave prefill returned zero bytes",
            ));
        }
        if filled.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "PTY slave accepted no prefill bytes",
            ));
        }
        Ok(filled)
    })();
    // SAFETY: restore the original PTY slave flags before any child inherits it.
    if unsafe { nix::libc::fcntl(fd, nix::libc::F_SETFL, original_flags) } == -1 {
        return Err(io::Error::last_os_error());
    }
    result
}

#[cfg(unix)]
impl HostedPtySession {
    fn spawn(patch: &Path, label: &str) -> Self {
        Self::spawn_with_stdout_mode(patch, label, false, false, false, false)
    }

    fn spawn_with_held_stdout(patch: &Path, label: &str) -> Self {
        Self::spawn_with_stdout_mode(patch, label, true, false, false, true)
    }

    fn spawn_with_closed_stdout(patch: &Path, label: &str) -> Self {
        Self::spawn_with_stdout_mode(patch, label, false, true, false, false)
    }

    fn spawn_with_no_result_pressure(patch: &Path, label: &str, combined_stdout: bool) -> Self {
        Self::spawn_with_stdout_mode(patch, label, true, false, true, combined_stdout)
    }

    fn spawn_with_stdout_mode(
        patch: &Path,
        label: &str,
        held_stdout: bool,
        closed_stdout: bool,
        terminal_prefilled: bool,
        stdout_prefilled: bool,
    ) -> Self {
        use nix::pty::openpty;
        use nix::sys::termios::tcgetattr;
        use nix::unistd::Pid;
        use std::os::unix::process::CommandExt;

        let artifacts = artifact_dir();
        let raw_path = artifacts.path().join("pty.raw");
        let input_path = artifacts.path().join("pty-input.raw");
        let metadata_path = artifacts.path().join("product.meta.raw");
        std::fs::write(&raw_path, []).expect("create hosted PTY raw capture");
        std::fs::write(&input_path, []).expect("create hosted PTY input capture");
        let requested_size = nix::libc::winsize {
            ws_row: 100,
            ws_col: 100,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let pty = openpty(Some(&requested_size), None).expect("open hosted 100x100 PTY");
        let baseline = tcgetattr(&pty.master).expect("read hosted master Termios baseline");
        let slave_fd = pty.slave.as_raw_fd();
        let slave_path = nix::unistd::ttyname(&pty.slave).expect("record owned PTY slave path");
        // SAFETY: F_GETFL reads status flags from the owned product slave.
        let original_slave_flags = unsafe { nix::libc::fcntl(slave_fd, nix::libc::F_GETFL) };
        assert!(
            original_slave_flags >= 0,
            "read product slave flags: {}",
            io::Error::last_os_error()
        );
        let product_slave_blocking = original_slave_flags & nix::libc::O_NONBLOCK == 0;
        let prefilled_terminal = if terminal_prefilled {
            let prefill =
                prefill_pty_slave(&pty.slave).expect("prefill terminal slave output queue");
            std::fs::write(artifacts.path().join("terminal.prefill.raw"), &prefill)
                .expect("preserve exact terminal output prefill");
            prefill
        } else {
            Vec::new()
        };
        let mut command = Command::new(std::env::current_exe().expect("locate Rust test binary"));
        command
            .args([
                OsString::from("--exact"),
                OsString::from("owned_pty_host_adapter"),
                OsString::from("--ignored"),
                OsString::from("--nocapture"),
            ])
            .env("OXURACK_TEST_HOST_METADATA", &metadata_path)
            .env("OXURACK_TEST_HOST_PATCH", patch)
            .env(
                "OXURACK_TEST_HOST_STDOUT_MODE",
                if held_stdout {
                    "held-prefilled"
                } else if closed_stdout {
                    "closed-reader"
                } else {
                    "drain"
                },
            )
            .env(
                "OXURACK_TEST_HOST_STDOUT_PREFILL",
                if stdout_prefilled { "yes" } else { "no" },
            )
            .stdin(Stdio::from(
                pty.slave.try_clone().expect("clone host stdin"),
            ))
            .stdout(Stdio::null())
            .stderr(Stdio::from(
                pty.slave.try_clone().expect("clone host stderr"),
            ));
        // SAFETY: the owned Rust host becomes the controlling foreground session leader.
        unsafe {
            command.pre_exec(move || {
                if nix::libc::setsid() == -1 {
                    return Err(io::Error::last_os_error());
                }
                if nix::libc::ioctl(slave_fd, nix::libc::TIOCSCTTY.into(), 0) == -1 {
                    return Err(io::Error::last_os_error());
                }
                if nix::libc::tcsetpgrp(slave_fd, nix::libc::getpgrp()) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let started_at = Instant::now();
        let child = command.spawn().expect("spawn Rust foreground-session host");
        let host_pid = child.id();
        let mut guard = ChildGuard {
            child,
            process_group: Some(host_pid as i32),
            cleanup_group_after_exit: true,
            failure_receipt: Some(artifacts.path().join("panic-cleanup.txt")),
        };
        drop(pty.slave);
        let host_sid = nix::unistd::getsid(Some(Pid::from_raw(host_pid as i32)));
        let host_group = nix::unistd::getpgid(Some(Pid::from_raw(host_pid as i32)));
        let foreground = nix::unistd::tcgetpgrp(&pty.master);
        let mut metadata = format!(
            "label={label}\nhost_pid={host_pid}\nhost_sid={host_sid:?}\nhost_pgid={host_group:?}\nforeground_pgid={foreground:?}\ninitial_termios={baseline:?}\n"
        );
        std::fs::write(artifacts.path().join("host.process.txt"), &metadata)
            .expect("record host identity before assertions");
        let deadline = Instant::now() + PROCESS_LIMIT;
        let mut captured = Vec::new();
        while !metadata_path.is_file() {
            if guard
                .child
                .try_wait()
                .expect("query host before rack metadata")
                .is_some()
            {
                panic!(
                    "Rust host exited before rack metadata; {}",
                    artifacts.path().display()
                );
            }
            if Instant::now() >= deadline {
                guard.signal_owned_group();
                let _ = guard.wait_until(Instant::now() + CLEANUP_LIMIT);
                panic!(
                    "Rust host did not write rack PID; {}",
                    artifacts.path().display()
                );
            }
            if terminal_prefilled {
                thread::sleep(Duration::from_millis(5));
            } else {
                let _ = pty_capture_until(
                    &pty.master,
                    &mut guard,
                    &mut captured,
                    &raw_path,
                    |_| false,
                    Instant::now() + Duration::from_millis(10),
                );
            }
        }
        let record = std::fs::read_to_string(&metadata_path).expect("read host PID record");
        metadata.push_str(&format!(
            "host_metadata_read_bytes={:?}\n",
            record.as_bytes()
        ));
        std::fs::write(artifacts.path().join("host.process.txt"), &metadata)
            .expect("preserve exact host metadata bytes before parsing");
        let rack_pid = record
            .lines()
            .find_map(|line| line.strip_prefix("rack_pid=")?.parse::<u32>().ok())
            .expect("host metadata records rack PID");
        metadata.push_str(&record);
        let prefilled_stdout = if held_stdout {
            std::fs::read(artifacts.path().join("product-midi.prefill.raw"))
                .expect("read exact harness prefill bytes")
        } else {
            Vec::new()
        };
        Self {
            artifacts,
            master: pty.master,
            slave_path,
            product_slave_blocking,
            guard,
            raw_path,
            input_path,
            captured,
            baseline,
            host_pid,
            rack_pid,
            metadata_path,
            cleanup_ticket: None,
            metadata,
            host_status: None,
            termios_restored: None,
            held_stdout,
            closed_stdout,
            stdout_prefilled,
            terminal_prefilled,
            prefilled_stdout,
            prefilled_terminal,
            started_at,
        }
    }

    fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        record_pty_input(&self.input_path, bytes)
            .map_err(|error| format!("record hosted PTY input: {error}"))?;
        pty_write_until(&self.master, bytes, self.started_at + PROCESS_LIMIT)
    }

    fn wait_for(&mut self, predicate: impl Fn(&[u8]) -> bool) -> Result<PtyWait, String> {
        pty_capture_until(
            &self.master,
            &mut self.guard,
            &mut self.captured,
            &self.raw_path,
            predicate,
            Instant::now() + PROCESS_LIMIT,
        )
    }

    fn wait_prompt(&mut self) -> Result<PtyWait, String> {
        if empty_ready_prompt_is_current(&self.captured) {
            return Ok(PtyWait::Predicate);
        }
        let start = self.captured.len();
        match self.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[start..]))? {
            PtyWait::Predicate => Ok(PtyWait::Predicate),
            other => Err(format!(
                "hosted PTY closed or child exited before Ready: {other:?}"
            )),
        }
    }

    fn pump_for(&mut self, duration: Duration) -> Result<PtyWait, String> {
        pty_capture_until(
            &self.master,
            &mut self.guard,
            &mut self.captured,
            &self.raw_path,
            |_| false,
            Instant::now() + duration,
        )
    }

    fn pump_for_poll(&mut self, duration: Duration) -> Result<(), String> {
        fixed_duration_pump(self.pump_for(duration))
    }

    fn wait_for_rack_receipt(&mut self) -> Result<(String, RackExitReceipt), String> {
        self.wait_for_rack_receipt_with_pty_pump(true)
    }

    fn register_cleanup_observation(
        &mut self,
        helper_pids: &[u32],
        worker_dirs: &[Option<PathBuf>],
    ) -> Result<(), String> {
        if helper_pids.len() != 2 || worker_dirs.len() != 2 {
            return Err(format!(
                "cleanup observation needs two helpers and paths, got {}/{}",
                helper_pids.len(),
                worker_dirs.len()
            ));
        }
        if helper_pids[0] == 0
            || helper_pids[1] == 0
            || helper_pids[0] == helper_pids[1]
            || helper_pids.contains(&self.host_pid)
            || helper_pids.contains(&self.rack_pid)
        {
            return Err(format!(
                "cleanup helper identities invalid: {helper_pids:?}"
            ));
        }
        let dirs = worker_dirs
            .iter()
            .map(|path| {
                let path = path
                    .as_ref()
                    .ok_or_else(|| "cleanup worker path was missing".to_owned())?;
                if !path.is_absolute() {
                    return Err(format!(
                        "cleanup worker path was not absolute: {}",
                        path.display()
                    ));
                }
                match path.try_exists() {
                    Ok(true) => Ok(path.clone()),
                    Ok(false) => Err(format!(
                        "cleanup worker path did not exist: {}",
                        path.display()
                    )),
                    Err(error) => Err(format!(
                        "check cleanup worker path {}: {error}",
                        path.display()
                    )),
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        if dirs[0] == dirs[1] {
            return Err("cleanup worker paths were duplicated".to_owned());
        }
        let sequence = NEXT_CLEANUP_RECORD.fetch_add(1, Ordering::Relaxed);
        let request_id = format!(
            "{}-{}-{}-{}",
            self.host_pid,
            self.rack_pid,
            wall_clock_epoch_ms(),
            sequence
        );
        let request_path = self.metadata_path.with_extension("cleanup-request.json");
        let receipt_path = self
            .metadata_path
            .with_extension("cleanup-observation.json");
        let ticket = CleanupObservationTicket {
            request_id,
            request_path,
            receipt_path,
            host_pid: self.host_pid,
            rack_pid: self.rack_pid,
            helper_pids: [helper_pids[0], helper_pids[1]],
            worker_dirs: [dirs[0].clone(), dirs[1].clone()],
        };
        let request = serde_json::json!({
            "request_id": ticket.request_id,
            "phase": "registered",
            "origin": "awaiting scenario trigger",
            "host_pid": ticket.host_pid,
            "rack_pid": ticket.rack_pid,
            "helper_pids": ticket.helper_pids,
            "worker_dirs": ticket.worker_dirs,
            "registered_epoch_ms": wall_clock_epoch_ms(),
        });
        atomic_replace(
            &ticket.request_path,
            &serde_json::to_vec(&request)
                .map_err(|error| format!("encode cleanup registration: {error}"))?,
        )
        .map_err(|error| format!("atomically register cleanup observation: {error}"))?;
        self.cleanup_ticket = Some(ticket);
        Ok(())
    }

    fn arm_cleanup_observation(
        &self,
        origin: &str,
        deadline: Instant,
    ) -> Result<CleanupObservationTicket, String> {
        let ticket = self
            .cleanup_ticket
            .as_ref()
            .ok_or_else(|| "cleanup observation was not registered before stimulus".to_owned())?;
        let remaining_ms = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(u64::MAX as u128) as u64;
        let deadline_epoch_ms = wall_clock_epoch_ms().saturating_add(u128::from(remaining_ms));
        let request = serde_json::json!({
            "request_id": ticket.request_id,
            "phase": "armed",
            "origin": origin,
            "host_pid": ticket.host_pid,
            "rack_pid": ticket.rack_pid,
            "helper_pids": ticket.helper_pids,
            "worker_dirs": ticket.worker_dirs,
            "registered_epoch_ms": wall_clock_epoch_ms(),
            "deadline_epoch_ms": deadline_epoch_ms,
            "remaining_ms": remaining_ms,
        });
        atomic_replace(
            &ticket.request_path,
            &serde_json::to_vec(&request)
                .map_err(|error| format!("encode armed cleanup request: {error}"))?,
        )
        .map_err(|error| format!("atomically arm cleanup observation: {error}"))?;
        Ok(ticket.clone())
    }

    fn wait_cleanup_observation(
        &mut self,
        ticket: &CleanupObservationTicket,
        deadline: Instant,
        pump_pty: bool,
    ) -> HostedCleanupObservation {
        let mut receipt = serde_json::json!({
            "request_id": ticket.request_id,
            "witness": false,
            "terminal_error": null,
            "attempt_count": 0,
        });
        let mut witness = false;
        let mut poll_error = None;
        loop {
            if Instant::now() >= deadline {
                poll_error = Some("cleanup observation deadline expired".to_owned());
                break;
            }
            match std::fs::read_to_string(&ticket.receipt_path) {
                Ok(source) => match serde_json::from_str::<serde_json::Value>(&source) {
                    Ok(value) => {
                        let request_id =
                            value.get("request_id").and_then(serde_json::Value::as_str);
                        if request_id != Some(ticket.request_id.as_str()) {
                            poll_error =
                                Some(format!("cleanup receipt identity mismatch: {request_id:?}"));
                            receipt = value;
                            break;
                        }
                        if Instant::now() >= deadline {
                            poll_error = Some("cleanup observation deadline expired".to_owned());
                            receipt = value;
                            break;
                        }
                        witness =
                            value.get("witness").and_then(serde_json::Value::as_bool) == Some(true);
                        let terminal_error = value
                            .get("terminal_error")
                            .filter(|error| !error.is_null())
                            .map(|error| error.to_string());
                        receipt = value;
                        if witness {
                            break;
                        }
                        if let Some(error) = terminal_error {
                            poll_error = Some(error);
                            break;
                        }
                    }
                    Err(error) => {
                        poll_error = Some(format!("decode atomic cleanup receipt: {error}"));
                        break;
                    }
                },
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    poll_error = Some(format!("read cleanup receipt: {error}"));
                    break;
                }
            }
            if Instant::now() >= deadline {
                poll_error = Some("cleanup observation deadline expired".to_owned());
                break;
            }
            if pump_pty {
                if let Err(error) = self.pump_for_poll(Duration::from_millis(5)) {
                    poll_error = Some(error);
                    break;
                }
            } else {
                thread::sleep(Duration::from_millis(5));
            }
        }
        HostedCleanupObservation {
            receipt,
            witness,
            poll_error,
        }
    }

    fn wait_for_rack_receipt_unread(&mut self) -> Result<(String, RackExitReceipt), String> {
        self.wait_for_rack_receipt_with_pty_pump(false)
    }

    fn wait_for_rack_receipt_with_pty_pump(
        &mut self,
        pump_pty: bool,
    ) -> Result<(String, RackExitReceipt), String> {
        let path = self.metadata_path.with_extension("exit.json");
        let deadline = Instant::now() + PROCESS_LIMIT;
        loop {
            if Instant::now() >= deadline {
                return Err("bounded wait for rack exit receipt expired".to_owned());
            }
            if path.is_file() {
                let bytes = std::fs::read(&path)
                    .map_err(|error| format!("read rack receipt {}: {error}", path.display()))?;
                let read_id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
                let raw_name = format!("rack-exit-receipt.read-{read_id}.raw");
                let raw_path = self.artifacts.path().join(&raw_name);
                let mut raw = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&raw_path)
                    .map_err(|error| {
                        format!(
                            "create exact rack receipt read {}: {error}",
                            raw_path.display()
                        )
                    })?;
                raw.write_all(&bytes).map_err(|error| {
                    format!(
                        "preserve exact rack receipt read {}: {error}",
                        raw_path.display()
                    )
                })?;
                self.metadata.push_str(&format!(
                    "rack_exit_receipt_read_path={}\nrack_exit_receipt_read_bytes={}\n",
                    raw_path.display(),
                    bytes.len()
                ));
                let source = String::from_utf8(bytes)
                    .map_err(|error| format!("rack receipt is not UTF-8: {error}"))?;
                let receipt = parse_rack_exit_receipt(&source)?;
                if Instant::now() >= deadline {
                    return Err("rack exit receipt validation exceeded its deadline".to_owned());
                }
                return Ok((source, receipt));
            }
            match self.guard.child.try_wait() {
                Ok(Some(_)) => {
                    return Err("host exited before writing rack exit receipt".to_owned());
                }
                Ok(None) => {}
                Err(error) => return Err(format!("query host before rack exit receipt: {error}")),
            }
            if Instant::now() >= deadline {
                return Err("bounded wait for rack exit receipt expired".to_owned());
            }
            if pump_pty {
                self.pump_for_poll(Duration::from_millis(5))?;
            } else {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    fn wait_for_rack_status(&mut self) -> Result<RackExitReceipt, String> {
        self.wait_for_rack_status_with_pty_pump(true)
    }

    fn wait_for_rack_status_with_pty_pump(
        &mut self,
        pump_pty: bool,
    ) -> Result<RackExitReceipt, String> {
        self.wait_for_rack_status_until(Instant::now() + PROCESS_LIMIT, pump_pty)
    }

    fn wait_for_rack_status_until(
        &mut self,
        deadline: Instant,
        pump_pty: bool,
    ) -> Result<RackExitReceipt, String> {
        let path = self.metadata_path.with_extension("rack-status.json");
        loop {
            if Instant::now() >= deadline {
                return Err("bounded wait for rack exit status expired".to_owned());
            }
            if path.is_file() {
                let bytes = std::fs::read(&path)
                    .map_err(|error| format!("read rack status {}: {error}", path.display()))?;
                let read_id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
                let raw_name = format!("rack-status-receipt.read-{read_id}.raw");
                let raw_path = self.artifacts.path().join(&raw_name);
                let mut raw = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&raw_path)
                    .map_err(|error| {
                        format!(
                            "create exact rack status read {}: {error}",
                            raw_path.display()
                        )
                    })?;
                raw.write_all(&bytes).map_err(|error| {
                    format!(
                        "preserve exact rack status read {}: {error}",
                        raw_path.display()
                    )
                })?;
                self.metadata.push_str(&format!(
                    "rack_status_receipt_read_path={}\nrack_status_receipt_read_bytes={}\n",
                    raw_path.display(),
                    bytes.len()
                ));
                let source = String::from_utf8(bytes)
                    .map_err(|error| format!("rack status is not UTF-8: {error}"))?;
                let receipt = parse_rack_exit_receipt(&source)?;
                if Instant::now() >= deadline {
                    return Err("rack status receipt validation exceeded its deadline".to_owned());
                }
                return Ok(receipt);
            }
            match self.guard.child.try_wait() {
                Ok(Some(_)) => return Err("host exited before writing rack status".to_owned()),
                Ok(None) => {}
                Err(error) => {
                    return Err(format!("query host before rack status receipt: {error}"));
                }
            }
            if Instant::now() >= deadline {
                return Err("bounded wait for rack exit status expired".to_owned());
            }
            if pump_pty {
                self.pump_for_poll(Duration::from_millis(5))?;
            } else {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    fn release_stdout_reader(&self) {
        std::fs::write(
            self.metadata_path.with_extension("release"),
            "release explicitly held product stdout reader\n",
        )
        .expect("release the held product stdout reader");
    }

    fn retain_artifacts(&self, label: &str) -> PathBuf {
        let retained = artifact_dir();
        for name in [
            "host.process.txt",
            "pty.raw",
            "pty-input.raw",
            "product.meta.raw",
            "product.meta.exit.json",
            "product.meta.rack-status.json",
            "rack-exit-receipt.read.raw",
            "rack-status-receipt.read.raw",
            "product-midi.stdout.raw",
            "product-midi.prefill.raw",
            "terminal.prefill.raw",
            "product.meta.cleanup-request.json",
            "product.meta.cleanup-observation.json",
            "rack-children-before-play.ps.raw",
            "live-observer-attempts.json",
        ] {
            let source = self.artifacts.path().join(name);
            if source.is_file() {
                std::fs::copy(&source, retained.path().join(name))
                    .expect("copy successful hosted-run evidence file");
            }
        }
        for entry in std::fs::read_dir(self.artifacts.path())
            .expect("list hosted artifacts for exact receipt reads")
        {
            let entry = entry.expect("read hosted artifact entry");
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if (name.starts_with("rack-exit-receipt.read-")
                || name.starts_with("rack-status-receipt.read-"))
                && name.ends_with(".raw")
            {
                std::fs::copy(entry.path(), retained.path().join(name.as_ref()))
                    .expect("copy exact hosted receipt bytes");
            }
        }
        std::fs::write(retained.join("captured-terminal.snapshot"), &self.captured)
            .expect("retain exact captured hosted terminal bytes");
        std::fs::write(
            retained.join("captured-input.snapshot"),
            std::fs::read(&self.input_path).expect("read complete hosted PTY input record"),
        )
        .expect("retain exact captured hosted PTY input");
        std::fs::write(retained.join("scenario.txt"), label).expect("retain hosted scenario label");
        retained.path().to_path_buf()
    }

    fn release_after_observer(&mut self) {
        let release_path = self.metadata_path.with_extension("release");
        std::fs::write(
            &release_path,
            "observer verified rack/helpers/paths cleanup\n",
        )
        .expect("release the owned rack process group after verified cleanup");
        let exit_wait = self.wait_for(|_| false);
        let mut primary_error = match &exit_wait {
            Err(error) => Some(format!("PTY exit capture: {error}")),
            Ok(PtyWait::Predicate) => Some("PTY exit capture deadline expired".to_owned()),
            Ok(PtyWait::Exited(_) | PtyWait::Closed) => None,
        };
        let mut status = match &exit_wait {
            Ok(PtyWait::Exited(status)) => Some(*status),
            Ok(PtyWait::Closed | PtyWait::Predicate) | Err(_) => {
                match self.guard.wait_until(Instant::now() + CLEANUP_LIMIT) {
                    Ok(status) => status,
                    Err(error) => {
                        primary_error.get_or_insert_with(|| format!("child try_wait: {error}"));
                        None
                    }
                }
            }
        };
        let mut forced_rescue = false;
        let kind = if status.is_some() {
            "natural"
        } else {
            forced_rescue = true;
            self.guard.signal_owned_group();
            status = match self.guard.wait_until(Instant::now() + CLEANUP_LIMIT) {
                Ok(status) => status,
                Err(error) => {
                    primary_error.get_or_insert_with(|| format!("cleanup child try_wait: {error}"));
                    None
                }
            };
            "forced"
        };
        let after = nix::sys::termios::tcgetattr(&self.master);
        let restored = after.as_ref().ok().map(|termios| *termios == self.baseline);
        let group_probe = owned_process_group_exists(self.host_pid as i32);
        let group_empty = matches!(group_probe, Ok(false));
        self.metadata.push_str(&format!(
            "host_exit_wait={exit_wait:?}\nhost_primary_completion_error={primary_error:?}\nhost_forced_rescue={forced_rescue}\nhost_exit_kind={kind}\nhost_status={status:?}\nowned_group_probe={group_probe:?}\nowned_group_empty={group_empty}\nafter_termios={after:?}\ntermios_restored={restored:?}\n",
        ));
        std::fs::write(
            self.artifacts.path().join("host.process.txt"),
            &self.metadata,
        )
        .expect("record hosted PTY completion before assertions");
        self.host_status = status;
        self.termios_restored = restored;
        let facts = CompletionFacts {
            status_observed: self.host_status.is_some(),
            expected_exit: self.host_status.as_ref().is_some_and(ExitStatus::success),
            primary_error,
            capture: Some(Captured {
                bytes: self.captured.clone(),
                overflow: false,
                error: None,
            }),
            reader_joined: matches!(exit_wait, Ok(PtyWait::Exited(_) | PtyWait::Closed)),
            forced_rescue,
        };
        assert!(
            completion_error(&facts).is_none(),
            "hosted PTY completion policy rejected finalization; facts={facts:?}; group_probe={group_probe:?}; artifacts={}",
            self.artifacts.path().display()
        );
        if self.host_status.is_some_and(|status| status.success()) && group_empty {
            self.guard.disarm_group_cleanup();
        }
    }

    fn cleanup(self) -> io::Result<()> {
        std::fs::remove_dir_all(self.artifacts.path())
    }
}

#[cfg(unix)]
impl Drop for HostedPtySession {
    fn drop(&mut self) {
        if !thread::panicking() {
            return;
        }
        self.guard.signal_owned_group();
        let host_status = self.guard.wait_until(Instant::now() + CLEANUP_LIMIT);
        let group_probe = owned_process_group_exists(self.host_pid as i32);
        let rack_probe = owned_process_exists(self.rack_pid);
        let exit_receipt_path = self.metadata_path.with_extension("exit.json");
        let rack_receipt = std::fs::read_to_string(&exit_receipt_path)
            .map(|source| parse_rack_exit_receipt(&source));
        let stdout_path = self.artifacts.path().join("product-midi.stdout.raw");
        let stdout_bytes = std::fs::metadata(&stdout_path)
            .ok()
            .map(|metadata| metadata.len());
        self.metadata.push_str(&format!(
            "failure_cleanup_group_signal=SIGKILL to owned pgid {}\nfailure_cleanup_host_status={host_status:?}\nfailure_cleanup_owned_group={group_probe:?}\nfailure_cleanup_rack_pid_probe={rack_probe:?}\nfailure_cleanup_rack_receipt={rack_receipt:?}\nfailure_cleanup_stdout_file_bytes={stdout_bytes:?}\n",
            self.host_pid,
        ));
        if group_probe == Ok(false) {
            self.guard.disarm_group_cleanup();
        }
        self.metadata.push_str("test_unwinding=true\n");
        let _ = std::fs::write(
            self.artifacts.path().join("host.process.txt"),
            &self.metadata,
        );
        let retained = self.artifacts.path();
        let _ = std::fs::write(retained.join("captured-terminal.snapshot"), &self.captured);
        let _ = std::fs::write(
            retained.join("captured-input.snapshot"),
            std::fs::read(&self.input_path).unwrap_or_default(),
        );
        let _ = writeln!(
            std::io::stderr().lock(),
            "preserved failed hosted PTY evidence at {}",
            retained.display()
        );
    }
}
