use nix::{
    errno::Errno,
    sys::{
        signal::{Signal as OsSignal, kill},
        stat::Mode,
        termios::tcgetattr,
    },
    unistd::{Pid, getpgid, mkfifo},
};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::{
        fd::AsFd,
        unix::fs::{FileTypeExt, OpenOptionsExt},
    },
    path::Path,
    time::{Duration, Instant},
};
use termlens::{Key, Signal, Terminal};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn absent(pid: i32) -> Result<bool> {
    match kill(Pid::from_raw(pid), None) {
        Ok(()) => Ok(false),
        Err(Errno::ESRCH) => Ok(true),
        Err(error) => Err(error.into()),
    }
}

fn process_table() -> Result<String> {
    let output = assert_cmd::Command::new("/bin/ps")
        .args(["-A", "-o", "pid=,ppid=,pgid=,command="])
        .timeout(Duration::from_secs(2))
        .output()?;
    if !output.status.success() {
        return Err(format!("ps failed: {output:?}").into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn helpers(table: &str, parent: i32) -> Vec<(i32, String)> {
    table
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let pid = fields.next()?.parse().ok()?;
            let ppid: i32 = fields.next()?.parse().ok()?;
            fields.next()?;
            let args = fields.collect::<Vec<_>>().join(" ");
            (ppid == parent
                && (args.contains("--editor-worker") || args.contains("--trace-worker")))
            .then_some((pid, args))
        })
        .collect()
}

fn drain(reader: &mut File, into: &mut Vec<u8>) -> Result<bool> {
    let mut block = [0; 4096];
    loop {
        match reader.read(&mut block) {
            Ok(0) => return Ok(true),
            Ok(n) => {
                if into.len() + n > 1_048_576 {
                    return Err("MIDI pipe cap exceeded".into());
                }
                into.extend_from_slice(&block[..n]);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error.into()),
        }
    }
}

fn strict_rows(bytes: &[u8]) -> Option<Vec<(u64, [u8; 3])>> {
    if bytes.is_empty() || !bytes.ends_with(b"\n") {
        return None;
    }
    std::str::from_utf8(bytes)
        .ok()?
        .lines()
        .map(|line| {
            let (sample, body) = line.split_once('|')?;
            if sample.is_empty() || !sample.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let data: Vec<_> = body
                .split(' ')
                .map(|b| {
                    (b.len() == 2)
                        .then(|| u8::from_str_radix(b, 16).ok())
                        .flatten()
                })
                .collect::<Option<_>>()?;
            let data: [u8; 3] = data.try_into().ok()?;
            if !matches!(data[0], 0x80..=0x9f | 0xb0..=0xbf) || data[1] > 127 || data[2] > 127 {
                return None;
            }
            Some((sample.parse().ok()?, data))
        })
        .collect()
}

fn exercise(mode: &str) -> Result {
    let started = Instant::now();
    let source = std::env::var("OXURACK_ASSESS_SOURCE")?;
    let root = tempfile::Builder::new()
        .prefix(&format!("{mode}-"))
        .tempdir_in(env!("CARGO_MANIFEST_DIR"))?
        .keep();
    eprintln!("CASE={mode} ARTIFACTS={}", root.display());
    let fifo = root.join("midi.fifo");
    mkfifo(&fifo, Mode::S_IRUSR | Mode::S_IWUSR)?;
    assert!(fs::metadata(&fifo)?.file_type().is_fifo());
    let mut reader = OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NONBLOCK)
        .open(&fifo)?;
    let mut prefill = Vec::new();
    if mode == "held-pipe" {
        let mut writer = OpenOptions::new()
            .write(true)
            .custom_flags(nix::libc::O_NONBLOCK)
            .open(&fifo)?;
        let chunk = [b'P'; 4096];
        loop {
            match writer.write(&chunk) {
                Ok(0) => return Err("prefill write returned zero".into()),
                Ok(n) => {
                    prefill.extend_from_slice(&chunk[..n]);
                    if prefill.len() > 1_048_576 {
                        return Err("prefill cap".into());
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error.into()),
            }
        }
        assert!(!prefill.is_empty());
        fs::write(root.join("prefill.raw"), &prefill)?;
        // No extra writer is retained by the observer: final FIFO EOF remains meaningful.
    }
    let metadata = root.join("baseline.json");
    let binary = Path::new(&source).join("target/debug/oxurack");
    let patch = Path::new(&source).join("crates/oxurack/resources/patches/turing-machine-lfo.ron");
    let mut terminal = Some(
        Terminal::builder()
            .size(244, 62)
            .scrollback(200)
            .timeout(Duration::from_secs(7))
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &root)
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_DATA_HOME", root.join("data"))
            .args([
                metadata.as_os_str(),
                fifo.as_os_str(),
                binary.as_os_str(),
                "--patch".as_ref(),
                patch.as_os_str(),
            ])
            .spawn(env!("CARGO_BIN_EXE_termlens-assessment"))?,
    );
    let rack: i32 = terminal
        .as_ref()
        .unwrap()
        .pid()
        .ok_or("no product pid")?
        .try_into()?;
    let mut owned = Vec::new();
    let mut midi = Vec::new();
    let mut observations =
        serde_json::json!({"mode": mode, "rack":rack, "fifo":true, "prefill_bytes":prefill.len()});
    let result = (|| -> Result {
        let t = terminal.as_mut().unwrap();
        t.wait_until(|s| s.contains("[ready]>"))?;
        assert_eq!(t.screen().size(), (244, 62));
        let baseline: serde_json::Value = serde_json::from_slice(&fs::read(&metadata)?)?;
        assert_eq!(baseline["pid"].as_i64(), Some(i64::from(rack)));
        assert_eq!(baseline["sid"].as_i64(), Some(i64::from(rack)));
        assert_eq!(getpgid(Some(Pid::from_raw(rack)))?.as_raw(), rack);
        owned = helpers(&process_table()?, rack);
        assert_eq!(owned.len(), 2, "actual helper count: {owned:?}");
        fs::write(root.join("owned.json"), serde_json::to_vec_pretty(&owned)?)?;
        t.send_str("play")?;
        t.send(Key::Enter)?;
        t.wait_until(|s| s.contains("playing from sample"))?;
        fs::write(root.join("playing.screen"), t.screen().text())?;
        if mode != "held-pipe" {
            let deadline = Instant::now() + Duration::from_secs(5);
            while midi.len() < 64 {
                drain(&mut reader, &mut midi)?;
                if Instant::now() >= deadline {
                    return Err("independent pipe MIDI deadline".into());
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            fs::write(root.join("before-stop.stdout"), &midi)?;
        }
        if mode == "drop-live" {
            return Ok(());
        }
        if mode == "quit" {
            t.send_str("pause")?;
            t.send(Key::Enter)?;
            t.wait_until(|s| {
                s.full_text()
                    .lines()
                    .rev()
                    .find_map(|l| {
                        l.strip_prefix("rack-live: paused at sample ")?
                            .parse::<u64>()
                            .ok()
                    })
                    .is_some_and(|n| n > 0)
            })?;
            t.send_str("quit")?;
            t.send(Key::Enter)?;
        } else if mode == "sigint" {
            t.signal(Signal::Int)?;
        }
        let status = t.wait_exit()?;
        observations["exit"] = format!("{status:?}").into();
        if mode == "held-pipe" {
            assert_eq!(status.code(), Some(1));
        } else {
            assert!(status.success());
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if drain(&mut reader, &mut midi)? {
                observations["midi_eof"] = true.into();
                break;
            }
            if Instant::now() >= deadline {
                return Err("MIDI pipe not EOF after product exit".into());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        fs::write(root.join("midi.stdout"), &midi)?;
        if mode == "held-pipe" {
            assert_eq!(
                midi, prefill,
                "held MIDI stream changed before its post-exit drain"
            );
        } else {
            let rows = strict_rows(&midi).ok_or("MIDI stream not strict/newline-complete")?;
            assert!(rows.windows(2).all(|p| p[0].0 <= p[1].0));
            assert_eq!(rows[0], (376, [0x90, 0x43, 0x41]));
            assert_eq!(rows[1], (501, [0x80, 0x43, 0]));
            assert_eq!(rows[rows.len() - 2].1, [0xb0, 0x7b, 0]);
            assert_eq!(rows[rows.len() - 1].1, [0xb0, 0x78, 0]);
            observations["midi_rows"] = rows.len().into();
        }
        let tty = baseline["tty"]
            .as_str()
            .ok_or("baseline tty path missing")?;
        let slave = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(nix::libc::O_NOCTTY)
            .open(tty)?;
        let restored = format!("{:?}", tcgetattr(slave.as_fd())?);
        fs::write(root.join("restored-termios.txt"), &restored)?;
        observations["termios_equal"] =
            (baseline["termios"].as_str() == Some(restored.as_str())).into();
        assert_eq!(baseline["termios"].as_str(), Some(restored.as_str()));
        drop(slave);
        let eof = t.wait_until_for(|_| false, Duration::from_millis(750));
        observations["terminal_eof"] = matches!(eof, Err(termlens::Error::Eof { .. })).into();
        fs::write(root.join("terminal-eof.txt"), format!("{eof:?}"))?;
        assert!(matches!(eof, Err(termlens::Error::Eof { .. })));
        Ok(())
    })();
    if let Some(t) = terminal.as_ref() {
        fs::write(root.join("final.screen"), t.screen().text())?;
    }
    let drop_start = Instant::now();
    drop(terminal.take());
    observations["drop_ms"] = drop_start
        .elapsed()
        .as_millis()
        .try_into()
        .map(serde_json::Value::from)?;
    let deadline = Instant::now() + Duration::from_secs(3);
    while !absent(rack)? || owned.iter().any(|(pid, _)| !absent(*pid).unwrap_or(false)) {
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    observations["rack_absent"] = absent(rack)?.into();
    observations["group_absent"] = absent(-rack)?.into();
    let mut helpers_gone = true;
    let mut paths_gone = true;
    for (pid, args) in &owned {
        let gone = absent(*pid)?;
        observations[format!("pid_{pid}_absent")] = gone.into();
        helpers_gone &= gone;
        for flag in ["--editor-worker", "--trace-worker"] {
            if let Some((_, suffix)) = args.split_once(flag) {
                let path = suffix
                    .split_whitespace()
                    .next()
                    .ok_or("missing helper IPC path")?;
                let removed = !Path::new(path).try_exists()?;
                observations[path] = removed.into();
                paths_gone &= removed;
                // Only remove our recorded case's leftover directory after PID absence.
                if gone && !removed {
                    fs::remove_dir_all(path)?;
                    observations[format!("manual_remove:{path}")] = true.into();
                }
            }
        }
        if !gone {
            let _ = kill(Pid::from_raw(*pid), OsSignal::SIGKILL);
        }
    }
    observations["helpers_absent"] = helpers_gone.into();
    observations["ipc_paths_naturally_absent"] = paths_gone.into();
    observations["elapsed_ms"] = started
        .elapsed()
        .as_millis()
        .try_into()
        .map(serde_json::Value::from)?;
    observations["result"] = format!("{result:?}").into();
    fs::write(
        root.join("observations.json"),
        serde_json::to_vec_pretty(&observations)?,
    )?;
    assert!(
        observations["rack_absent"] == true && helpers_gone && observations["group_absent"] == true,
        "owned process cleanup failed: {observations}"
    );
    if mode != "drop-live" {
        assert!(paths_gone, "natural IPC cleanup failed: {observations}");
    }
    result
}

#[test]
fn independent_midi_pipe_and_natural_quit() -> Result {
    exercise("quit")
}
#[test]
fn independent_midi_pipe_and_parent_sigint() -> Result {
    exercise("sigint")
}
#[test]
fn library_drop_while_product_is_playing() -> Result {
    exercise("drop-live")
}
#[test]
fn held_full_midi_pipe_preserves_failure_and_cleanup() -> Result {
    exercise("held-pipe")
}
