use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
#[cfg(unix)]
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const OUTPUT_LIMIT: u64 = 1_048_576;
const PROCESS_LIMIT: Duration = Duration::from_secs(20);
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
    fn terminate_owned_group(&mut self) {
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
        let _ = self.child.wait();
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            self.terminate_owned_group();
        }
    }
}

struct Output {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn read_bounded(mut reader: impl Read) -> (Vec<u8>, bool) {
    let mut bytes = Vec::new();
    let result = reader
        .by_ref()
        .take(OUTPUT_LIMIT + 1)
        .read_to_end(&mut bytes);
    result.expect("capture child output");
    let exceeded = bytes.len() as u64 > OUTPUT_LIMIT;
    (bytes, exceeded)
}

fn run(args: &[OsString], input: &[u8]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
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
    let mut stdin = guard.child.stdin.take().expect("child stdin");
    stdin.write_all(input).expect("write child input");
    drop(stdin);

    let stdout_reader = guard.child.stdout.take().expect("child stdout");
    let stderr_reader = guard.child.stderr.take().expect("child stderr");
    let (stdout_tx, stdout_rx) = std::sync::mpsc::sync_channel(1);
    let (stderr_tx, stderr_rx) = std::sync::mpsc::sync_channel(1);
    let stdout_thread = thread::spawn(move || {
        let _ = stdout_tx.send(read_bounded(stdout_reader));
    });
    let stderr_thread = thread::spawn(move || {
        let _ = stderr_tx.send(read_bounded(stderr_reader));
    });

    let deadline = Instant::now() + PROCESS_LIMIT;
    let status = loop {
        if let Some(status) = guard.child.try_wait().expect("poll child") {
            break status;
        }
        if Instant::now() >= deadline {
            guard.terminate_owned_group();
            let status = guard.child.wait().expect("reap timed-out child");
            let stdout = stdout_rx
                .recv_timeout(Duration::from_secs(2))
                .unwrap_or_else(|error| panic!("stdout still open after owned-group cleanup: {error}"));
            let stderr = stderr_rx
                .recv_timeout(Duration::from_secs(2))
                .unwrap_or_else(|error| panic!("stderr still open after owned-group cleanup: {error}"));
            let _ = stdout_thread.join();
            let _ = stderr_thread.join();
            panic!(
                "oxurack exceeded {PROCESS_LIMIT:?}; status={status}; stdout={:?}; stderr={:?}",
                stdout.0, stderr.0
            );
        }
        thread::sleep(Duration::from_millis(5));
    };
    let (stdout, stdout_overflow) = stdout_rx
        .recv_timeout(Duration::from_secs(2))
        .unwrap_or_else(|error| {
            guard.terminate_owned_group();
            panic!("stdout remained open after child exit: {error}")
        });
    let (stderr, stderr_overflow) = stderr_rx
        .recv_timeout(Duration::from_secs(2))
        .unwrap_or_else(|error| {
            guard.terminate_owned_group();
            panic!("stderr remained open after child exit: {error}")
        });
    let _ = stdout_thread.join();
    let _ = stderr_thread.join();
    assert!(!stdout_overflow, "stdout exceeded the {OUTPUT_LIMIT} byte cap");
    assert!(!stderr_overflow, "stderr exceeded the {OUTPUT_LIMIT} byte cap");
    Output {
        status,
        stdout,
        stderr,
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

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        Self(temp_dir())
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("remove owned test directory");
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
    assert!(output.status.success(), "{:?}", output.stderr);
    assert!(output.stdout.is_empty(), "app diagnostics leaked to stdout");
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 diagnostics");
    assert!(stderr.contains("patch=<unloaded> sample=0 running=false"));
    assert!(stderr.contains("play rejected; no patch is loaded"));
    assert!(stderr.contains("get failed: no patch loaded"));
    assert!(stderr.contains("set failed: no patch loaded"));
    assert!(stderr.contains("save failed: no patch loaded"));
    assert!(stderr.contains("restart failed: no patch loaded"));
    assert!(stderr.contains("load failed:"));
    assert_eq!(stderr.matches("patch=<unloaded>").count(), 2);
    assert!(!temp.path().join("save.ron").exists());
}

#[test]
fn inactive_controller_config_is_accepted_empty_and_input_selection_is_rejected_early() {
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/rack-live-controller.ron");
    let config_arg = OsString::from(config.as_os_str());
    let no_input = run(
        &[OsString::from("--config"), config_arg.clone()],
        b"status\nquit\n",
    );
    assert!(no_input.status.success(), "{:?}", no_input.stderr);
    assert!(String::from_utf8(no_input.stderr)
        .expect("UTF-8 diagnostics")
        .contains("patch=<unloaded> sample=0 running=false"));

    let selected = run(
        &[
            OsString::from("--config"),
            config_arg,
            OsString::from("--controller-input-index"),
            OsString::from("0"),
        ],
        b"",
    );
    assert!(!selected.status.success());
    assert!(String::from_utf8(selected.stderr)
        .expect("UTF-8 diagnostics")
        .contains("explicit controller input requires --patch"));
}

#[test]
fn patch_preload_and_empty_start_load_share_the_lifecycle() {
    let temp = TempDir::new();
    let patch = resource("turing-machine-lfo.ron");
    let save = temp.path().join("saved.ron");
    let input = format!(
        "load {}\nstatus\nset lfo_main frequency_hz 1\nplay\npause\nsave {}\nunload\nstatus\nload {}\nstatus\nquit\n",
        patch.display(),
        save.display(),
        patch.display()
    );
    let loaded = run(
        &[
            OsString::from("--patch"),
            OsString::from(patch.as_os_str()),
        ],
        b"status\nquit\n",
    );
    assert!(loaded.status.success(), "{:?}", loaded.stderr);
    assert!(String::from_utf8(loaded.stderr)
        .expect("UTF-8 diagnostics")
        .contains("origin=Some(File("));

    let empty_started = run(&[], input.as_bytes());
    assert!(empty_started.status.success(), "{:?}", empty_started.stderr);
    let stderr = String::from_utf8(empty_started.stderr).expect("UTF-8 diagnostics");
    assert!(stderr.contains("loaded "));
    assert!(stderr.contains("playing from sample 0"));
    assert!(stderr.contains("unloaded"));
    assert!(stderr.contains("patch=<unloaded> sample=0 running=false"));
    assert!(stderr.contains("origin=Some(File("));
    assert!(save.is_file(), "save command did not create the requested patch");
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
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(output.stdout, SEEDED_MIDI.as_bytes());
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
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
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(output.stdout, SEEDED_MIDI.as_bytes());
    assert_eq!(
        std::fs::read(&csv_path).expect("Scope CSV output"),
        expected.as_bytes()
    );
    assert!(String::from_utf8(output.stderr)
        .expect("UTF-8 diagnostics")
        .contains("Scope capacity=100000 retained=15 overwritten=0"));
}

#[cfg(unix)]
fn pty_capture_until(
    master: &OwnedFd,
    child: &mut ChildGuard,
    output: &mut Vec<u8>,
    needle: Option<&[u8]>,
    timeout: Duration,
) -> Option<ExitStatus> {
    use nix::errno::Errno;
    use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
    use nix::unistd::read;

    let deadline = Instant::now() + timeout;
    loop {
        if needle.is_some_and(|needle| output.windows(needle.len()).any(|window| window == needle)) {
            return None;
        }
        if let Some(status) = child.child.try_wait().expect("poll PTY child") {
            return Some(status);
        }
        assert!(Instant::now() < deadline, "PTY deadline expired; captured={output:?}");
        let mut descriptors = [PollFd::new(master.as_fd(), PollFlags::POLLIN)];
        let _ = poll(&mut descriptors, PollTimeout::from(20u16)).expect("poll PTY master");
        if descriptors[0]
            .revents()
            .is_some_and(|events| events.intersects(PollFlags::POLLIN | PollFlags::POLLHUP))
        {
            let mut bytes = [0u8; 4096];
            match read(master, &mut bytes) {
                Ok(0) => return child.child.try_wait().expect("poll closed PTY child"),
                Ok(count) => {
                    output.extend_from_slice(&bytes[..count]);
                    assert!(output.len() <= OUTPUT_LIMIT as usize, "PTY output cap exceeded");
                }
                Err(Errno::EIO) => return child.child.try_wait().expect("poll PTY EIO child"),
                Err(Errno::EINTR) | Err(Errno::EAGAIN) => {}
                Err(error) => panic!("read PTY master: {error}"),
            }
        }
    }
}

#[cfg(unix)]
fn pty_write(master: &OwnedFd, bytes: &[u8]) {
    let mut written = 0;
    while written < bytes.len() {
        match nix::unistd::write(master, &bytes[written..]) {
            Ok(0) => panic!("PTY master write returned zero"),
            Ok(count) => written += count,
            Err(nix::errno::Errno::EINTR) => {}
            Err(error) => panic!("write PTY master: {error}"),
        }
    }
}

#[cfg(unix)]
#[test]
fn empty_real_tty_session_restores_complete_termios_after_natural_exit() {
    use nix::pty::openpty;
    use nix::sys::termios::tcgetattr;
    use nix::unistd::Pid;
    use std::os::unix::process::CommandExt;

    let pty = openpty(None, None).expect("open PTY");
    let baseline = format!("{:?}", tcgetattr(&pty.slave).expect("read initial termios"));
    let slave_fd = pty.slave.as_raw_fd();
    let mut command = Command::new(env!("CARGO_BIN_EXE_oxurack"));
    command
        .stdin(Stdio::from(pty.slave.try_clone().expect("clone slave stdin")))
        .stdout(Stdio::from(pty.slave.try_clone().expect("clone slave stdout")))
        .stderr(Stdio::from(pty.slave.try_clone().expect("clone slave stderr")));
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
    let session = nix::unistd::getsid(Some(Pid::from_raw(pid))).expect("read child session");
    let process_group = nix::unistd::getpgid(Some(Pid::from_raw(pid))).expect("read child group");
    assert_eq!(session.as_raw(), pid);
    assert_eq!(process_group.as_raw(), pid);
    let mut captured = Vec::new();
    assert!(pty_capture_until(
        &pty.master,
        &mut guard,
        &mut captured,
        Some(b"> "),
        Duration::from_secs(10),
    )
    .is_none());
    pty_write(&pty.master, b"status\r");
    let early_exit = pty_capture_until(
        &pty.master,
        &mut guard,
        &mut captured,
        Some(b"patch=<unloaded> sample=0 running=false"),
        Duration::from_secs(10),
    );
    assert!(early_exit.is_none(), "TTY session exited before status: {early_exit:?}");
    pty_write(&pty.master, b"quit\r");
    let status = loop {
        if let Some(status) = pty_capture_until(
            &pty.master,
            &mut guard,
            &mut captured,
            None,
            Duration::from_secs(10),
        ) {
            break status;
        }
    };
    assert!(status.success(), "TTY exit={status}; captured={captured:?}");
    let after = format!("{:?}", tcgetattr(&pty.slave).expect("read restored termios"));
    assert_eq!(after, baseline, "complete PTY termios state was not restored");
    assert!(captured.windows(b"patch=<unloaded>".len()).any(|window| window == b"patch=<unloaded>"));
}
