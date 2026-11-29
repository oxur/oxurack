//! Ordinary interactive UI behavior through termlens; process/transport proofs stay in app_cli.rs.

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use assert_fs::TempDir;
use assert_fs::prelude::*;
use termlens::{Key, Terminal};

use super::{finish_fixture, fixture};

const REDIRECT_STDOUT: &str = "set -C; midi=$1; shift; exec \"$@\" >\"$midi\"";
const STATUS: &str = "patch=<unloaded> sample=0 running=false";

fn spawn_terminal(fixture: &TempDir, midi: &Path, args: &[OsString]) -> Terminal {
    for directory in ["home", "xdg/config", "xdg/data", "xdg/cache"] {
        fixture.child(directory).create_dir_all().unwrap();
    }

    let binary = OsString::from(env!("CARGO_BIN_EXE_oxurack"));
    let mut product_args = vec![binary.clone()];
    product_args.extend_from_slice(args);
    let mut command_args = vec![
        OsString::from("-c"),
        OsString::from(REDIRECT_STDOUT),
        OsString::from("oxurack-ui"),
        midi.as_os_str().to_owned(),
        binary,
    ];
    command_args.extend_from_slice(args);

    let terminal = Terminal::builder()
        .size(244, 100)
        .timeout(Duration::from_secs(8))
        .env_clear()
        .env("HOME", fixture.path().join("home"))
        .env("XDG_CONFIG_HOME", fixture.path().join("xdg/config"))
        .env("XDG_DATA_HOME", fixture.path().join("xdg/data"))
        .env("XDG_CACHE_HOME", fixture.path().join("xdg/cache"))
        .env("TERM", "xterm-256color")
        .env("PATH", "/usr/bin:/bin")
        .env("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE", "300")
        .args(command_args)
        .spawn("/bin/sh")
        .expect("spawn oxurack through the fixed stdout redirection");
    let terminal_pid = terminal
        .pid()
        .expect("terminal PID for constructor diagnostic");
    eprintln!(
        "UI terminal pid={terminal_pid} product_args={product_args:?} stdout={}",
        midi.display()
    );
    terminal
}

fn current_row(screen: &termlens::Screen) -> String {
    screen.row_text(screen.cursor().0)
}

fn empty_ready(screen: &termlens::Screen) -> bool {
    empty_ready_text(&current_row(screen))
}

fn selected_row_matches(row: &str, candidate: &str) -> bool {
    let Some(selected) = row.trim_start().strip_prefix('>') else {
        return false;
    };
    selected
        .trim_start()
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .find(|token| !token.is_empty())
        .is_some_and(|token| token == candidate)
}

fn selected_candidate(screen: &termlens::Screen, candidate: &str) -> bool {
    screen
        .text()
        .lines()
        .any(|row| selected_row_matches(row, candidate))
}

fn current_draft_is(screen: &termlens::Screen, draft: &str) -> bool {
    current_draft_text_is(&current_row(screen), &screen.text(), draft)
}

fn current_grid_text_has_input(grid: &str, draft: &str) -> bool {
    grid.lines()
        .any(|row| row.trim_end() == format!("| {draft}"))
}

fn current_draft_text_is(cursor_row: &str, grid: &str, draft: &str) -> bool {
    cursor_row.trim_end() == format!("[ready]> {draft}") || current_grid_text_has_input(grid, draft)
}

fn accept_candidate(terminal: &mut Terminal, candidate: &str, edited_line: &str) {
    let before_tab = terminal.screen().text();
    terminal.send(Key::Tab).expect("request completion menu");
    terminal
        .wait_until_for(
            |screen| screen.text() != before_tab && selected_candidate(screen, candidate),
            Duration::from_secs(2),
        )
        .unwrap_or_else(|error| panic!("candidate {candidate:?} was not painted: {error}"));
    terminal.send(Key::Enter).expect("accept painted candidate");
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, edited_line),
            Duration::from_secs(2),
        )
        .unwrap_or_else(|error| panic!("candidate acceptance did not edit line: {error}"));
}

fn status_count(screen: &termlens::Screen) -> usize {
    screen.full_text().matches(STATUS).count()
}

fn response_count(screen: &termlens::Screen, response: &str) -> usize {
    screen.full_text().matches(response).count()
}

fn submit_and_wait(terminal: &mut Terminal, command: &str, response: &str, timeout: Duration) {
    terminal.send_str(command).expect("type submitted command");
    terminal
        .wait_until_for(|screen| current_draft_is(screen, command), timeout)
        .unwrap_or_else(|error| panic!("editable command {command:?} not observed: {error}"));
    submit_current_and_wait(terminal, command, response, timeout);
}

fn submit_current_and_wait(
    terminal: &mut Terminal,
    command: &str,
    response: &str,
    timeout: Duration,
) {
    terminal
        .wait_until_for(|screen| current_draft_is(screen, command), timeout)
        .unwrap_or_else(|error| {
            panic!("submitted command is not the current editable line {command:?}: {error}")
        });
    let before = response_count(&terminal.screen(), response);
    terminal.send(Key::Enter).expect("submit editable command");
    terminal
        .wait_until_for(
            |screen| response_count(screen, response) > before && empty_ready(screen),
            timeout,
        )
        .unwrap_or_else(|error| {
            panic!("new response {response:?} for {command:?} not observed: {error}")
        });
}

#[test]
fn literal_screen_and_process_decoder_controls() {
    assert!(empty_ready_text("[ready]>   "));
    assert!(!empty_ready_text("[ready]> status"));
    assert!(selected_row_matches("> 1) first", "1"));
    assert!(!selected_row_matches("> 10) tenth", "1"));
    assert!(!selected_row_matches("> 20) twentieth", "2"));
    let reference_token_matches = selected_row_matches(">10) reference 1", "1");
    let description_token_matches = selected_row_matches(">OTHER) STATUS", "STATUS");
    assert!(
        !reference_token_matches && !description_token_matches,
        "selected row matched noncandidate reference={reference_token_matches} description={description_token_matches}"
    );
    assert!(!selected_row_matches("[ready]> note history 1", "1"));
    let menu_snapshot = "| sta\n>STATUS) }\n";
    assert!(current_draft_text_is(">STATUS) }", menu_snapshot, "sta"));
    assert!(selected_row_matches(">STATUS) }", "STATUS"));
    assert!(!current_draft_text_is(
        ">STATUS) }",
        "| start\n>STATUS) }\n",
        "sta"
    ));
    assert!(!current_draft_text_is(
        ">STATUS) }",
        "[ready]> sta\n>STATUS) }\n",
        "sta"
    ));
    assert!(!current_draft_text_is(
        ">STATUS) }",
        "[ready]> note history 1\n",
        "sta"
    ));
    assert!(current_draft_text_is("[ready]> get lfo", "", "get lfo"));
    assert!(current_draft_text_is("| get lfo", "| get lfo\n", "get lfo"));
    assert!(!current_draft_text_is(
        "[ready]> get lfo",
        "| get lfo\n",
        "remove"
    ));
    assert_eq!(decode_pgrep_rows(b"41\n42\n").unwrap(), vec![41, 42]);
    assert!(decode_pgrep_rows(b"41\n41\n").is_err());
    assert!(decode_pgrep_rows(b"41\ninvalid\n").is_err());
    assert!(
        decode_process_rows(
            b"41 7 editor --editor-worker\n42 7 trace --trace-worker\n",
            &[41, 42],
            7
        )
        .is_ok()
    );
    assert!(
        decode_process_rows(
            b"41 8 editor --editor-worker\n42 7 trace --trace-worker\n",
            &[41, 42],
            7
        )
        .is_err()
    );
    assert!(
        decode_process_rows(
            b"41 7 editor --editor-worker\n41 7 trace --trace-worker\n",
            &[41, 42],
            7
        )
        .is_err()
    );
}

fn empty_ready_text(row: &str) -> bool {
    row.trim_end() == "[ready]>"
}

fn decode_pgrep_rows(bytes: &[u8]) -> Result<Vec<u32>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut pids = Vec::new();
    for line in text.lines() {
        let pid = line
            .trim()
            .parse::<u32>()
            .map_err(|error| error.to_string())?;
        if pid == 0 || i32::try_from(pid).is_err() || pids.contains(&pid) {
            return Err(format!("invalid or duplicate PID {pid}"));
        }
        pids.push(pid);
    }
    if pids.is_empty() {
        return Err("empty pgrep PID set".into());
    }
    Ok(pids)
}

fn decode_process_rows(
    bytes: &[u8],
    expected_pids: &[u32],
    parent: u32,
) -> Result<Vec<String>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    let mut editor = 0;
    let mut trace = 0;
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let pid = fields
            .next()
            .ok_or("missing PID")?
            .parse::<u32>()
            .map_err(|e| e.to_string())?;
        let ppid = fields
            .next()
            .ok_or("missing PPID")?
            .parse::<u32>()
            .map_err(|e| e.to_string())?;
        let command = fields.collect::<Vec<_>>().join(" ");
        if !expected_pids.contains(&pid)
            || ppid != parent
            || rows
                .iter()
                .any(|row: &String| row.starts_with(&format!("{pid} ")))
        {
            return Err(format!("unexpected or duplicate ps identity {pid}/{ppid}"));
        }
        if command
            .split_whitespace()
            .any(|arg| arg == "--editor-worker")
        {
            editor += 1;
        }
        if command
            .split_whitespace()
            .any(|arg| arg == "--trace-worker")
        {
            trace += 1;
        }
        rows.push(format!("{pid} {ppid} {command}"));
    }
    let mut actual = rows
        .iter()
        .filter_map(|row| row.split_whitespace().next()?.parse::<u32>().ok())
        .collect::<Vec<_>>();
    actual.sort_unstable();
    let mut expected = expected_pids.to_vec();
    expected.sort_unstable();
    if actual != expected || editor != 1 || trace != 1 {
        return Err(format!(
            "PID set or helper roles differ: {actual:?}, editor={editor}, trace={trace}"
        ));
    }
    Ok(rows)
}

#[test]
fn file_backed_history_capacity_reopen_edit_pipe_exclusion_and_open_error() {
    let fixture = fixture();
    let history = fixture.path().join("editor-history.txt");
    let config = fixture.path().join("history.ron");
    std::fs::write(&config, super::super::user_config_with_history(&history, 3)).unwrap();
    let args = [OsString::from("--config"), config.as_os_str().to_owned()];
    let first_midi = fixture.path().join("history-first-midi.trace");

    let mut first = spawn_terminal(&fixture, &first_midi, &args);
    first
        .wait_until(empty_ready)
        .expect("initial history prompt");
    submit_and_wait(
        &mut first,
        "help",
        "controller status",
        Duration::from_secs(2),
    );
    submit_and_wait(&mut first, "status", STATUS, Duration::from_secs(2));
    submit_and_wait(
        &mut first,
        "scope status",
        "scope mode=off",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut first,
        "controller status",
        "controller disabled epoch=1",
        Duration::from_secs(2),
    );
    first.send(Key::Ctrl('d')).unwrap();
    assert!(
        first
            .wait_exit_for(Duration::from_secs(8))
            .unwrap()
            .success()
    );
    assert!(matches!(
        first.wait_until(|_| false),
        Err(termlens::Error::Eof { .. })
    ));
    assert!(std::fs::read_to_string(&first_midi).unwrap().is_empty());
    assert_eq!(
        std::fs::read_to_string(&history)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        ["status", "scope status", "controller status"]
    );

    let second_midi = fixture.path().join("history-second-midi.trace");
    let mut second = spawn_terminal(&fixture, &second_midi, &args);
    second
        .wait_until(empty_ready)
        .expect("reopened history prompt");
    second.send(Key::Up).unwrap();
    second
        .wait_until_for(
            |screen| current_draft_is(screen, "controller status"),
            Duration::from_secs(2),
        )
        .expect("recall most recent command in reopened session");
    second.send(Key::Ctrl('a')).unwrap();
    second.send(Key::Ctrl('k')).unwrap();
    second.send_str("status").unwrap();
    second
        .wait_until_for(
            |screen| current_draft_is(screen, "status"),
            Duration::from_secs(2),
        )
        .expect("replace recalled command in current buffer");
    let before_status = status_count(&second.screen());
    second.send(Key::Enter).unwrap();
    second
        .wait_until_for(
            |screen| status_count(screen) > before_status && empty_ready(screen),
            Duration::from_secs(2),
        )
        .expect("execute edited recalled command");
    second.send(Key::Ctrl('d')).unwrap();
    assert!(
        second
            .wait_exit_for(Duration::from_secs(8))
            .unwrap()
            .success()
    );
    assert!(matches!(
        second.wait_until(|_| false),
        Err(termlens::Error::Eof { .. })
    ));
    assert!(
        std::fs::read(&second_midi)
            .expect("read reopened history stdout after exit")
            .is_empty()
    );

    let pipe_history = fixture.path().join("pipe-history.txt");
    let pipe_config = fixture.path().join("pipe-history.ron");
    std::fs::write(
        &pipe_config,
        super::super::user_config_with_history(&pipe_history, 3),
    )
    .unwrap();
    super::app_command(&fixture)
        .arg("--config")
        .arg(&pipe_config)
        .write_stdin("status\nquit\n")
        .assert()
        .success()
        .stdout(predicates::str::is_empty());
    assert!(!pipe_history.exists(), "pipe mode wrote editor history");

    let blocked_history = fixture.path().join("blocked-history");
    std::fs::create_dir(&blocked_history).unwrap();
    let marker = blocked_history.join("preserved");
    std::fs::write(&marker, b"keep").unwrap();
    let open_config = fixture.path().join("history-open.ron");
    std::fs::write(
        &open_config,
        super::super::user_config_with_history(&blocked_history, 3),
    )
    .unwrap();
    let open_args = [
        OsString::from("--config"),
        open_config.as_os_str().to_owned(),
    ];
    let open_midi = fixture.path().join("history-open-midi.trace");
    let mut opening = spawn_terminal(&fixture, &open_midi, &open_args);
    opening
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("persistent editor history open failed")
            },
            Duration::from_secs(3),
        )
        .expect("history open diagnostic");
    let open_status = opening.wait_exit_for(Duration::from_secs(8)).unwrap();
    assert!(
        !open_status.success(),
        "history open error exited successfully"
    );
    assert!(
        matches!(
            opening.wait_until(|_| false),
            Err(termlens::Error::Eof { .. })
        ),
        "history-open process exit did not surface the expected termlens EOF"
    );
    assert!(
        opening
            .screen()
            .full_text()
            .contains(&blocked_history.display().to_string())
    );
    assert_eq!(std::fs::read(&marker).unwrap(), b"keep");
    finish_fixture(fixture);
}

#[test]
fn completion_history_and_edited_line_execute_commands() {
    let fixture = fixture();
    let midi = fixture.path().join("midi.trace");
    let mut terminal = spawn_terminal(&fixture, &midi, &[]);

    terminal
        .wait_until_for(empty_ready, Duration::from_secs(8))
        .expect("reach the initial ready prompt");
    terminal.send_str("stat").expect("type completion prefix");
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "stat"),
            Duration::from_secs(2),
        )
        .expect("show the current completion prefix");
    terminal.send(Key::Tab).expect("request command completion");
    terminal
        .wait_until_for(
            |screen| screen.text().contains("STATUS"),
            Duration::from_secs(2),
        )
        .expect("paint STATUS completion candidate");
    terminal.send(Key::Enter).expect("accept the candidate");
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "status"),
            Duration::from_secs(2),
        )
        .expect("return to the editable status line after accepting completion");
    assert_eq!(
        status_count(&terminal.screen()),
        0,
        "acceptance submitted status"
    );

    let before_first = status_count(&terminal.screen());
    terminal
        .send(Key::Enter)
        .expect("submit completed status command");
    terminal
        .wait_until_for(
            |screen| status_count(screen) > before_first && empty_ready(screen),
            Duration::from_secs(2),
        )
        .expect("observe first status response and ready prompt");

    terminal.send(Key::Up).expect("recall status from history");
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "status"),
            Duration::from_secs(2),
        )
        .expect("observe history recall in the current buffer");
    submit_current_and_wait(&mut terminal, "status", STATUS, Duration::from_secs(2));

    terminal
        .send_str("statx")
        .expect("type edited status command");
    terminal.send(Key::Backspace).expect("remove trailing x");
    terminal.send_str("us").expect("finish edited command");
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "status"),
            Duration::from_secs(2),
        )
        .expect("observe edited line in current buffer");
    submit_current_and_wait(&mut terminal, "status", STATUS, Duration::from_secs(2));

    terminal.send_str("quit").expect("type quit");
    terminal.send(Key::Enter).expect("submit quit");
    assert!(
        terminal
            .wait_exit_for(Duration::from_secs(8))
            .expect("wait for natural editor exit")
            .success()
    );
    assert!(matches!(
        terminal.wait_until(|_| false),
        Err(termlens::Error::Eof { .. })
    ));
    let midi_contents = std::fs::read_to_string(&midi).expect("read isolated MIDI trace");
    assert!(
        midi_contents.is_empty(),
        "unloaded status emitted MIDI output"
    );

    finish_fixture(fixture);
}

#[test]
fn completion_editing_freshness_watch_and_save_reload() {
    let fixture = fixture();
    let patch =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/patches/turing-machine-lfo.ron");
    let args = [OsString::from("--patch"), patch.as_os_str().to_owned()];
    let midi = fixture.path().join("interactive-midi.trace");
    let mut terminal = spawn_terminal(&fixture, &midi, &args);
    let app_pid = terminal.pid().expect("terminal child PID");
    let app_pid_raw = i32::try_from(app_pid).expect("terminal PID fits nix Pid");
    terminal
        .wait_until(empty_ready)
        .expect("initial loaded patch prompt");
    let mut pgrep = super::Command::new("/usr/bin/pgrep");
    pgrep
        .args(["-P", &app_pid.to_string(), "."])
        .timeout(Duration::from_secs(2));
    let children = pgrep.output().expect("bounded direct-child pgrep");
    if !children.status.success() {
        if children.status.code() == Some(1) {
            assert!(children.stdout.is_empty(), "pgrep no-match had stdout");
            assert!(children.stderr.is_empty(), "pgrep no-match had stderr");
            panic!("pgrep reported no direct children for app PID {app_pid}");
        }
        panic!(
            "pgrep failed with {:?}: {}",
            children.status.code(),
            String::from_utf8_lossy(&children.stderr)
        );
    }
    assert!(children.stderr.is_empty(), "pgrep wrote stderr");
    let child_pids = decode_pgrep_rows(&children.stdout)
        .unwrap_or_else(|error| panic!("invalid pgrep PID output: {error}"));
    let child_list = child_pids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let mut ps = super::Command::new("/bin/ps");
    ps.args(["-p", &child_list, "-o", "pid=,ppid=,command="])
        .timeout(Duration::from_secs(2));
    let process_listing = ps.output().expect("bounded direct-child ps listing");
    assert!(
        process_listing.status.success(),
        "ps failed: {}",
        String::from_utf8_lossy(&process_listing.stderr)
    );
    assert!(process_listing.stderr.is_empty(), "ps wrote stderr");
    assert_eq!(
        child_pids.len(),
        2,
        "expected the known editor and trace helpers"
    );
    let process_rows = decode_process_rows(&process_listing.stdout, &child_pids, app_pid)
        .unwrap_or_else(|error| panic!("invalid direct-child ps rows: {error}"));
    let process_listing = process_rows.join("\n");
    std::fs::write(
        fixture.path().join("ui-children.txt"),
        format!("parent={app_pid}\nchildren={child_pids:?}\n{process_listing}"),
    )
    .expect("persist direct editor/trace helper inventory in the fixture");
    eprintln!(
        "UI process inventory parent={app_pid} children={child_pids:?}\n{}",
        process_listing
    );

    submit_and_wait(
        &mut terminal,
        "get tm_main inversion_probability",
        "tm_main.inversion_probability=0.25",
        Duration::from_secs(2),
    );

    terminal.send_str("set tm_main inversion_pX 0.5").unwrap();
    for _ in 0..4 {
        terminal.send(Key::Left).unwrap();
    }
    terminal.send(Key::Backspace).unwrap();
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "set tm_main inversion_probability 0.5",
    );
    submit_current_and_wait(
        &mut terminal,
        "set tm_main inversion_probability 0.5",
        "tm_main.inversion_probability=0.5",
        Duration::from_secs(2),
    );

    terminal.send_str("get tm_main invX").unwrap();
    terminal.send(Key::Backspace).unwrap();
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "get tm_main inversion_probability",
    );
    submit_current_and_wait(
        &mut terminal,
        "get tm_main inversion_probability",
        "tm_main.inversion_probability=0.5",
        Duration::from_secs(2),
    );

    submit_and_wait(
        &mut terminal,
        "set tm_main inversion_probability 0.25",
        "tm_main.inversion_probability=0.25",
        Duration::from_secs(2),
    );

    terminal.send_str("get tm_main invZZ").unwrap();
    terminal.send(Key::Left).unwrap();
    terminal.send(Key::Left).unwrap();
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "get tm_main inversion_probability",
    );
    submit_current_and_wait(
        &mut terminal,
        "get tm_main inversion_probability",
        "tm_main.inversion_probability=0.25",
        Duration::from_secs(2),
    );

    terminal.send_str("set tm_main invZZ 0.375").unwrap();
    for _ in 0..8 {
        terminal.send(Key::Left).unwrap();
    }
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "set tm_main inversion_probability 0.375",
    );
    submit_current_and_wait(
        &mut terminal,
        "set tm_main inversion_probability 0.375",
        "tm_main.inversion_probability=0.375",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "get tm_main inversion_probability",
        "tm_main.inversion_probability=0.375",
        Duration::from_secs(2),
    );

    terminal.send_str("get\u{2003}tm_m").unwrap();
    accept_candidate(&mut terminal, "TM_MAIN", "get\u{2003}tm_main");
    terminal.send_str("inv").unwrap();
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "get\u{2003}tm_main inversion_probability",
    );
    submit_current_and_wait(
        &mut terminal,
        "get\u{2003}tm_main inversion_probability",
        "tm_main.inversion_probability=0.375",
        Duration::from_secs(2),
    );

    submit_and_wait(
        &mut terminal,
        "set tm_main inversion_probability 0.5",
        "tm_main.inversion_probability=0.5",
        Duration::from_secs(2),
    );
    terminal.send(Key::Up).unwrap();
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "set tm_main inversion_probability 0.5"),
            Duration::from_secs(2),
        )
        .expect("recall set command for history edit");
    terminal.send(Key::End).unwrap();
    terminal.send(Key::Backspace).unwrap();
    terminal.send_str("75").unwrap();
    submit_current_and_wait(
        &mut terminal,
        "set tm_main inversion_probability 0.75",
        "tm_main.inversion_probability=0.75",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "get tm_main inversion_probability",
        "tm_main.inversion_probability=0.75",
        Duration::from_secs(2),
    );
    terminal.send(Key::Up).unwrap();
    terminal.send(Key::Down).unwrap();
    terminal
        .wait_until_for(empty_ready, Duration::from_secs(2))
        .expect("Up/Down restores empty draft");

    terminal.send_str("unpatch clock_main pulse t").unwrap();
    accept_candidate(&mut terminal, "TM_MAIN", "unpatch clock_main pulse tm_main");
    terminal.send_str("cl").unwrap();
    accept_candidate(
        &mut terminal,
        "CLOCK",
        "unpatch clock_main pulse tm_main clock",
    );
    accept_candidate(
        &mut terminal,
        "0",
        "unpatch clock_main pulse tm_main clock 0",
    );
    submit_current_and_wait(
        &mut terminal,
        "unpatch clock_main pulse tm_main clock 0",
        "disconnected occurrence 0",
        Duration::from_secs(2),
    );

    let connected_before = terminal
        .screen()
        .full_text()
        .matches("connected occurrence 0")
        .count();
    terminal.send_str("patch clock_main pu").unwrap();
    accept_candidate(&mut terminal, "PULSE", "patch clock_main pulse");
    terminal.send_str("tm_main clo").unwrap();
    accept_candidate(
        &mut terminal,
        "CLOCK",
        "patch clock_main pulse tm_main clock",
    );
    submit_current_and_wait(
        &mut terminal,
        "patch clock_main pulse tm_main clock",
        "connected occurrence 0",
        Duration::from_secs(2),
    );
    assert!(response_count(&terminal.screen(), "connected occurrence 0") > connected_before);

    terminal
        .send_str("label set cable clock_main pulse tm_main clock ")
        .unwrap();
    accept_candidate(
        &mut terminal,
        "0",
        "label set cable clock_main pulse tm_main clock 0",
    );
    terminal.send_str("ta").unwrap();
    accept_candidate(
        &mut terminal,
        "TAGS",
        "label set cable clock_main pulse tm_main clock 0 tags",
    );
    terminal.send_str("[\"from-tab\"]").unwrap();
    submit_current_and_wait(
        &mut terminal,
        "label set cable clock_main pulse tm_main clock 0 tags [\"from-tab\"]",
        "label updated",
        Duration::from_secs(2),
    );
    terminal
        .send_str("label get cable clock_main pulse tm_main clock 0 t")
        .unwrap();
    accept_candidate(
        &mut terminal,
        "TAGS",
        "label get cable clock_main pulse tm_main clock 0 tags",
    );
    submit_current_and_wait(
        &mut terminal,
        "label get cable clock_main pulse tm_main clock 0 tags",
        "from-tab",
        Duration::from_secs(2),
    );

    submit_and_wait(
        &mut terminal,
        "note add (\"first\", None)",
        "note added",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "note delete 1 None",
        "note deleted id=1",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "note add (\"second\", None)",
        "note added",
        Duration::from_secs(2),
    );
    terminal.send_str("note history 1").unwrap();
    accept_candidate(&mut terminal, "1", "note history 1");
    submit_current_and_wait(
        &mut terminal,
        "note history 1",
        "deleted=true",
        Duration::from_secs(2),
    );
    terminal.send_str("note edit ").unwrap();
    let before_note_menu = terminal.screen().text();
    terminal.send(Key::Tab).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.text() != before_note_menu
                    && selected_candidate(screen, "2")
                    && !selected_candidate(screen, "1")
            },
            Duration::from_secs(2),
        )
        .expect("active note menu excludes tombstone one and selects note two");
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "note edit 2"),
            Duration::from_secs(2),
        )
        .expect("accept active note two");
    terminal.send_str("(\"edited\", None)").unwrap();
    submit_current_and_wait(
        &mut terminal,
        "note edit 2 (\"edited\", None)",
        "note edited id=2",
        Duration::from_secs(2),
    );
    terminal.send_str("note history 2").unwrap();
    accept_candidate(&mut terminal, "2", "note history 2");
    submit_current_and_wait(
        &mut terminal,
        "note history 2",
        "text=Some(\"edited\")",
        Duration::from_secs(2),
    );
    terminal.send_str("note delete ").unwrap();
    accept_candidate(&mut terminal, "2", "note delete 2");
    terminal.send_str("None").unwrap();
    submit_current_and_wait(
        &mut terminal,
        "note delete 2 None",
        "note deleted id=2",
        Duration::from_secs(2),
    );
    terminal.send_str("note history 2").unwrap();
    accept_candidate(&mut terminal, "2", "note history 2");
    let deleted_before = response_count(&terminal.screen(), "deleted=true");
    submit_current_and_wait(
        &mut terminal,
        "note history 2",
        "deleted=true",
        Duration::from_secs(2),
    );
    assert!(response_count(&terminal.screen(), "deleted=true") > deleted_before);

    submit_and_wait(
        &mut terminal,
        "remove lfo_main",
        "removed lfo_main",
        Duration::from_secs(2),
    );
    terminal.send_str("get lfo").unwrap();
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "get lfo"),
            Duration::from_secs(2),
        )
        .expect("observe negative LFO candidate draft");
    terminal.send(Key::Tab).unwrap();
    terminal
        .wait_idle_for(Duration::from_millis(50), Duration::from_secs(2))
        .unwrap();
    assert!(!terminal.screen().text().contains("LFO_MAIN"));
    submit_current_and_wait(&mut terminal, "get lfo", "usage:", Duration::from_secs(2));
    submit_and_wait(&mut terminal, "unload", "unloaded", Duration::from_secs(2));
    terminal.send_str("remove ").unwrap();
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "remove"),
            Duration::from_secs(2),
        )
        .expect("observe negative remove candidate draft");
    terminal.send(Key::Tab).unwrap();
    terminal
        .wait_idle_for(Duration::from_millis(50), Duration::from_secs(2))
        .unwrap();
    assert!(!terminal.screen().text().contains("CLOCK_MAIN"));
    submit_current_and_wait(&mut terminal, "remove", "usage:", Duration::from_secs(2));
    let load_command = format!("load {}", patch.display());
    submit_and_wait(
        &mut terminal,
        &load_command,
        "loaded",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "restart",
        "restarted at sample 0",
        Duration::from_secs(2),
    );
    terminal.send_str("get lfo_main fre").unwrap();
    accept_candidate(&mut terminal, "FREQUENCY_HZ", "get lfo_main frequency_hz");
    submit_current_and_wait(
        &mut terminal,
        "get lfo_main frequency_hz",
        "lfo_main.frequency_hz=0.5",
        Duration::from_secs(2),
    );

    terminal
        .send_str(r#"scope-select [("lfo_main","bi"#)
        .unwrap();
    accept_candidate(
        &mut terminal,
        "LFO_MAIN",
        r#"scope-select [("lfo_main","bipolar_out")]"#,
    );
    submit_current_and_wait(
        &mut terminal,
        r#"scope-select [("lfo_main","bipolar_out")]"#,
        "Scope selectors updated",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "scope text",
        "module=\"lfo_main\" port=\"bipolar_out\"",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "set tm_main inversion_probability 0.25",
        "tm_main.inversion_probability=0.25",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "watch on",
        "observation watch on",
        Duration::from_secs(2),
    );
    let playing_before = response_count(&terminal.screen(), "playing from sample");
    let sample300_before = response_count(
        &terminal.screen(),
        "sample=300 source=Command change=Core(ParameterChanged",
    );
    terminal.send_str("play\rsta\t").unwrap();
    terminal
        .wait_until_for(
            |screen| {
                response_count(screen, "playing from sample") > playing_before
                    && current_draft_is(screen, "sta")
                    && selected_candidate(screen, "STATUS")
            },
            Duration::from_secs(2),
        )
        .expect("play command opens STATUS menu with sta draft before sample-300 callback");
    assert!(
        !terminal
            .screen()
            .full_text()
            .contains("change=Core(ParameterChanged"),
        "sample-300 callback arrived before the draft/menu was observed"
    );
    terminal
        .wait_until_for(
            |screen| {
                response_count(
                    screen,
                    "sample=300 source=Command change=Core(ParameterChanged",
                ) > sample300_before
                    && current_draft_is(screen, "sta")
                    && selected_candidate(screen, "STATUS")
            },
            Duration::from_secs(4),
        )
        .expect("sample-300 watch update preserves current STATUS menu and sta draft");
    let watched_screen = terminal.screen();
    std::fs::write(
        fixture.path().join("watch-screen.txt"),
        watched_screen.to_string(),
    )
    .expect("persist the actual watch/menu/draft screen in the fixture");
    assert!(
        current_draft_is(&watched_screen, "sta"),
        "watch update lost partial input: {}",
        watched_screen
    );
    assert!(
        watched_screen.text().contains("STATUS"),
        "watch update lost STATUS menu: {}",
        watched_screen
    );
    let before_accept = status_count(&terminal.screen());
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| current_draft_is(screen, "status"),
            Duration::from_secs(2),
        )
        .expect("accept STATUS without submitting it");
    assert_eq!(status_count(&terminal.screen()), before_accept);
    submit_current_and_wait(
        &mut terminal,
        "status",
        "inversion_probability=0.5",
        Duration::from_secs(3),
    );

    let saved_patch = fixture.path().join("completion-saved-patch.ron");
    submit_and_wait(
        &mut terminal,
        "set clock_main bpm 1000",
        "clock_main.bpm=1000",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut terminal,
        "note add (\"completion recovery witness\", Some(\"Duncan\"))",
        "note added",
        Duration::from_secs(2),
    );
    let save_command = format!("save {}", saved_patch.display());
    submit_and_wait(
        &mut terminal,
        &save_command,
        "saved",
        Duration::from_secs(2),
    );

    let deadline = Instant::now() + Duration::from_secs(4);
    while std::fs::metadata(&midi)
        .map(|metadata| metadata.len())
        .unwrap_or(0)
        == 0
        && Instant::now() < deadline
    {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        std::fs::metadata(&midi).is_ok_and(|metadata| metadata.len() > 0),
        "MIDI stdout stayed empty through the bounded post-play window"
    );
    terminal.send_str("quit").unwrap();
    terminal.send(Key::Enter).unwrap();
    assert!(
        terminal
            .wait_exit_for(Duration::from_secs(8))
            .unwrap()
            .success()
    );
    match nix::sys::signal::kill(nix::unistd::Pid::from_raw(app_pid_raw), None) {
        Err(nix::errno::Errno::ESRCH) => {}
        other => panic!("natural exit retained app PID {app_pid}: {other:?}"),
    }
    for child_pid in &child_pids {
        let child_pid_raw = i32::try_from(*child_pid).expect("direct child PID fits nix Pid");
        match nix::sys::signal::kill(nix::unistd::Pid::from_raw(child_pid_raw), None) {
            Err(nix::errno::Errno::ESRCH) => {}
            other => panic!("natural exit retained editor/trace PID {child_pid}: {other:?}"),
        }
    }
    let mut exited_children = super::Command::new("/usr/bin/pgrep");
    exited_children
        .args(["-P", &app_pid.to_string(), "."])
        .timeout(Duration::from_secs(2));
    let exited_children = exited_children
        .output()
        .expect("bounded post-exit direct-child pgrep");
    eprintln!(
        "post-exit pgrep parent={app_pid} code={:?} stdout={:?} stderr={:?}",
        exited_children.status.code(),
        String::from_utf8_lossy(&exited_children.stdout),
        String::from_utf8_lossy(&exited_children.stderr)
    );
    assert_eq!(exited_children.status.code(), Some(1));
    assert!(exited_children.stdout.is_empty());
    assert!(exited_children.stderr.is_empty());
    assert!(matches!(
        terminal.wait_until(|_| false),
        Err(termlens::Error::Eof { .. })
    ));
    let midi_contents = std::fs::read(&midi).expect("read completed MIDI stdout file");
    assert!(
        super::super::strict_midi_trace_rows(&midi_contents).is_some(),
        "live rack stdout was not a strict nonempty newline-complete MIDI trace"
    );

    let saved_args = [
        OsString::from("--patch"),
        saved_patch.as_os_str().to_owned(),
    ];
    let fresh_midi = fixture.path().join("fresh-midi.trace");
    let mut fresh = spawn_terminal(&fixture, &fresh_midi, &saved_args);
    fresh
        .wait_until(empty_ready)
        .expect("fresh saved-patch prompt");
    submit_and_wait(
        &mut fresh,
        "get clock_main bpm",
        "clock_main.bpm=1000",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut fresh,
        "get tm_main inversion_probability",
        "tm_main.inversion_probability=0.5",
        Duration::from_secs(2),
    );
    submit_and_wait(
        &mut fresh,
        "note list",
        "completion recovery witness",
        Duration::from_secs(2),
    );
    assert!(
        fresh
            .screen()
            .full_text()
            .contains("author=Some(\"Duncan\")")
    );
    submit_and_wait(&mut fresh, "status", "sample=0", Duration::from_secs(2));
    assert!(
        fresh
            .screen()
            .logical_text()
            .contains("sample=0 running=false")
    );
    fresh.send_str("quit").unwrap();
    fresh.send(Key::Enter).unwrap();
    assert!(
        fresh
            .wait_exit_for(Duration::from_secs(8))
            .unwrap()
            .success()
    );
    assert!(matches!(
        fresh.wait_until(|_| false),
        Err(termlens::Error::Eof { .. })
    ));
    assert!(
        std::fs::read(&fresh_midi)
            .expect("read fresh MIDI stdout after natural exit")
            .is_empty()
    );
    finish_fixture(fixture);
}
