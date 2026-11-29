use std::ffi::OsString;
use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(unix)]
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const OUTPUT_LIMIT: u64 = 1_048_576;
const PROCESS_LIMIT: Duration = Duration::from_secs(20);
const CLEANUP_LIMIT: Duration = Duration::from_secs(2);
const SEEDED_MIDI: &str = concat!(
    "376|90 43 41\n",
    "501|80 43 00\n",
    "501|90 3C 03\n",
    "626|80 3C 00\n",
    "626|90 30 07\n",
    "751|80 30 00\n",
    "1001|90 34 39\n",
    "1126|80 34 00\n",
    "1376|90 43 49\n",
    "1501|80 43 00\n",
    "1501|90 3E 13\n",
    "1626|80 3E 00\n",
    "1626|90 34 27\n",
    "1751|80 34 00\n",
    "1876|90 3E 1D\n",
);
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

struct ChildGuard {
    child: Child,
    process_group: Option<i32>,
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

    fn wait_until(&mut self, deadline: Instant) -> Option<ExitStatus> {
        loop {
            if let Ok(Some(status)) = self.child.try_wait() {
                return Some(status);
            }
            if Instant::now() >= deadline {
                return None;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            self.signal_owned_group();
            let _ = self.wait_until(Instant::now() + CLEANUP_LIMIT);
        }
    }
}

#[derive(Clone, Debug)]
struct Captured {
    bytes: Vec<u8>,
    overflow: bool,
    error: Option<String>,
}

struct InputResult {
    written: usize,
    error: Option<String>,
}

struct Output {
    status: Option<ExitStatus>,
    timed_out: bool,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    errors: Vec<String>,
    artifacts: TempDir,
}

impl Output {
    fn context(&self) -> String {
        format!(
            "status={:?}, timed_out={}, errors={:?}, artifacts={}",
            self.status,
            self.timed_out,
            self.errors,
            self.artifacts.path().display()
        )
    }

    fn cleanup(self) -> io::Result<()> {
        self.artifacts.cleanup()
    }

    fn succeeded(&self) -> bool {
        !self.timed_out
            && self.errors.is_empty()
            && self.status.is_some_and(|status| status.success())
    }

    fn failed_normally(&self) -> bool {
        !self.timed_out
            && self.errors.is_empty()
            && self.status.is_some_and(|status| !status.success())
    }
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
fn read_bounded_shared(mut reader: impl Read, raw_path: PathBuf, shared: Arc<Mutex<Captured>>) {
    let mut raw = std::fs::File::create(raw_path).ok();
    let mut buffer = [0u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                let mut captured = match shared.lock() {
                    Ok(captured) => captured,
                    Err(_) => return,
                };
                let remaining = OUTPUT_LIMIT.saturating_sub(captured.bytes.len() as u64) as usize;
                let take = count.min(remaining);
                if take > 0 {
                    captured.bytes.extend_from_slice(&buffer[..take]);
                    if let Some(file) = &mut raw
                        && let Err(error) = file.write_all(&buffer[..take])
                    {
                        captured
                            .error
                            .get_or_insert_with(|| format!("write raw stdout: {error}"));
                        raw = None;
                    }
                }
                captured.overflow |= take < count;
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

fn run(args: &[OsString], input: &[u8]) -> Output {
    run_with_env(args, input, &[])
}

fn run_with_env(args: &[OsString], input: &[u8], env: &[(&str, &str)]) -> Output {
    let artifacts = TempDir::new();
    let argv = std::iter::once("oxurack".to_owned())
        .chain(args.iter().map(|arg| arg.to_string_lossy().into_owned()))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(artifacts.path().join("argv.txt"), argv).expect("write argv artifact");
    std::fs::write(artifacts.path().join("stdin.raw"), input).expect("write stdin artifact");
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in env {
        command.env(key, value);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setpgid is async-signal-safe and establishes an owned child group.
        unsafe {
            command.pre_exec(|| {
                if nix::libc::setpgid(0, 0) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    let child = command.spawn().expect("spawn compiled oxurack binary");
    #[cfg(unix)]
    let process_group = Some(child.id() as i32);
    #[cfg(not(unix))]
    let process_group = None;
    let mut guard = ChildGuard {
        child,
        process_group,
    };
    let stdout_reader = guard.child.stdout.take().expect("child stdout");
    let stderr_reader = guard.child.stderr.take().expect("child stderr");
    let stdin_writer = guard.child.stdin.take().expect("child stdin");
    let (stdout_tx, stdout_rx) = std::sync::mpsc::sync_channel(1);
    let (stderr_tx, stderr_rx) = std::sync::mpsc::sync_channel(1);
    let (input_tx, input_rx) = std::sync::mpsc::sync_channel(1);
    let stdout_path = artifacts.path().join("stdout.raw");
    let stderr_path = artifacts.path().join("stderr.raw");
    let stdout_thread = thread::spawn(move || {
        let _ = stdout_tx.send(read_bounded(stdout_reader, stdout_path));
    });
    let stderr_thread = thread::spawn(move || {
        let _ = stderr_tx.send(read_bounded(stderr_reader, stderr_path));
    });
    let input_bytes = input.to_vec();
    let input_thread = thread::spawn(move || {
        let mut writer = stdin_writer;
        let mut written = 0;
        let mut error = None;
        while written < input_bytes.len() {
            match writer.write(&input_bytes[written..]) {
                Ok(0) => {
                    error = Some("stdin write returned zero".to_owned());
                    break;
                }
                Ok(count) => written += count,
                Err(write_error) if write_error.kind() == io::ErrorKind::Interrupted => continue,
                Err(write_error) => {
                    error = Some(format!("stdin write after {written} bytes: {write_error}"));
                    break;
                }
            }
        }
        let _ = input_tx.send(InputResult { written, error });
    });

    let deadline = Instant::now() + PROCESS_LIMIT;
    let mut status = None;
    let mut input_result = None;
    let mut stdout_result = None;
    let mut stderr_result = None;
    let mut wait_error = None;
    loop {
        if status.is_none() {
            match guard.child.try_wait() {
                Ok(found) => status = found,
                Err(error) => {
                    wait_error = Some(format!("wait child: {error}"));
                    break;
                }
            }
        }
        if input_result.is_none() {
            input_result = input_rx.try_recv().ok();
        }
        if stdout_result.is_none() {
            stdout_result = stdout_rx.try_recv().ok();
        }
        if stderr_result.is_none() {
            stderr_result = stderr_rx.try_recv().ok();
        }
        if status.is_some()
            && input_result.is_some()
            && stdout_result.is_some()
            && stderr_result.is_some()
        {
            break;
        }
        if Instant::now() >= deadline {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let timed_out = Instant::now() >= deadline
        || input_result.is_none()
        || stdout_result.is_none()
        || stderr_result.is_none();
    if timed_out || wait_error.is_some() {
        guard.signal_owned_group();
        if status.is_none() {
            status = guard.wait_until(Instant::now() + CLEANUP_LIMIT);
        }
    }
    let cleanup_deadline = Instant::now() + CLEANUP_LIMIT;
    while Instant::now() < cleanup_deadline
        && (input_result.is_none() || stdout_result.is_none() || stderr_result.is_none())
    {
        if input_result.is_none() {
            input_result = input_rx.try_recv().ok();
        }
        if stdout_result.is_none() {
            stdout_result = stdout_rx.try_recv().ok();
        }
        if stderr_result.is_none() {
            stderr_result = stderr_rx.try_recv().ok();
        }
        thread::sleep(Duration::from_millis(5));
    }
    if input_result.is_some() {
        let _ = input_thread.join();
    }
    if stdout_result.is_some() {
        let _ = stdout_thread.join();
    }
    if stderr_result.is_some() {
        let _ = stderr_thread.join();
    }
    let mut errors = Vec::new();
    if let Some(error) = wait_error {
        errors.push(error);
    }
    match input_result {
        Some(result) => {
            if result.written != input.len() {
                errors.push(format!(
                    "stdin wrote {} of {} bytes",
                    result.written,
                    input.len()
                ));
            }
            if let Some(error) = result.error {
                errors.push(error);
            }
        }
        None => errors.push("stdin worker exceeded its bounded deadline".to_owned()),
    }
    let stdout = match stdout_result {
        Some(result) => {
            if result.overflow {
                errors.push(format!("stdout exceeded {OUTPUT_LIMIT} bytes"));
            }
            if let Some(error) = result.error {
                errors.push(format!("stdout: {error}"));
            }
            result.bytes
        }
        None => {
            errors.push("stdout reader exceeded its bounded deadline".to_owned());
            Vec::new()
        }
    };
    let stderr = match stderr_result {
        Some(result) => {
            if result.overflow {
                errors.push(format!("stderr exceeded {OUTPUT_LIMIT} bytes"));
            }
            if let Some(error) = result.error {
                errors.push(format!("stderr: {error}"));
            }
            result.bytes
        }
        None => {
            errors.push("stderr reader exceeded its bounded deadline".to_owned());
            Vec::new()
        }
    };
    let metadata = format!(
        "pid={}\nprocess_group={:?}\nstatus={:?}\ntimed_out={timed_out}\nerrors={errors:?}\n",
        guard.child.id(),
        process_group,
        status
    );
    let _ = std::fs::write(artifacts.path().join("process.txt"), metadata);
    Output {
        status,
        timed_out,
        stdout,
        stderr,
        errors,
        artifacts,
    }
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

fn temp_dir() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "oxurack-app-cli-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).expect("create unique test directory");
    path
}

struct TempDir {
    path: PathBuf,
    cleaned: bool,
}

impl TempDir {
    fn new() -> Self {
        Self {
            path: temp_dir(),
            cleaned: false,
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn cleanup(mut self) -> io::Result<()> {
        std::fs::remove_dir_all(&self.path)?;
        self.cleaned = true;
        Ok(())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        if !self.cleaned && !thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

fn resource(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources/patches")
        .join(name)
}

#[test]
fn empty_pipe_session_and_failed_load_remain_unloaded() {
    let temp = TempDir::new();
    let missing = temp.path().join("missing.ron");
    let input = format!(
        "help\nstatus\nplay\nget clock_main bpm\nset clock_main bpm 90\nsave {}\nrestart\nload {}\nstatus\nquit\n",
        temp.path().join("save.ron").display(),
        missing.display()
    );
    let output = run(&[], input.as_bytes());
    assert!(
        output.succeeded(),
        "{}; stderr={:?}",
        output.context(),
        output.stderr
    );
    assert!(output.stdout.is_empty(), "app diagnostics leaked to stdout");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("patch=<unloaded> sample=0 running=false"));
    assert!(stderr.contains("play rejected; no patch is loaded"));
    assert!(stderr.contains("get failed: no patch loaded"));
    assert!(stderr.contains("set failed: no patch loaded"));
    assert!(stderr.contains("save failed: no patch loaded"));
    assert!(stderr.contains("restart failed: no patch loaded"));
    assert!(stderr.contains("load failed:"));
    assert_eq!(stderr.matches("patch=<unloaded>").count(), 2);
    assert!(!temp.path().join("save.ron").exists());
    output
        .cleanup()
        .expect("remove successful app output artifacts");
    temp.cleanup()
        .expect("remove successful empty-pipe case artifacts");
}

#[test]
fn inactive_controller_config_is_accepted_empty_and_input_selection_is_rejected_early() {
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/rack-live-controller.ron");
    let config_arg = OsString::from(config.as_os_str());
    let no_input = run(
        &[OsString::from("--config"), config_arg.clone()],
        b"status\nquit\n",
    );
    assert!(
        no_input.succeeded(),
        "{}; stderr={:?}",
        no_input.context(),
        no_input.stderr
    );
    assert!(
        String::from_utf8_lossy(&no_input.stderr)
            .contains("patch=<unloaded> sample=0 running=false")
    );

    let selected = run(
        &[
            OsString::from("--config"),
            config_arg,
            OsString::from("--controller-input-index"),
            OsString::from("0"),
        ],
        b"",
    );
    assert!(
        selected.failed_normally(),
        "{}; stderr={:?}",
        selected.context(),
        selected.stderr
    );
    assert!(
        String::from_utf8_lossy(&selected.stderr)
            .contains("explicit controller input requires --patch")
    );
    no_input
        .cleanup()
        .expect("remove no-input config artifacts");
    selected
        .cleanup()
        .expect("remove rejected-input config artifacts");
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

    let temp = TempDir::new();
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

    let discovery = run_with_env(
        &discovery_args
            .into_iter()
            .map(OsString::from)
            .collect::<Vec<_>>(),
        b"",
        &[],
    );
    let expected_rejection = format!("controller input index {unavailable_index} is unavailable");
    assert!(
        discovery.failed_normally(),
        "{}; stderr={:?}",
        discovery.context(),
        discovery.stderr
    );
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
    let live = run_with_env(
        &live_args
            .into_iter()
            .map(OsString::from)
            .collect::<Vec<_>>(),
        b"",
        &[],
    );
    assert!(
        live.failed_normally(),
        "{}; stderr={:?}",
        live.context(),
        live.stderr
    );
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
    let saver = run_with_env(
        &[OsString::from("--patch"), OsString::from(patch.as_os_str())],
        save_commands.as_bytes(),
        &[],
    );
    assert!(
        saver.succeeded(),
        "{}; stderr={:?}",
        saver.context(),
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
    let reload = run_with_env(
        &reload_args
            .into_iter()
            .map(OsString::from)
            .collect::<Vec<_>>(),
        b"controller status\nget tm_main inversion_probability\nget lfo_main frequency_hz\nquit\n",
        &[],
    );
    assert!(
        reload.succeeded(),
        "{}; stderr={:?}",
        reload.context(),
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

    for output in [discovery, live, saver, reload] {
        output
            .cleanup()
            .expect("remove controller launch output artifacts");
    }
    temp.cleanup()
        .expect("remove controller launch fixture artifacts");
}

#[test]
fn patch_preload_and_empty_start_load_share_the_lifecycle() {
    let temp = TempDir::new();
    let patch = resource("turing-machine-lfo.ron");
    let save = temp.path().join("saved.ron");
    let scope_csv = temp.path().join("scope.csv");
    let input = format!(
        "load {}\nstatus\nset lfo_main frequency_hz 1\nplay\npause\nsave {}\nunload\nstatus\nload {}\nstatus\nquit\n",
        patch.display(),
        save.display(),
        patch.display()
    );
    let loaded = run(
        &[OsString::from("--patch"), OsString::from(patch.as_os_str())],
        b"status\nquit\n",
    );
    assert!(
        loaded.succeeded(),
        "{}; stderr={:?}",
        loaded.context(),
        loaded.stderr
    );
    assert!(String::from_utf8_lossy(&loaded.stderr).contains("origin=Some(File("));

    let empty_started = run(&[], input.as_bytes());
    assert!(
        empty_started.succeeded(),
        "{}; stderr={:?}",
        empty_started.context(),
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
    let scope_started = run(
        &[
            OsString::from("--scope-capacity"),
            OsString::from("4"),
            OsString::from("--scope-port"),
            OsString::from("lfo_main.bipolar_out"),
        ],
        scope_input.as_bytes(),
    );
    assert!(
        scope_started.succeeded(),
        "{}; stderr={:?}",
        scope_started.context(),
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

    loaded.cleanup().expect("remove preload output artifacts");
    empty_started
        .cleanup()
        .expect("remove empty-start output artifacts");
    scope_started
        .cleanup()
        .expect("remove preference lifecycle output artifacts");
    temp.cleanup()
        .expect("remove successful lifecycle artifacts");
}

#[test]
fn finite_run_matches_the_seeded_legacy_midi_trace() {
    let patch = resource("turing-machine-midi.ron");
    let output = run(
        &[
            OsString::from("run"),
            OsString::from("--patch"),
            OsString::from(patch.as_os_str()),
            OsString::from("--samples"),
            OsString::from("2000"),
        ],
        b"",
    );
    assert!(
        output.succeeded(),
        "{}; stderr={:?}",
        output.context(),
        output.stderr
    );
    assert_eq!(output.stdout, SEEDED_MIDI.as_bytes());
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    output
        .cleanup()
        .expect("remove successful finite MIDI artifacts");
}

#[test]
fn finite_run_matches_the_seeded_legacy_scope_csv() {
    let expected = concat!(
        "sample,record,module,port,value_kind,value,status,data1,data2\n",
        "376,midi_generated,,,midi,,90,43,41\n",
        "501,midi_generated,,,midi,,80,43,00\n",
        "501,midi_generated,,,midi,,90,3C,03\n",
        "626,midi_generated,,,midi,,80,3C,00\n",
        "626,midi_generated,,,midi,,90,30,07\n",
        "751,midi_generated,,,midi,,80,30,00\n",
        "1001,midi_generated,,,midi,,90,34,39\n",
        "1126,midi_generated,,,midi,,80,34,00\n",
        "1376,midi_generated,,,midi,,90,43,49\n",
        "1501,midi_generated,,,midi,,80,43,00\n",
        "1501,midi_generated,,,midi,,90,3E,13\n",
        "1626,midi_generated,,,midi,,80,3E,00\n",
        "1626,midi_generated,,,midi,,90,34,27\n",
        "1751,midi_generated,,,midi,,80,34,00\n",
        "1876,midi_generated,,,midi,,90,3E,1D\n",
    );
    let temp = TempDir::new();
    let csv_path = temp.path().join("run.csv");
    let patch = resource("turing-machine-midi.ron");
    let output = run(
        &[
            OsString::from("run"),
            OsString::from("--patch"),
            OsString::from(patch.as_os_str()),
            OsString::from("--samples"),
            OsString::from("2000"),
            OsString::from("--scope-csv"),
            OsString::from(csv_path.as_os_str()),
        ],
        b"",
    );
    assert!(
        output.succeeded(),
        "{}; stderr={:?}",
        output.context(),
        output.stderr
    );
    assert_eq!(output.stdout, SEEDED_MIDI.as_bytes());
    assert_eq!(
        std::fs::read(&csv_path).expect("Scope CSV output"),
        expected.as_bytes()
    );
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Scope capacity=100000 retained=15 overwritten=0")
    );
    output
        .cleanup()
        .expect("remove successful finite CSV artifacts");
    temp.cleanup()
        .expect("remove successful CSV case artifacts");
}

#[test]
fn root_and_run_help_use_one_discoverable_cli_grammar() {
    let root_help = run(&[OsString::from("--help")], b"");
    assert!(
        root_help.succeeded(),
        "{}; stderr={:?}",
        root_help.context(),
        root_help.stderr
    );
    let root_text = String::from_utf8_lossy(&root_help.stdout);
    assert!(
        root_text.contains("Usage: oxurack"),
        "{}",
        root_help.context()
    );
    assert!(
        root_text.contains("run"),
        "root help omitted run: {root_text}"
    );

    let run_help = run(&[OsString::from("run"), OsString::from("--help")], b"");
    assert!(
        run_help.succeeded(),
        "{}; stderr={:?}",
        run_help.context(),
        run_help.stderr
    );
    assert!(String::from_utf8_lossy(&run_help.stdout).contains("Usage: oxurack run"));

    let patch = resource("turing-machine-midi.ron");
    let mixed = run(
        &[
            OsString::from("--trace-capacity"),
            OsString::from("4096"),
            OsString::from("run"),
            OsString::from("--patch"),
            OsString::from(patch.as_os_str()),
            OsString::from("--samples"),
            OsString::from("1"),
        ],
        b"",
    );
    assert!(
        mixed.failed_normally(),
        "{}; stderr={:?}",
        mixed.context(),
        mixed.stderr
    );
    assert!(String::from_utf8_lossy(&mixed.stderr).contains("error:"));
    assert!(
        mixed.stdout.is_empty(),
        "mixed parse failure started a session"
    );

    root_help.cleanup().expect("remove root-help artifacts");
    run_help.cleanup().expect("remove run-help artifacts");
    mixed.cleanup().expect("remove mixed-argv artifacts");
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
                    if output.len() as u64 > OUTPUT_LIMIT {
                        return Err(format!("PTY output exceeded {OUTPUT_LIMIT} bytes"));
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
fn pty_write(master: &OwnedFd, bytes: &[u8]) -> Result<(), String> {
    let mut written = 0;
    while written < bytes.len() {
        match nix::unistd::write(master, &bytes[written..]) {
            Ok(0) => return Err("PTY master write returned zero".to_owned()),
            Ok(count) => written += count,
            Err(nix::errno::Errno::EINTR) => {}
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
        Self::spawn_with_stdout(args, env, label, None)
    }

    fn spawn_closed_stdout(args: &[OsString], env: &[(&str, &str)], label: &str) -> Self {
        let (reader, writer) = nix::unistd::pipe().expect("create closed-reader MIDI pipe");
        drop(reader);
        Self::spawn_with_stdout(args, env, label, Some(Stdio::from(writer)))
    }

    fn spawn_with_stdout(
        args: &[OsString],
        env: &[(&str, &str)],
        label: &str,
        stdout_route: Option<Stdio>,
    ) -> Self {
        use nix::pty::openpty;
        use nix::sys::termios::tcgetattr;
        use nix::unistd::Pid;
        use std::os::unix::process::CommandExt;

        let artifacts = TempDir::new();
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
            .stdout(stdout_route.unwrap_or_else(Stdio::piped))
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
        };
        let session = nix::unistd::getsid(Some(Pid::from_raw(pid)));
        let process_group = nix::unistd::getpgid(Some(Pid::from_raw(pid)));
        let mut metadata = format!(
            "label={label}\npid={pid}\nprocess_group={pid}\nTERM=xterm-256color\ntest_hooks=removed then explicit overrides\ngeometry=100x100\nobserved_session={session:?}\nobserved_group={process_group:?}\n"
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
            thread::spawn(move || read_bounded_shared(stdout, stdout_path, reader_snapshot))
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
            deadline: Instant::now() + PROCESS_LIMIT,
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
        pty_write(&self.master, bytes)
    }

    fn wait_for(&mut self, predicate: impl Fn(&[u8]) -> bool) -> Result<PtyWait, String> {
        pty_capture_until(
            &self.master,
            &mut self.guard,
            &mut self.captured,
            &self.raw_path,
            predicate,
            self.deadline,
        )
    }

    fn wait_prompt(&mut self) -> Result<PtyWait, String> {
        let start = self.captured.len();
        self.wait_for(|bytes| empty_ready_prompt_is_current(&bytes[start..]))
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

    fn finish(&mut self) {
        self.finish_inner(true);
    }

    fn finish_without_quit(&mut self) {
        self.finish_inner(false);
    }

    fn finish_inner(&mut self, send_quit: bool) {
        let quit = if send_quit {
            self.send(b"quit\r")
        } else {
            Ok(())
        };
        let exit_wait = if quit.is_ok() {
            self.wait_for(|_| false)
        } else {
            Err("quit input not written".to_owned())
        };
        let mut status = match &exit_wait {
            Ok(PtyWait::Exited(status)) => Some(status.clone()),
            Ok(PtyWait::Closed) | Ok(PtyWait::Predicate) | Err(_) => {
                self.guard.wait_until(self.deadline)
            }
        };
        let mut kind = if status.is_some() {
            "natural"
        } else {
            self.guard.signal_owned_group();
            status = self.guard.wait_until(Instant::now() + CLEANUP_LIMIT);
            "forced"
        };
        if status.is_none() {
            kind = "unreaped_after_forced_cleanup";
        }
        let after = nix::sys::termios::tcgetattr(&self.master);
        let restored = after.as_ref().ok().map(|termios| *termios == self.baseline);
        let stdout_join = self
            .stdout_reader
            .take()
            .map(|reader| reader.join().is_ok());
        let stdout = self
            .stdout_snapshot
            .lock()
            .ok()
            .map(|captured| captured.clone());
        self.metadata.push_str(&format!(
            "exit_wait={exit_wait:?}\nquit_requested={send_quit}\nquit={quit:?}\nexit_kind={kind}\nexit_status={status:?}\nafter_termios={after:?}\ntermios_restored={restored:?}\nstdout_reader_joined={stdout_join:?}\nstdout={stdout:?}\n"
        ));
        std::fs::write(self.artifacts.path().join("process.txt"), &self.metadata)
            .expect("record PTY completion before assertions");
        self.finished_status = status;
        self.finished_kind = Some(kind);
        self.stdout = stdout;
        self.termios_restored = restored;
    }

    fn cleanup(self) -> io::Result<()> {
        self.artifacts.cleanup()
    }
}

#[cfg(unix)]
fn scoped_child_processes(parent_pid: u32) -> (std::process::Output, std::process::Output) {
    let children = Command::new("pgrep")
        .args(["-P", &parent_pid.to_string()])
        .output()
        .expect("list direct children of exact owned parent PID");
    let mut pids = String::from_utf8_lossy(&children.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .collect::<Vec<_>>();
    pids.push(parent_pid);
    let pid_list = pids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let processes = Command::new("ps")
        .args(["-p", &pid_list, "-o", "pid=,ppid=,command="])
        .output()
        .expect("read process rows for exact owned parent/child PIDs");
    (children, processes)
}

#[cfg(unix)]
fn parse_process_rows(output: &std::process::Output, parent_pid: u32) -> Vec<(u32, String)> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let pid = fields.next()?.parse::<u32>().ok()?;
            let ppid = fields.next()?.parse::<u32>().ok()?;
            let command = fields.collect::<Vec<_>>().join(" ");
            (ppid == parent_pid).then_some((pid, command))
        })
        .collect()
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
fn numeric_option_painted(bytes: &[u8], candidate: &[u8]) -> bool {
    if candidate.is_empty() || !candidate.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let visible = visible_terminal(bytes);
    let mut needle = Vec::with_capacity(candidate.len() + 1);
    needle.push(b'>');
    needle.extend_from_slice(candidate);
    visible
        .windows(needle.len())
        .enumerate()
        .any(|(start, window)| {
            if window != needle {
                return false;
            }
            let after = start + needle.len();
            let spaces = visible[after..]
                .iter()
                .take_while(|byte| **byte == b' ')
                .count();
            spaces >= 2
                || visible
                    .get(after)
                    .is_none_or(|byte| matches!(*byte, b'\r' | b'\n'))
        })
}

#[cfg(unix)]
fn wait_numeric_option(
    session: &mut PtySession,
    candidate: &[u8],
    start: usize,
) -> Result<PtyWait, String> {
    session.wait_for(|bytes| numeric_option_painted(&bytes[start..], candidate))
}

#[cfg(unix)]
fn choose(
    session: &mut PtySession,
    line: &[u8],
    candidate: &[u8],
    suffix: &[u8],
) -> Result<usize, String> {
    let start = session.captured.len();
    session.send(line)?;
    if candidate.iter().all(u8::is_ascii_digit) && !candidate.is_empty() {
        let numeric_start = session.captured.len();
        session.send(b"\t")?;
        wait_numeric_option(session, candidate, numeric_start)?;
    } else {
        session.send(b"\t")?;
        let expected = candidate
            .iter()
            .map(u8::to_ascii_uppercase)
            .collect::<Vec<_>>();
        session.wait_for(|bytes| {
            bytes[start..]
                .windows(expected.len())
                .any(|window| window == expected)
        })?;
    }
    session.send(b"\r")?;
    if !suffix.is_empty() {
        session.send(suffix)?;
    }
    Ok(start)
}

#[cfg(unix)]
fn submit_selected(session: &mut PtySession, start: usize, expected: &[u8]) -> Result<(), String> {
    let before = visible_terminal(&session.captured[start..]);
    if before
        .windows(expected.len())
        .any(|window| window == expected)
    {
        return Err(format!(
            "menu acceptance submitted before final Enter: {:?}",
            String::from_utf8_lossy(&before[before.len().saturating_sub(900)..])
        ));
    }
    session.send(b"\r")?;
    session.wait_for(|bytes| {
        bytes[start..]
            .windows(expected.len())
            .any(|window| window == expected)
    })?;
    session.wait_prompt()?;
    Ok(())
}

#[cfg(unix)]
fn command(session: &mut PtySession, line: &str, expected: &[u8]) -> Result<(), String> {
    let start = session.captured.len();
    session.send(line.as_bytes())?;
    session.send(b"\r")?;
    session.wait_for(|bytes| {
        bytes[start..]
            .windows(expected.len())
            .any(|window| window == expected)
    })?;
    session.wait_prompt()?;
    Ok(())
}

#[cfg(unix)]
fn assert_no_candidate(session: &mut PtySession, line: &[u8], stale: &[u8]) -> Result<(), String> {
    let start = session.captured.len();
    session.send(line)?;
    session.send(b"\t")?;
    let _ = session.pump_for(Duration::from_millis(200));
    let tail = visible_terminal(&session.captured[start..]);
    let tail_upper = tail.iter().map(u8::to_ascii_uppercase).collect::<Vec<_>>();
    let stale_upper = stale.iter().map(u8::to_ascii_uppercase).collect::<Vec<_>>();
    if tail_upper
        .windows(stale_upper.len())
        .any(|window| window == stale_upper)
    {
        return Err(format!(
            "stale candidate visible: {:?}",
            String::from_utf8_lossy(&tail[tail.len().saturating_sub(500)..])
        ));
    }
    session.send(b"\r")?;
    session.wait_for(|bytes| {
        bytes[start..]
            .windows(b"usage:".len())
            .any(|window| window.eq_ignore_ascii_case(b"usage:"))
    })?;
    session.wait_prompt()?;
    Ok(())
}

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
fn send_json_frame(stream: &mut UnixStream, message: serde_json::Value) -> io::Result<()> {
    let payload = serde_json::to_vec(&message)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let length = u32::try_from(payload.len())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    stream.write_all(&length.to_be_bytes())?;
    stream.write_all(&payload)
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
    use nix::errno::Errno;
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use nix::unistd::read;

    let Some(stderr) = stderr else {
        return Err("worker stderr reader is closed".to_owned());
    };
    while Instant::now() < deadline {
        let mut descriptors = [
            PollFd::new(master.as_fd(), PollFlags::POLLIN | PollFlags::POLLHUP),
            PollFd::new(stderr.as_fd(), PollFlags::POLLIN | PollFlags::POLLHUP),
        ];
        poll(&mut descriptors, PollTimeout::from(20u16))
            .map_err(|error| format!("poll worker terminal: {error}"))?;
        for index in 0..descriptors.len() {
            if !descriptors[index]
                .revents()
                .is_some_and(|events| events.intersects(PollFlags::POLLIN | PollFlags::POLLHUP))
            {
                continue;
            }
            let mut bytes = [0u8; 4096];
            let read_result = if index == 0 {
                read(master, &mut bytes)
            } else {
                read(stderr, &mut bytes)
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
        if visible_terminal(output).ends_with(b"[ready]> ") {
            return Ok(());
        }
    }
    Err(format!(
        "worker terminal prompt exceeded deadline; tail={:?}",
        String::from_utf8_lossy(&output[output.len().saturating_sub(800)..])
    ))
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

    let artifacts = TempDir::new();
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
        pty_write(&pty.master, b"status\r")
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
    let quit_input_write =
        if quit_input_record.is_ok() && guard.child.try_wait().ok().flatten().is_none() {
            pty_write(&pty.master, b"quit\r")
        } else {
            Err("quit input not written because recording failed or the child exited".to_owned())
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
        Ok(PtyWait::Exited(status)) => Some(status.clone()),
        Ok(PtyWait::Closed) => guard.wait_until(deadline),
        Ok(PtyWait::Predicate) | Err(_) => guard.wait_until(deadline),
    };
    let mut exit_kind = if exit_status.is_some() {
        "natural"
    } else {
        guard.signal_owned_group();
        exit_status = guard.wait_until(Instant::now() + CLEANUP_LIMIT);
        "forced"
    };
    if exit_status.is_none() {
        exit_kind = "unreaped_after_forced_cleanup";
    }
    metadata.push_str(&format!(
        "ready_result={ready_result:?}\nstatus_input_record={status_input_record:?}\nstatus_input_write={status_input_write:?}\nstatus_result={status_result:?}\nstatus_text_ok={status_text_ok}\nquit_input_record={quit_input_record:?}\nquit_input_write={quit_input_write:?}\nexit_wait={exit_wait:?}\nexit_kind={exit_kind}\nexit_status={exit_status:?}\n"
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
    artifacts
        .cleanup()
        .expect("remove successful PTY case artifacts");
}

#[cfg(unix)]
#[test]
fn real_tty_completion_history_and_edited_line_execute_commands() {
    use nix::pty::openpty;
    use nix::unistd::Pid;
    use std::os::unix::process::CommandExt;

    let artifacts = TempDir::new();
    let raw_path = artifacts.path().join("pty.raw");
    std::fs::write(&raw_path, []).expect("create PTY raw artifact");
    let input_path = artifacts.path().join("pty-input.raw");
    std::fs::write(&input_path, []).expect("create PTY input artifact");
    std::fs::write(
        artifacts.path().join("argv.txt"),
        "oxurack <completion/history/editor regression>",
    )
    .expect("write PTY argv artifact");
    let requested_size = nix::libc::winsize {
        ws_row: 100,
        ws_col: 100,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pty = openpty(Some(&requested_size), None).expect("open 100x100 PTY");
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
    // SAFETY: establish a controlling terminal for this owned PTY child.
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
    };
    let session = nix::unistd::getsid(Some(Pid::from_raw(pid)));
    let process_group = nix::unistd::getpgid(Some(Pid::from_raw(pid)));
    let mut metadata = format!(
        "pid={pid}\nprocess_group={pid}\nTERM=xterm-256color\ntest_hooks=removed\ngeometry=100x100\nobserved_session={session:?}\nobserved_group={process_group:?}\n"
    );
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record child ownership before assertions");
    let session_ok = session.is_ok_and(|session| session.as_raw() == pid);
    let group_ok = process_group.is_ok_and(|group| group.as_raw() == pid);
    let mut captured = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(8);
    let ready_start = captured.len();
    let ready = pty_capture_until(
        &pty.master,
        &mut guard,
        &mut captured,
        &raw_path,
        |bytes| empty_ready_prompt_is_current(&bytes[ready_start..]),
        deadline,
    );

    let completion_start = captured.len();
    let prefix_recorded = record_pty_input(&input_path, b"stat");
    let prefix_write = if matches!(&ready, Ok(PtyWait::Predicate)) && prefix_recorded.is_ok() {
        pty_write(&pty.master, b"stat")
    } else {
        Err("completion prefix withheld because prompt or receipt failed".to_owned())
    };
    let tab_recorded = record_pty_input(&input_path, b"\t");
    let tab_write = if prefix_write.is_ok() && tab_recorded.is_ok() {
        pty_write(&pty.master, b"\t")
    } else {
        Err("completion Tab withheld because prefix or receipt failed".to_owned())
    };
    let menu_result = if tab_write.is_ok() {
        pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            &raw_path,
            |bytes| {
                bytes
                    .windows(b"STATUS".len())
                    .any(|window| window == b"STATUS")
            },
            deadline,
        )
    } else {
        Err("completion Tab was not written".to_owned())
    };
    let menu_visible = matches!(&menu_result, Ok(PtyWait::Predicate));
    let menu_accept_recorded = record_pty_input(&input_path, b"\r");
    let menu_accept_write = if menu_visible && menu_accept_recorded.is_ok() {
        pty_write(&pty.master, b"\r")
    } else {
        Err("completion acceptance withheld because no candidate menu was observed".to_owned())
    };
    let accept_start = captured.len();
    let menu_accept_result = if menu_accept_write.is_ok() {
        pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            &raw_path,
            |bytes| {
                let text = String::from_utf8_lossy(bytes);
                text.contains("[ready]> status")
                    && !text.contains("patch=<unloaded> sample=0 running=false")
            },
            deadline,
        )
    } else {
        Err("completion acceptance was not written".to_owned())
    };
    let reply_absent_after_accept = !captured[accept_start..]
        .windows(b"patch=<unloaded> sample=0 running=false".len())
        .any(|window| window == b"patch=<unloaded> sample=0 running=false");
    let submit_recorded = record_pty_input(&input_path, b"\r");
    let submit_write =
        if menu_accept_write.is_ok() && menu_accept_result.is_ok() && submit_recorded.is_ok() {
            pty_write(&pty.master, b"\r")
        } else {
            Err("completion submission withheld because candidate acceptance failed".to_owned())
        };
    let completion_result = if submit_write.is_ok() {
        pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            &raw_path,
            |bytes| status_response_is_followed_by_ready(&bytes[completion_start..]),
            deadline,
        )
    } else {
        Err("completed command was not submitted".to_owned())
    };

    let history_start = captured.len();
    let history_input = b"\x1b[A\r";
    let history_recorded = record_pty_input(&input_path, history_input);
    let history_write = if completion_result.is_ok() && history_recorded.is_ok() {
        pty_write(&pty.master, history_input)
    } else {
        Err("history input withheld because completion did not return ready".to_owned())
    };
    let history_result = if history_write.is_ok() {
        pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            &raw_path,
            |bytes| status_response_is_followed_by_ready(&bytes[history_start..]),
            deadline,
        )
    } else {
        Err("history input was not written".to_owned())
    };

    let edit_start = captured.len();
    let edit_input = b"statx\x7fus\r";
    let edit_recorded = record_pty_input(&input_path, edit_input);
    let edit_write = if history_result.is_ok() && edit_recorded.is_ok() {
        pty_write(&pty.master, edit_input)
    } else {
        Err("edited-line input withheld because history did not return ready".to_owned())
    };
    let edit_result = if edit_write.is_ok() {
        pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            &raw_path,
            |bytes| status_response_is_followed_by_ready(&bytes[edit_start..]),
            deadline,
        )
    } else {
        Err("edited-line input was not written".to_owned())
    };
    let quit_recorded = record_pty_input(&input_path, b"quit\r");
    let quit_write = if quit_recorded.is_ok() && guard.child.try_wait().ok().flatten().is_none() {
        pty_write(&pty.master, b"quit\r")
    } else {
        Err("quit withheld because child exited or recording failed".to_owned())
    };
    let exit_wait = if quit_write.is_ok() {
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
        Ok(PtyWait::Exited(status)) => Some(status.clone()),
        Ok(PtyWait::Closed) | Ok(PtyWait::Predicate) | Err(_) => guard.wait_until(deadline),
    };
    let mut exit_kind = if exit_status.is_some() {
        "natural"
    } else {
        guard.signal_owned_group();
        exit_status = guard.wait_until(Instant::now() + CLEANUP_LIMIT);
        "forced"
    };
    if exit_status.is_none() {
        exit_kind = "unreaped_after_forced_cleanup";
    }
    let status_count = captured
        .windows(b"patch=<unloaded> sample=0 running=false".len())
        .filter(|window| *window == b"patch=<unloaded> sample=0 running=false")
        .count();
    metadata.push_str(&format!(
        "ready={ready:?}\nprefix_recorded={prefix_recorded:?}\nprefix_write={prefix_write:?}\ntab_recorded={tab_recorded:?}\ntab_write={tab_write:?}\nmenu_result={menu_result:?}\nmenu_accept_recorded={menu_accept_recorded:?}\nmenu_accept_write={menu_accept_write:?}\nmenu_accept_result={menu_accept_result:?}\nreply_absent_after_accept={reply_absent_after_accept}\nsubmit_recorded={submit_recorded:?}\nsubmit_write={submit_write:?}\ncompletion_result={completion_result:?}\nhistory_recorded={history_recorded:?}\nhistory_write={history_write:?}\nhistory_result={history_result:?}\nedit_recorded={edit_recorded:?}\nedit_write={edit_write:?}\nedit_result={edit_result:?}\nstatus_count={status_count}\nquit_recorded={quit_recorded:?}\nquit_write={quit_write:?}\nexit_wait={exit_wait:?}\nexit_kind={exit_kind}\nexit_status={exit_status:?}\n"
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record completion case process outcomes before assertions");

    assert!(
        session_ok && group_ok,
        "child ownership mismatch; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        matches!(ready, Ok(PtyWait::Predicate)),
        "ready prompt not reached; {}\n{metadata}\n{}",
        artifacts.path().display(),
        String::from_utf8_lossy(&captured)
    );
    assert!(
        menu_visible,
        "completion menu candidate was not painted; {}\n{metadata}\n{}",
        artifacts.path().display(),
        String::from_utf8_lossy(&captured)
    );
    assert!(
        menu_accept_result.is_ok() && reply_absent_after_accept,
        "accepting completion submitted the command or failed to keep it editable; {}\n{metadata}\n{}",
        artifacts.path().display(),
        String::from_utf8_lossy(&captured)
    );
    assert!(
        completion_result.is_ok() && history_result.is_ok() && edit_result.is_ok(),
        "completion/history/edited command did not execute status; {}\n{metadata}\n{}",
        artifacts.path().display(),
        String::from_utf8_lossy(&captured)
    );
    assert!(
        status_count >= 3,
        "completion/history/edited line did not execute status; {}\n{metadata}\n{}",
        artifacts.path().display(),
        String::from_utf8_lossy(&captured)
    );
    assert_eq!(
        exit_kind,
        "natural",
        "editor quit was not natural; {}\n{metadata}",
        artifacts.path().display()
    );
    assert!(
        exit_status.is_some_and(|status| status.success()),
        "editor process failed; {}\n{metadata}",
        artifacts.path().display()
    );
    artifacts
        .cleanup()
        .expect("remove successful completion case artifacts");
}

#[cfg(unix)]
#[test]
fn real_tty_completion_regression_preserves_editing_freshness_and_watch() {
    let ansi_digits = b"\x1b[0m\x1b[24;1H\x1b[0m";
    assert!(!numeric_option_painted(ansi_digits, b"0"));
    assert!(!numeric_option_painted(b"[ready]> note history 1", b"1"));
    assert!(!numeric_option_painted(b">10    ", b"1"));
    assert!(!numeric_option_painted(b">10    ", b"0"));
    let prior_menu = b">2    [ready]> ";
    let action_boundary = prior_menu
        .windows(b"[ready]>".len())
        .position(|window| window == b"[ready]>")
        .expect("ready action boundary");
    assert!(!numeric_option_painted(
        &prior_menu[action_boundary..],
        b"2"
    ));
    assert!(numeric_option_painted(
        b"\x1b[?25l\r\n>0       \x1b[0m",
        b"0"
    ));
    assert!(numeric_option_painted(b"\r\n>2       \x1b[0m", b"2"));

    let patch = resource("turing-machine-lfo.ron");
    let mut run = PtySession::spawn(
        &[OsString::from("--patch"), OsString::from(patch.as_os_str())],
        &[("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE", "300")],
        "completion/history/freshness/watch public regression",
    );
    let initial_ready = run.wait_prompt();
    let mut steps = Vec::new();
    let initial_get = command(
        &mut run,
        "get tm_main inversion_probability",
        b"tm_main.inversion_probability=0.25",
    );
    steps.push(("initial getter", initial_get));

    // Mid-token Left/Backspace completion keeps the literal argument suffix.
    let start = run.captured.len();
    let middle_edit = (|| {
        run.send(b"set tm_main inversion_pX 0.5")?;
        run.send(b"\x1b[D\x1b[D\x1b[D\x1b[D")?;
        run.send(b"\x7f")?;
        run.send(b"\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"INVERSION_PROBABILITY".len())
                .any(|window| window == b"INVERSION_PROBABILITY")
        })?;
        run.send(b"\r")?;
        let tail = visible_terminal(&run.captured[start..]);
        if tail
            .windows(b"= 0.5".len())
            .any(|window| window == b"= 0.5")
        {
            return Err("menu acceptance submitted the mid-token set".to_owned());
        }
        run.send(b"\r")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"tm_main.inversion_probability=0.5".len())
                .any(|window| window == b"tm_main.inversion_probability=0.5")
        })?;
        run.wait_prompt()?;
        Ok(())
    })();
    steps.push(("mid-token Left/Backspace completion", middle_edit));

    let start = run.captured.len();
    let deleted_token = (|| {
        run.send(b"get tm_main invX")?;
        run.send(b"\x7f\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"INVERSION_PROBABILITY".len())
                .any(|window| window == b"INVERSION_PROBABILITY")
        })?;
        run.send(b"\r\r")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"tm_main.inversion_probability=0.5".len())
                .any(|window| window == b"tm_main.inversion_probability=0.5")
        })?;
        run.wait_prompt()?;
        Ok(())
    })();
    steps.push(("backspace completion", deleted_token));

    let set_original = command(
        &mut run,
        "set tm_main inversion_probability 0.25",
        b"tm_main.inversion_probability=0.25",
    );
    steps.push(("set parameter", set_original));

    let start = choose(
        &mut run,
        b"get tm_main invZZ\x1b[D\x1b[D",
        b"INVERSION_PROBABILITY",
        b"",
    );
    let same_token_suffix = start
        .and_then(|start| submit_selected(&mut run, start, b"tm_main.inversion_probability=0.25"));
    steps.push(("same-token suffix completion", same_token_suffix));

    let start = choose(
        &mut run,
        b"set tm_main invZZ 0.375\x1b[D\x1b[D\x1b[D\x1b[D\x1b[D\x1b[D\x1b[D\x1b[D",
        b"INVERSION_PROBABILITY",
        b"",
    );
    let full_buffer = start
        .and_then(|start| submit_selected(&mut run, start, b"tm_main.inversion_probability=0.375"));
    steps.push(("FullBuffer suffix preservation", full_buffer));
    let fresh_get = command(
        &mut run,
        "get tm_main inversion_probability",
        b"tm_main.inversion_probability=0.375",
    );
    steps.push(("fresh getter", fresh_get));

    let start = run.captured.len();
    let unicode = (|| {
        run.send("get\u{2003}tm_m".as_bytes())?;
        run.send(b"\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"TM_MAIN".len())
                .any(|window| window == b"TM_MAIN")
        })?;
        run.send(b"\r")?;
        run.send(b"inv")?;
        run.send(b"\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"INVERSION_PROBABILITY".len())
                .any(|window| window == b"INVERSION_PROBABILITY")
        })?;
        run.send(b"\r")?;
        submit_selected(&mut run, start, b"tm_main.inversion_probability=0.375")
    })();
    steps.push(("UTF-8 EM SPACE completion", unicode));

    let set_half = command(
        &mut run,
        "set tm_main inversion_probability 0.5",
        b"tm_main.inversion_probability=0.5",
    );
    steps.push(("set history value", set_half));
    let start = run.captured.len();
    let history_edit = (|| {
        run.send(b"\x1b[A")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"set tm_main inversion_probability 0.5".len())
                .any(|window| window == b"set tm_main inversion_probability 0.5")
        })?;
        run.send(b"\x1b[D7\r")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"tm_main.inversion_probability=0.75".len())
                .any(|window| window == b"tm_main.inversion_probability=0.75")
        })?;
        run.wait_prompt()?;
        Ok(())
    })();
    steps.push(("history edit to 0.75", history_edit));
    let get_three_quarters = command(
        &mut run,
        "get tm_main inversion_probability",
        b"tm_main.inversion_probability=0.75",
    );
    steps.push(("fresh 0.75 getter", get_three_quarters));

    let start = run.captured.len();
    run.send(b"\x1b[A\x1b[B")
        .expect("send Up/Down draft restoration controls");
    let draft_result = run.pump_for(Duration::from_millis(50));
    let draft = visible_terminal(&run.captured[start..]);
    let draft_empty = draft
        .windows(b"[ready]> ".len())
        .rposition(|window| window == b"[ready]> ")
        .is_some_and(|offset| draft[offset + b"[ready]> ".len()..].trim_ascii().is_empty());
    steps.push((
        "Up/Down empty draft",
        if draft_empty {
            Ok(())
        } else {
            Err(format!("draft={draft:?} pump={draft_result:?}"))
        },
    ));
    let get_after_draft = command(
        &mut run,
        "get tm_main inversion_probability",
        b"tm_main.inversion_probability=0.75",
    );
    steps.push(("command after restored draft", get_after_draft));

    let start = run.captured.len();
    let unpatch_and_patch = (|| {
        run.send(b"unpatch clock_main pulse t\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"TM_MAIN".len())
                .any(|window| window == b"TM_MAIN")
        })?;
        run.send(b"\rcl\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"CLOCK".len())
                .any(|window| window == b"CLOCK")
        })?;
        run.send(b"\r\t")?;
        let occurrence_start = run.captured.len();
        wait_numeric_option(&mut run, b"0", occurrence_start)?;
        run.send(b"\r")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"unpatch clock_main pulse tm_main clock 0".len())
                .any(|window| window == b"unpatch clock_main pulse tm_main clock 0")
        })?;
        submit_selected(&mut run, start, b"disconnected occurrence 0")?;
        let patch_start = run.captured.len();
        run.send(b"patch clock_main pu\t")?;
        run.wait_for(|bytes| {
            bytes[patch_start..]
                .windows(b"PULSE".len())
                .any(|window| window == b"PULSE")
        })?;
        run.send(b"\r")?;
        run.send(b"tm_main clo\t")?;
        run.wait_for(|bytes| {
            bytes[patch_start..]
                .windows(b"CLOCK".len())
                .any(|window| window == b"CLOCK")
        })?;
        run.send(b"\r\r")?;
        run.wait_for(|bytes| {
            bytes[patch_start..]
                .windows(b"connected occurrence 0".len())
                .any(|window| window == b"connected occurrence 0")
        })?;
        run.wait_prompt()?;
        Ok(())
    })();
    steps.push(("directional patch/unpatch occurrence 0", unpatch_and_patch));

    let label = (|| {
        let start = choose(
            &mut run,
            b"label set cable clock_main pulse tm_main clock ",
            b"0",
            b"",
        )?;
        run.send(b"ta\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"TAGS".len())
                .any(|window| window == b"TAGS")
        })?;
        run.send(b"\r")?;
        run.send(b"[\"from-tab\"]\r")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"label updated".len())
                .any(|window| window == b"label updated")
        })?;
        run.wait_prompt()?;
        let start = choose(
            &mut run,
            b"label get cable clock_main pulse tm_main clock 0 t",
            b"TAGS",
            b"",
        )?;
        submit_selected(&mut run, start, b"from-tab")
    })();
    steps.push(("label occurrence/field completion", label));

    let notes = (|| {
        command(&mut run, "note add (\"first\", None)", b"note added")?;
        command(&mut run, "note delete 1 None", b"note deleted id=1")?;
        command(&mut run, "note add (\"second\", None)", b"note added")?;
        let start = choose(&mut run, b"note history 1", b"1", b"")?;
        submit_selected(&mut run, start, b"deleted=true")?;
        let start = choose(&mut run, b"note edit ", b"2", b"")?;
        let active = visible_terminal(&run.captured[start..]);
        if active.windows(b"1".len()).any(|window| window == b"1") {
            return Err(format!(
                "deleted note ID 1 appeared in active-ID menu: {active:?}"
            ));
        }
        run.send(b"(\"edited\", None)")?;
        submit_selected(&mut run, start, b"note edited id=2")?;
        let start = choose(&mut run, b"note history 2", b"2", b"")?;
        submit_selected(&mut run, start, b"text=Some(\"edited\")")?;
        let start = choose(&mut run, b"note delete ", b"2", b"")?;
        run.send(b"None")?;
        submit_selected(&mut run, start, b"note deleted id=2")?;
        let start = choose(&mut run, b"note history 2", b"2", b"")?;
        submit_selected(&mut run, start, b"deleted=true")
    })();
    steps.push(("note tombstone/history and active IDs", notes));

    let freshness = (|| {
        command(&mut run, "remove lfo_main", b"removed lfo_main")?;
        assert_no_candidate(&mut run, b"get lfo", b"LFO_MAIN")?;
        command(&mut run, "unload", b"unloaded")?;
        assert_no_candidate(&mut run, b"remove ", b"CLOCK_MAIN")?;
        command(&mut run, &format!("load {}", patch.display()), b"loaded")?;
        command(&mut run, "restart", b"restarted at sample 0")?;
        let start = choose(&mut run, b"get lfo_main fre", b"FREQUENCY_HZ", b"")?;
        submit_selected(&mut run, start, b"lfo_main.frequency_hz=0.5")
    })();
    steps.push(("stale candidate removal/unload/reload/restart", freshness));

    let scope_template = (|| {
        let start = choose(
            &mut run,
            b"scope-select [(\"lfo_main\",\"bi",
            b"BIPOLAR_OUT",
            b"",
        )?;
        submit_selected(&mut run, start, b"Scope selectors updated")?;
        command(
            &mut run,
            "scope text",
            b"module=\"lfo_main\" port=\"bipolar_out\"",
        )
    })();
    steps.push(("serialized Scope selector template", scope_template));

    let watched_menu = (|| {
        command(
            &mut run,
            "set tm_main inversion_probability 0.25",
            b"tm_main.inversion_probability=0.25",
        )?;
        command(&mut run, "watch on", b"observation watch on")?;
        command(&mut run, "play", b"playing from sample")?;
        let start = run.captured.len();
        run.send(b"sta\t")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"STATUS".len())
                .any(|window| window == b"STATUS")
        })?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"change=Core(ParameterChanged".len())
                .any(|window| window == b"change=Core(ParameterChanged")
        })?;
        let first = visible_terminal(&run.captured[start..]);
        if first
            .windows(b"global BPM is patch metadata".len())
            .any(|window| window == b"global BPM is patch metadata")
        {
            return Err("Tab submitted status while watch was active".to_owned());
        }
        let event_at = run.captured[start..]
            .windows(b"change=Core(ParameterChanged".len())
            .position(|window| window == b"change=Core(ParameterChanged")
            .map(|offset| offset + start)
            .ok_or_else(|| "watch ParameterChanged frame absent".to_owned())?;
        let event_end = run.captured[event_at..]
            .windows(b"\r\n".len())
            .position(|window| window == b"\r\n")
            .map(|offset| offset + event_at)
            .ok_or_else(|| "watch ParameterChanged frame has no terminal line ending".to_owned())?;
        let redraw_start = event_end + 2;
        run.wait_for(|bytes| {
            bytes[redraw_start..]
                .windows(b"sta".len())
                .any(|window| window == b"sta")
        })?;
        let redraw = visible_terminal(&run.captured[redraw_start..]);
        if !redraw.windows(b"sta".len()).any(|window| window == b"sta")
            || !redraw
                .windows(b"STATUS".len())
                .any(|window| window == b"STATUS")
        {
            return Err(format!(
                "watch did not repaint partial status/menu: {redraw:?}"
            ));
        }
        run.send(b"\r")?;
        let _ = run.pump_for(Duration::from_millis(50));
        run.send(b"\r")?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"patch=".len())
                .any(|window| window == b"patch=")
        })?;
        run.wait_for(|bytes| {
            bytes[start..]
                .windows(b"inversion_probability=0.5".len())
                .any(|window| window == b"inversion_probability=0.5")
        })?;
        run.wait_prompt()?;
        Ok(())
    })();
    steps.push((
        "sample-300 watch repaint keeps open STATUS menu and partial input",
        watched_menu,
    ));

    let trace_deadline = Instant::now() + Duration::from_secs(4);
    let stdout_nonempty_before_quit = loop {
        let nonempty = run
            .stdout_snapshot
            .lock()
            .is_ok_and(|captured| !captured.bytes.is_empty());
        if nonempty {
            break true;
        }
        if Instant::now() >= trace_deadline || run.guard.child.try_wait().ok().flatten().is_some() {
            break false;
        }
        let _ = run.pump_for(Duration::from_millis(20));
    };
    run.finish();
    let stdout_bytes = run
        .stdout
        .as_ref()
        .map_or(&[][..], |output| output.bytes.as_slice());
    let midi_valid = !stdout_bytes.is_empty()
        && stdout_bytes.ends_with(b"\n")
        && stdout_bytes
            .split(|byte| *byte == b'\n')
            .filter(|row| !row.is_empty())
            .all(|row| {
                let Some(separator) = row.iter().position(|byte| *byte == b'|') else {
                    return false;
                };
                let sample = &row[..separator];
                let bytes = &row[separator + 1..];
                !sample.is_empty()
                    && sample.iter().all(u8::is_ascii_digit)
                    && bytes.split(|byte| *byte == b' ').count() == 3
                    && bytes
                        .split(|byte| *byte == b' ')
                        .all(|byte| byte.len() == 2 && byte.iter().all(u8::is_ascii_hexdigit))
            });
    let step_summary = steps
        .iter()
        .map(|(name, result)| format!("{name}: {result:?}"))
        .collect::<Vec<_>>()
        .join("\n");
    run.metadata.push_str(&format!("step_results=\n{step_summary}\nstdout_nonempty_before_quit={stdout_nonempty_before_quit}\nstdout_captured_after_natural_reap=true\nstdout_is_strict_nonempty_midi={midi_valid}\nstdout_bytes={}\n", stdout_bytes.len()));
    std::fs::write(run.artifacts.path().join("process.txt"), &run.metadata)
        .expect("record completion scenario outcomes before assertions");

    assert!(
        matches!(initial_ready, Ok(PtyWait::Predicate)),
        "initial prompt absent; {}\n{}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        steps.iter().all(|(_, result)| result.is_ok()),
        "completion regression scenario failed; {}\n{}\n{}",
        run.artifacts.path().display(),
        run.metadata,
        String::from_utf8_lossy(&run.captured)
    );
    assert!(
        stdout_nonempty_before_quit,
        "no MIDI stdout appeared during the source's bounded post-play window; {}\n{}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        midi_valid,
        "live rack stdout was not a nonempty strict MIDI trace: {:?}; {}",
        stdout_bytes, run.metadata
    );
    assert_eq!(
        run.finished_kind,
        Some("natural"),
        "PTY child needed forced cleanup; {}\n{}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        run.finished_status.is_some_and(|status| status.success()),
        "PTY child failed; {}\n{}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert_eq!(
        run.termios_restored,
        Some(true),
        "full master Termios state was not restored; {}\n{}",
        run.artifacts.path().display(),
        run.metadata
    );
    run.cleanup()
        .expect("remove successful full completion case artifacts");
}

#[cfg(unix)]
#[test]
fn controlled_editor_closed_stderr_fails_paint_without_ack() {
    use nix::pty::openpty;
    use nix::sys::termios::tcgetattr;
    use nix::unistd::Pid;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;

    let artifacts = TempDir::new();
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
    let mut guard = ChildGuard {
        child,
        process_group: Some(pid),
    };
    drop(pty.slave);
    let session = nix::unistd::getsid(Some(Pid::from_raw(pid)));
    let group = nix::unistd::getpgid(Some(Pid::from_raw(pid)));
    let mut metadata = format!(
        "pid={pid}\nprocess_group={pid}\nobserved_session={session:?}\nobserved_group={group:?}\nmode=tty\nTERM=dumb\n"
    );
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
        JsonFrameReader::new(control.try_clone().expect("clone control reader"))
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
        pty_write(&pty.master, b"status\r")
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
    let exit_deadline = Instant::now() + Duration::from_secs(3);
    while guard.child.try_wait().ok().flatten().is_none() && Instant::now() < exit_deadline {
        match control_reader.receive(Duration::from_millis(20)) {
            Ok(Some(message)) => controls.push(message),
            Ok(None) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(error) => {
                controls.push(serde_json::json!({"test_reader_error":error.to_string()}));
                break;
            }
        }
    }
    let mut status = guard.child.try_wait().ok().flatten();
    if status.is_none() {
        guard.signal_owned_group();
        status = guard.wait_until(Instant::now() + CLEANUP_LIMIT);
    }
    let stdout_result = stdout_reader.join().ok();
    let termios_after = tcgetattr(&pty.master);
    let restored = termios_after
        .as_ref()
        .ok()
        .is_some_and(|after| *after == baseline);
    metadata.push_str(&format!(
        "ready={ready:?}\nhello={hello:?}\nready_ok={ready_ok}\nhello_ok={hello_ok}\nprompt_result={prompt_result:?}\nprompt_ready={prompt_ready}\ninput_record={input_record:?}\ninput_write={input_write:?}\nrequest={request:?}\nrequest_ok={request_ok}\nstderr_reader_closed=true\nprotected_send={protected:?}\ncontrols={controls:?}\nexit_status={status:?}\ntermios_after={termios_after:?}\ntermios_restored={restored}\nstdout={stdout_result:?}\n"
    ));
    std::fs::write(artifacts.path().join("process.txt"), &metadata)
        .expect("record failure outcome before assertions");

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
    artifacts
        .cleanup()
        .expect("remove successful failed-paint artifacts");
}

#[cfg(unix)]
#[test]
fn public_closed_midi_reader_reaps_workers_and_restores_terminal_before_parent_exit() {
    let patch = resource("turing-machine-midi.ron");
    let mut run = PtySession::spawn_closed_stdout(
        &[OsString::from("--patch"), OsString::from(patch.as_os_str())],
        &[("OXURACK_RACK_LIVE_TEST_POST_REAP_MS", "150")],
        "public closed MIDI stdout reader",
    );
    run.metadata
        .push_str("stdout_reader=closed before spawn; post-reap witness hook=150ms\n");
    let prompt = run.wait_prompt();
    let parent_pid = run.guard.child.id();
    let (child_snapshot, process_snapshot) = scoped_child_processes(parent_pid);
    std::fs::write(
        run.artifacts.path().join("children-before-play.ps.raw"),
        &process_snapshot.stdout,
    )
    .expect("preserve direct-child process snapshot");
    let workers = parse_process_rows(&process_snapshot, parent_pid);
    let editor = workers
        .iter()
        .find(|(_, command)| command.contains("--editor-worker"));
    let trace = workers
        .iter()
        .find(|(_, command)| command.contains("--trace-worker"));
    let worker_dirs = [
        editor.and_then(|(_, command)| worker_directory(command, "--editor-worker")),
        trace.and_then(|(_, command)| worker_directory(command, "--trace-worker")),
    ];
    run.metadata.push_str(&format!(
        "startup_prompt={prompt:?}\npgrep_exit={:?}\npgrep_stderr={:?}\nps_exit={:?}\nps_stderr={:?}\nchildren_before_play={workers:?}\neditor_dir={:?}\ntrace_dir={:?}\n",
        child_snapshot.status,
        String::from_utf8_lossy(&child_snapshot.stderr),
        process_snapshot.status,
        String::from_utf8_lossy(&process_snapshot.stderr),
        worker_dirs[0],
        worker_dirs[1],
    ));
    std::fs::write(run.artifacts.path().join("process.txt"), &run.metadata)
        .expect("record actual helper ownership before commands");

    let setup = (|| {
        prompt?;
        if !child_snapshot.status.success() || !process_snapshot.status.success() {
            return Err(format!(
                "scoped process inventory failed: pgrep={:?}, ps={:?}",
                child_snapshot.status, process_snapshot.status
            ));
        }
        let editor = editor.ok_or_else(|| format!("editor worker absent: {workers:?}"))?;
        let trace = trace.ok_or_else(|| format!("trace worker absent: {workers:?}"))?;
        let _ = (editor, trace);
        if worker_dirs.iter().any(Option::is_none) {
            return Err(format!(
                "worker command omitted owned directory: {workers:?}"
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
    run.metadata.push_str(&format!("play_setup={setup:?}\n"));

    let mut parent_live_cleanup = false;
    let mut last_child_snapshot = String::new();
    let witness_deadline = Instant::now() + Duration::from_secs(3);
    while setup.is_ok() && Instant::now() < witness_deadline {
        let (_, snapshot) = scoped_child_processes(parent_pid);
        let child_rows = parse_process_rows(&snapshot, parent_pid);
        last_child_snapshot = String::from_utf8_lossy(&snapshot.stdout).into_owned();
        let helpers_gone = workers
            .iter()
            .all(|(pid, _)| !child_rows.iter().any(|(candidate, _)| candidate == pid));
        let paths_removed = worker_dirs
            .iter()
            .flatten()
            .all(|directory| !directory.exists());
        let parent_alive = run.guard.child.try_wait().ok().flatten().is_none();
        let termios = nix::sys::termios::tcgetattr(&run.master);
        let restored = termios
            .as_ref()
            .is_ok_and(|current| *current == run.baseline);
        if parent_alive && helpers_gone && paths_removed && restored {
            parent_live_cleanup = true;
            run.metadata.push_str(&format!(
                "parent_live_cleanup=true\nhelpers_gone=true\nworker_paths_removed=true\ntermios_restored_while_parent_alive=true\ntermios_observation={termios:?}\n"
            ));
            break;
        }
        if !parent_alive {
            break;
        }
        let _ = run.pump_for(Duration::from_millis(5));
    }
    run.metadata.push_str(&format!(
        "parent_live_cleanup={parent_live_cleanup}\nlast_direct_child_snapshot={last_child_snapshot:?}\n"
    ));
    run.finish_without_quit();
    let status = run.finished_status.clone();
    let restored_after_exit = run.termios_restored;
    let terminal = visible_terminal(&run.captured).to_ascii_lowercase();
    run.metadata.push_str(&format!(
        "final_exit={status:?}\ntermios_restored_after_exit={restored_after_exit:?}\nvisible_terminal={terminal:?}\n"
    ));
    std::fs::write(run.artifacts.path().join("process.txt"), &run.metadata)
        .expect("preserve closed-reader outcome before assertions");

    assert!(
        setup.is_ok(),
        "trace setup failed; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        parent_live_cleanup,
        "workers/paths/terminal were not cleaned while parent remained alive; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        status
            .as_ref()
            .is_some_and(|status| status.code() == Some(1)),
        "closed stdout reader did not produce explicit exit 1; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        restored_after_exit == Some(true),
        "full terminal state was not restored after reap; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        !String::from_utf8_lossy(&terminal).contains("panic"),
        "closed stdout reader rendered a panic; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        run.stdout
            .as_ref()
            .is_none_or(|captured| captured.bytes.is_empty()),
        "closed-reader case unexpectedly captured stdout"
    );
    println!(
        "closed-reader public route: parent_pid={parent_pid}, editor_pid={:?}, trace_pid={:?}, worker_dirs={worker_dirs:?}, helpers_gone=true, paths_removed=true, parent_live_termios_restored={parent_live_cleanup}, exit={status:?}, termios_restored_after_exit={restored_after_exit:?}, panic_text=false, stdout_reader=closed-before-spawn",
        editor.map(|(pid, _)| *pid),
        trace.map(|(pid, _)| *pid),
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
    let (child_snapshot, process_snapshot) = scoped_child_processes(parent_pid);
    std::fs::write(
        run.artifacts.path().join("children-before-play.ps.raw"),
        &process_snapshot.stdout,
    )
    .expect("preserve worker process snapshot");
    let workers = parse_process_rows(&process_snapshot, parent_pid);
    let editor = workers
        .iter()
        .find(|(_, command)| command.contains("--editor-worker"));
    let trace = workers
        .iter()
        .find(|(_, command)| command.contains("--trace-worker"));
    let worker_dirs = [
        editor.and_then(|(_, command)| worker_directory(command, "--editor-worker")),
        trace.and_then(|(_, command)| worker_directory(command, "--trace-worker")),
    ];
    let victim_pid = match kind {
        "editor" => editor.map(|(pid, _)| *pid),
        "trace" => trace.map(|(pid, _)| *pid),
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
    let mut last_child_snapshot = String::new();
    let witness_deadline = Instant::now() + Duration::from_secs(3);
    while setup.is_ok() && kill_result.is_ok() && Instant::now() < witness_deadline {
        let (_, snapshot) = scoped_child_processes(parent_pid);
        let child_rows = parse_process_rows(&snapshot, parent_pid);
        last_child_snapshot = String::from_utf8_lossy(&snapshot.stdout).into_owned();
        let helpers_gone = workers
            .iter()
            .all(|(pid, _)| !child_rows.iter().any(|(candidate, _)| candidate == pid));
        let paths_removed = worker_dirs
            .iter()
            .flatten()
            .all(|directory| !directory.exists());
        let parent_alive = run.guard.child.try_wait().ok().flatten().is_none();
        let termios = nix::sys::termios::tcgetattr(&run.master);
        let restored = termios
            .as_ref()
            .is_ok_and(|current| *current == run.baseline);
        if parent_alive && helpers_gone && paths_removed && restored {
            parent_live_cleanup = true;
            run.metadata.push_str(&format!(
                "parent_live_cleanup=true\nhelpers_gone=true\nworker_paths_removed=true\ntermios_restored_while_parent_alive=true\ntermios_observation={termios:?}\n"
            ));
            break;
        }
        if !parent_alive {
            break;
        }
        let _ = run.pump_for(Duration::from_millis(5));
    }
    run.metadata.push_str(&format!(
        "parent_live_cleanup={parent_live_cleanup}\nlast_direct_child_snapshot={last_child_snapshot:?}\n"
    ));
    run.finish_without_quit();
    let status = run.finished_status.clone();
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
        editor.map(|(pid, _)| *pid),
        trace.map(|(pid, _)| *pid),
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
fn worker_process_state(pid: u32) -> std::process::Output {
    Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "stat="])
        .output()
        .expect("read state for exact owned process PID")
}

#[cfg(unix)]
fn process_is_live(output: &std::process::Output) -> bool {
    let state = String::from_utf8_lossy(&output.stdout);
    state
        .trim()
        .chars()
        .next()
        .is_some_and(|state| !matches!(state, 'Z' | 'E' | 'X'))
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
    let (child_snapshot, process_snapshot) = scoped_child_processes(run.rack_pid);
    std::fs::write(
        run.artifacts
            .path()
            .join("rack-children-before-play.ps.raw"),
        &process_snapshot.stdout,
    )
    .expect("preserve actual rack child inventory");
    let workers = parse_process_rows(&process_snapshot, run.rack_pid);
    let editor = workers
        .iter()
        .find(|(_, command)| command.contains("--editor-worker"));
    let trace = workers
        .iter()
        .find(|(_, command)| command.contains("--trace-worker"));
    let worker_dirs = [
        editor.and_then(|(_, command)| worker_directory(command, "--editor-worker")),
        trace.and_then(|(_, command)| worker_directory(command, "--trace-worker")),
    ];
    let victim_pid = match kind {
        "editor" => editor.map(|(pid, _)| *pid),
        "trace" => trace.map(|(pid, _)| *pid),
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

    let mut rack_parent_live_cleanup = false;
    let mut last_snapshot = String::new();
    let witness_deadline = Instant::now() + Duration::from_secs(3);
    while setup.is_ok() && kill_result.is_ok() && Instant::now() < witness_deadline {
        let (_, snapshot) = scoped_child_processes(run.rack_pid);
        let children = parse_process_rows(&snapshot, run.rack_pid);
        last_snapshot = String::from_utf8_lossy(&snapshot.stdout).into_owned();
        let helpers_gone = workers
            .iter()
            .all(|(pid, _)| !children.iter().any(|(candidate, _)| candidate == pid));
        let paths_removed = worker_dirs
            .iter()
            .flatten()
            .all(|directory| !directory.exists());
        let state_before = worker_process_state(run.rack_pid);
        let rack_live_before = process_is_live(&state_before);
        let termios = nix::sys::termios::tcgetattr(&run.master);
        let restored = termios
            .as_ref()
            .is_ok_and(|current| *current == run.baseline);
        let state_after = worker_process_state(run.rack_pid);
        let rack_live_after = process_is_live(&state_after);
        if rack_live_before && rack_live_after && helpers_gone && paths_removed && restored {
            rack_parent_live_cleanup = true;
            run.metadata.push_str(&format!(
                "rack_parent_live_cleanup=true\nhelpers_gone=true\nworker_paths_removed=true\nrack_state_before={state_before:?}\nrack_state_after={state_after:?}\ntermios_restored_between_live_state_brackets=true\ntermios_observation={termios:?}\n"
            ));
            break;
        }
        let _ = run.pump_for(Duration::from_millis(5));
    }
    run.metadata.push_str(&format!(
        "rack_parent_live_cleanup={rack_parent_live_cleanup}\nlast_rack_child_snapshot={last_snapshot:?}\n"
    ));
    run.finish();
    let rack_exit = std::fs::read_to_string(run.metadata_path.with_extension("exit.raw"));
    let restored_after_exit = run.termios_restored;
    run.metadata.push_str(&format!(
        "rack_exit_after_host_wait={rack_exit:?}\ntermios_restored_after_host_wait={restored_after_exit:?}\n"
    ));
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
        rack_parent_live_cleanup,
        "rack did not reap workers/paths and restore terminal while rack remained live; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        rack_exit
            .as_ref()
            .is_ok_and(|receipt| receipt.lines().any(|line| line == "rack_code=1")),
        "rack did not exit 1; {}; {}",
        run.artifacts.path().display(),
        run.metadata
    );
    assert!(
        run.host_status.is_some_and(|status| status.success()),
        "Rust foreground host failed; {}; {}",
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
        "foreground-host public {kind} death: host/rack/editor/trace={}/{}/{:?}/{:?}, victim={victim_pid:?}, SID/PGID/TPGID={host_sid:?}/{rack_sid:?}/{foreground:?}, rack-live cleanup={rack_parent_live_cleanup}, rack exit=1, final Termios={restored_after_exit:?}",
        run.host_pid,
        run.rack_pid,
        editor.map(|(pid, _)| *pid),
        trace.map(|(pid, _)| *pid),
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
#[test]
#[ignore = "invoked as an owned foreground-session host by PTY integration cases"]
fn owned_pty_host_adapter() {
    let metadata_path =
        PathBuf::from(std::env::var_os("OXURACK_TEST_HOST_METADATA").expect("host metadata path"));
    let stdout_path = metadata_path.with_file_name("product-midi.stdout.raw");
    let patch = std::env::var_os("OXURACK_TEST_HOST_PATCH").expect("host Patch path");
    let host_pid = std::process::id();
    let host_sid = unsafe { nix::libc::getsid(0) };
    let host_pgid = unsafe { nix::libc::getpgrp() };
    let foreground = unsafe { nix::libc::tcgetpgrp(0) };
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    clear_inherited_test_hooks(&mut command);
    command
        .args([OsString::from("--patch"), patch])
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .env("OXURACK_RACK_LIVE_TEST_POST_REAP_MS", "150");
    let mut rack = command.spawn().expect("spawn rack under Rust PTY host");
    let rack_pid = rack.id();
    std::fs::write(
        &metadata_path,
        format!(
            "host_pid={host_pid}\nhost_sid={host_sid}\nhost_pgid={host_pgid}\nforeground_pgid={foreground}\nrack_pid={rack_pid}\nstdout_mode=drain-reader\n"
        ),
    )
    .expect("write rack PID before assertions");
    let stdout_path = stdout_path.clone();
    let stdout = rack.stdout.take().expect("rack MIDI stdout pipe");
    let stdout_reader = thread::spawn(move || read_bounded(stdout, stdout_path));
    let status = rack.wait().expect("wait for rack under PTY host");
    let reader_result = stdout_reader.join().ok();
    std::fs::write(
        metadata_path.with_extension("exit.raw"),
        format!(
            "rack_status={status:?}\nrack_code={:?}\nrack_success={}\nstdout_capture={reader_result:?}\n",
            status.code(),
            status.success(),
        ),
    )
    .expect("write rack exit and stdout receipt");
}

#[cfg(unix)]
struct HostedPtySession {
    artifacts: TempDir,
    master: OwnedFd,
    guard: ChildGuard,
    raw_path: PathBuf,
    input_path: PathBuf,
    captured: Vec<u8>,
    baseline: nix::sys::termios::Termios,
    host_pid: u32,
    rack_pid: u32,
    metadata_path: PathBuf,
    metadata: String,
    host_status: Option<ExitStatus>,
    termios_restored: Option<bool>,
}

#[cfg(unix)]
impl HostedPtySession {
    fn spawn(patch: &Path, label: &str) -> Self {
        use nix::pty::openpty;
        use nix::sys::termios::tcgetattr;
        use nix::unistd::Pid;
        use std::os::unix::process::CommandExt;

        let artifacts = TempDir::new();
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
        let child = command.spawn().expect("spawn Rust foreground-session host");
        let host_pid = child.id();
        let mut guard = ChildGuard {
            child,
            process_group: Some(host_pid as i32),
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
            if guard.child.try_wait().ok().flatten().is_some() {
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
            let _ = pty_capture_until(
                &pty.master,
                &mut guard,
                &mut captured,
                &raw_path,
                |_| false,
                Instant::now() + Duration::from_millis(10),
            );
        }
        let record = std::fs::read_to_string(&metadata_path).expect("read host PID record");
        let rack_pid = record
            .lines()
            .find_map(|line| line.strip_prefix("rack_pid=")?.parse::<u32>().ok())
            .expect("host metadata records rack PID");
        metadata.push_str(&record);
        Self {
            artifacts,
            master: pty.master,
            guard,
            raw_path,
            input_path,
            captured,
            baseline,
            host_pid,
            rack_pid,
            metadata_path,
            metadata,
            host_status: None,
            termios_restored: None,
        }
    }

    fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        record_pty_input(&self.input_path, bytes)
            .map_err(|error| format!("record hosted PTY input: {error}"))?;
        pty_write(&self.master, bytes)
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
        self.wait_for(empty_ready_prompt_is_current)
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

    fn finish(&mut self) {
        let exit_wait = self.wait_for(|_| false);
        let mut status = match &exit_wait {
            Ok(PtyWait::Exited(status)) => Some(status.clone()),
            Ok(PtyWait::Closed) | Ok(PtyWait::Predicate) | Err(_) => {
                self.guard.wait_until(Instant::now() + CLEANUP_LIMIT)
            }
        };
        let kind = if status.is_some() {
            "natural"
        } else {
            self.guard.signal_owned_group();
            status = self.guard.wait_until(Instant::now() + CLEANUP_LIMIT);
            "forced"
        };
        let after = nix::sys::termios::tcgetattr(&self.master);
        let restored = after.as_ref().ok().map(|termios| *termios == self.baseline);
        let rack_exit = std::fs::read_to_string(self.metadata_path.with_extension("exit.raw"));
        self.metadata.push_str(&format!(
            "host_exit_wait={exit_wait:?}\nhost_exit_kind={kind}\nhost_status={status:?}\nrack_exit_receipt={rack_exit:?}\nafter_termios={after:?}\ntermios_restored={restored:?}\n"
        ));
        std::fs::write(
            self.artifacts.path().join("host.process.txt"),
            &self.metadata,
        )
        .expect("record hosted PTY completion before assertions");
        self.host_status = status;
        self.termios_restored = restored;
    }

    fn cleanup(self) -> io::Result<()> {
        self.artifacts.cleanup()
    }
}
