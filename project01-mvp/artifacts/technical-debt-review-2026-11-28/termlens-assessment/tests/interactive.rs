use nix::{sys::signal::kill, unistd::Pid};
use std::{
    fs,
    path::Path,
    process::Command,
    time::{Duration, Instant},
};
use termlens::{Key, Terminal};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn process_table() -> Result<String> {
    let output = Command::new("/bin/ps")
        .args(["-A", "-o", "pid=,ppid=,pgid=,command="])
        .output()?;
    if !output.status.success() {
        return Err(format!("ps failed: {:?}", output).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn workers(table: &str, rack: u32) -> Vec<(u32, String)> {
    table
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let pid = fields.next()?.parse().ok()?;
            let ppid: u32 = fields.next()?.parse().ok()?;
            fields.next()?;
            let args = fields.collect::<Vec<_>>().join(" ");
            (ppid == rack && (args.contains("--editor-worker") || args.contains("--trace-worker")))
                .then_some((pid, args))
        })
        .collect()
}

fn absent(pid: u32) -> Result<bool> {
    match kill(Pid::from_raw(pid.try_into()?), None) {
        Ok(()) => Ok(false),
        Err(nix::errno::Errno::ESRCH) => Ok(true),
        Err(error) => Err(error.into()),
    }
}

fn midi_rows(bytes: &[u8]) -> Option<Vec<(u64, [u8; 3])>> {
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
            let values: Vec<_> = body
                .split(' ')
                .map(|word| {
                    (word.len() == 2)
                        .then(|| u8::from_str_radix(word, 16).ok())
                        .flatten()
                })
                .collect::<Option<_>>()?;
            let wire: [u8; 3] = values.try_into().ok()?;
            if !matches!(wire[0], 0x80..=0x9f | 0xb0..=0xbf) || wire[1] > 127 || wire[2] > 127 {
                return None;
            }
            Some((sample.parse().ok()?, wire))
        })
        .collect()
}

fn snapshot(t: &Terminal, root: &Path, name: &str) -> Result {
    fs::write(root.join(name), t.screen().full_text())?;
    Ok(())
}

#[test]
fn lfo_play_status_pause_quit_screen_midi_and_cleanup() -> Result {
    let started = Instant::now();
    let source = std::env::var("OXURACK_ASSESS_SOURCE")?;
    let root = tempfile::Builder::new()
        .prefix("case-")
        .tempdir_in(env!("CARGO_MANIFEST_DIR"))?
        .keep();
    eprintln!("ASSESSMENT_ARTIFACTS={}", root.display());
    let midi = root.join("midi.stdout");
    let diagnostics = root.join("diagnostics");
    let binary = Path::new(&source).join("target/debug/oxurack");
    let patch = Path::new(&source).join("crates/oxurack/resources/patches/turing-machine-lfo.ron");
    let mut t = Terminal::builder()
        .size(244, 62)
        .scrollback(200)
        .timeout(Duration::from_secs(6))
        .env_clear()
        .env("HOME", &root)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_DATA_HOME", root.join("data"))
        .env("PATH", "/usr/bin:/bin")
        .env("TERM", "xterm-256color")
        .args([
            midi.as_os_str(),
            binary.as_os_str(),
            "--patch".as_ref(),
            patch.as_os_str(),
            "--ui-diagnostics".as_ref(),
            diagnostics.as_os_str(),
        ])
        .spawn(env!("CARGO_BIN_EXE_termlens-assessment"))?;
    let rack = t.pid().ok_or("termlens did not report the child pid")?;
    let result = (|| -> Result {
        t.wait_until(|s| s.contains("[ready]>"))?;
        snapshot(&t, &root, "01-ready.screen")?;
        let before = process_table()?;
        fs::write(root.join("processes-before.txt"), &before)?;
        let owned = workers(&before, rack);
        assert_eq!(
            owned.len(),
            2,
            "expected actual editor and trace helpers: {owned:?}"
        );
        fs::write(
            root.join("owned-workers.json"),
            serde_json::to_vec_pretty(&owned)?,
        )?;
        let negative = t.wait_until_for(
            |s| s.contains("OXURACK_INTENTIONALLY_WRONG_SCREEN_82913"),
            Duration::from_millis(150),
        );
        fs::write(root.join("negative-screen.txt"), format!("{negative:?}"))?;
        assert!(
            matches!(negative, Err(termlens::Error::Timeout { .. })),
            "wrong screen must time out, not pass or fail for another reason: {negative:?}"
        );
        t.send_str("play")?;
        t.send(Key::Enter)?;
        t.wait_until(|s| s.contains("playing from sample"))?;
        snapshot(&t, &root, "02-playing.screen")?;
        // This is a sink-progress observation, not a final/whole-row or pipe-pressure claim.
        // termlens predicates are awakened by terminal changes, not file writes.
        let midi_deadline = Instant::now() + Duration::from_secs(6);
        while !fs::metadata(&midi).is_ok_and(|m| m.len() >= 64) {
            if Instant::now() >= midi_deadline {
                return Err("MIDI sink made no progress before its deadline".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::copy(&midi, root.join("midi-before-pause.stdout"))?;
        t.send_str("pause")?;
        t.send(Key::Enter)?;
        t.wait_until(|s| {
            s.full_text()
                .lines()
                .rev()
                .find_map(|line| {
                    line.strip_prefix("rack-live: paused at sample ")?
                        .parse::<u64>()
                        .ok()
                })
                .is_some_and(|sample| sample > 0)
        })?;
        snapshot(&t, &root, "03-paused.screen")?;
        t.send_str("status")?;
        t.send(Key::Enter)?;
        t.wait_until(|s| s.full_text().contains("running=false") && s.contains("[ready]>"))?;
        snapshot(&t, &root, "04-status.screen")?;
        t.send_str("quit")?;
        t.send(Key::Enter)?;
        let status = t.wait_exit()?;
        fs::write(root.join("exit-status.txt"), format!("{status:?}"))?;
        assert!(
            status.success(),
            "product exit was unsuccessful: {status:?}"
        );
        let bytes = fs::read(&midi)?;
        let rows = midi_rows(&bytes).ok_or("stdout was not strict nonempty complete MIDI")?;
        assert!(rows.windows(2).all(|p| p[0].0 <= p[1].0));
        assert_eq!(rows[rows.len() - 2].1, [0xb0, 0x7b, 0]);
        assert_eq!(rows[rows.len() - 1].1, [0xb0, 0x78, 0]);
        let mut wrong = bytes.clone();
        wrong.extend_from_slice(b"app diagnostic\n");
        assert!(
            midi_rows(&wrong).is_none(),
            "MIDI validator accepted diagnostic contamination"
        );
        let finite = Command::new(&binary)
            .args(["run", "--patch"])
            .arg(&patch)
            .args(["--samples", "2000"])
            .output()?;
        fs::write(root.join("finite-reference.stdout"), &finite.stdout)?;
        fs::write(root.join("finite-reference.stderr"), &finite.stderr)?;
        assert!(finite.status.success() && finite.stderr.is_empty());
        let reference = midi_rows(&finite.stdout).ok_or("invalid finite reference")?;
        assert!(rows.len() >= 2 && reference.len() >= 2);
        assert_eq!(
            &rows[..2],
            &reference[..2],
            "first note pair differs from the same seeded fixture"
        );
        let after = process_table()?;
        fs::write(root.join("processes-after.txt"), &after)?;
        let mut cleanup = format!("rack={rack}, absent={}\n", absent(rack)?);
        assert!(absent(rack)?, "rack PID still exists after wait_exit");
        for (pid, args) in &owned {
            let gone = absent(*pid)?;
            cleanup.push_str(&format!("worker={pid}, absent={gone}, argv={args}\n"));
            assert!(gone, "recorded worker {pid} survived natural quit");
            for flag in ["--editor-worker", "--trace-worker"] {
                if let Some((_, suffix)) = args.split_once(flag) {
                    let dir = suffix
                        .split_whitespace()
                        .next()
                        .ok_or("missing IPC directory")?;
                    let removed = !Path::new(dir).exists();
                    cleanup.push_str(&format!("ipc={dir}, removed={removed}\n"));
                    assert!(removed, "recorded IPC directory survived quit: {dir}");
                }
            }
        }
        fs::write(root.join("cleanup.txt"), cleanup)?;
        fs::write(
            root.join("summary.txt"),
            format!(
                "termlens=0.11.11\ngeometry=244x62\nrack_pid={rack}\nworker_count={}\nmidi_rows={}\nfirst_two_match_reference=true\nnegative_screen_timeout=true\nnegative_midi_rejected=true\nelapsed={:?}\n",
                owned.len(),
                rows.len(),
                started.elapsed()
            ),
        )?;
        Ok(())
    })();
    snapshot(&t, &root, "final.screen")?;
    fs::write(root.join("result.txt"), format!("{result:?}"))?;
    result
}
