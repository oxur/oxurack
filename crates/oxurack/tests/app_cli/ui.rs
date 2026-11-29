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
    let mut command_args = vec![
        OsString::from("-c"),
        OsString::from(REDIRECT_STDOUT),
        OsString::from("oxurack-ui"),
        midi.as_os_str().to_owned(),
        binary,
    ];
    command_args.extend_from_slice(args);

    Terminal::builder()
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
        .expect("spawn oxurack through the fixed stdout redirection")
}

fn current_row(screen: &termlens::Screen) -> String {
    screen.row_text(screen.cursor().0)
}

fn selected_candidate(screen: &termlens::Screen, candidate: &str) -> bool {
    screen.text().lines().any(|row| {
        let row = row.trim_start();
        row.strip_prefix('>')
            .is_some_and(|selected| selected.contains(candidate))
    })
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
            |screen| current_row(screen).contains(edited_line),
            Duration::from_secs(2),
        )
        .unwrap_or_else(|error| panic!("candidate acceptance did not edit line: {error}"));
}

fn status_count(screen: &termlens::Screen) -> usize {
    screen.full_text().matches(STATUS).count()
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
        .wait_until(|screen| current_row(screen).contains("[ready]> "))
        .expect("initial history prompt");
    first.send_str("help").unwrap();
    first.send(Key::Enter).unwrap();
    first
        .wait_until_for(
            |screen| {
                screen.full_text().contains("controller status")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("help response before first-session next prompt");
    first.send_str("status").unwrap();
    first.send(Key::Enter).unwrap();
    first
        .wait_until_for(
            |screen| status_count(screen) >= 1 && current_row(screen).contains("[ready]> "),
            Duration::from_secs(2),
        )
        .expect("first status response");
    first.send_str("scope status").unwrap();
    first.send(Key::Enter).unwrap();
    first
        .wait_until_for(
            |screen| {
                screen.full_text().contains("scope mode=off")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("scope status response");
    first.send_str("controller status").unwrap();
    first.send(Key::Enter).unwrap();
    first
        .wait_until_for(
            |screen| {
                screen.full_text().contains("controller disabled epoch=1")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("controller status response");
    first.send(Key::Ctrl('d')).unwrap();
    assert!(
        first
            .wait_exit_for(Duration::from_secs(8))
            .unwrap()
            .success()
    );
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
        .wait_until(|screen| current_row(screen).contains("[ready]> "))
        .expect("reopened history prompt");
    second.send(Key::Up).unwrap();
    second
        .wait_until_for(
            |screen| current_row(screen).contains("[ready]> controller status"),
            Duration::from_secs(2),
        )
        .expect("recall most recent command in reopened session");
    second.send(Key::Ctrl('a')).unwrap();
    second.send(Key::Ctrl('k')).unwrap();
    second.send_str("status").unwrap();
    second
        .wait_until_for(
            |screen| current_row(screen).contains("[ready]> status"),
            Duration::from_secs(2),
        )
        .expect("replace recalled command in current buffer");
    second.send(Key::Enter).unwrap();
    second
        .wait_until_for(
            |screen| status_count(screen) >= 1 && current_row(screen).contains("[ready]> "),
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
        .wait_until_for(
            |screen| current_row(screen).contains("[ready]> "),
            Duration::from_secs(8),
        )
        .expect("reach the initial ready prompt");
    terminal.send_str("stat").expect("type completion prefix");
    terminal
        .wait_until_for(
            |screen| current_row(screen).contains("[ready]> stat"),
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
            |screen| current_row(screen).contains("[ready]> status"),
            Duration::from_secs(2),
        )
        .expect("return to the editable status line after accepting completion");
    assert_eq!(
        status_count(&terminal.screen()),
        0,
        "acceptance submitted status"
    );

    terminal
        .send(Key::Enter)
        .expect("submit completed status command");
    terminal
        .wait_until_for(
            |screen| status_count(screen) >= 1 && current_row(screen).contains("[ready]> "),
            Duration::from_secs(2),
        )
        .expect("observe first status response and ready prompt");

    terminal.send(Key::Up).expect("recall status from history");
    terminal
        .wait_until_for(
            |screen| current_row(screen).contains("[ready]> status"),
            Duration::from_secs(2),
        )
        .expect("observe history recall in the current buffer");
    terminal.send(Key::Enter).expect("execute recalled status");
    terminal
        .wait_until_for(
            |screen| status_count(screen) >= 2 && current_row(screen).contains("[ready]> "),
            Duration::from_secs(2),
        )
        .expect("observe second distinct status response");

    terminal
        .send_str("statx")
        .expect("type edited status command");
    terminal.send(Key::Backspace).expect("remove trailing x");
    terminal.send_str("us").expect("finish edited command");
    terminal
        .wait_until_for(
            |screen| current_row(screen).contains("[ready]> status"),
            Duration::from_secs(2),
        )
        .expect("observe edited line in current buffer");
    terminal.send(Key::Enter).expect("execute edited status");
    terminal
        .wait_until_for(
            |screen| status_count(screen) >= 3 && current_row(screen).contains("[ready]> "),
            Duration::from_secs(2),
        )
        .expect("observe third distinct status response");

    terminal.send_str("quit").expect("type quit");
    terminal.send(Key::Enter).expect("submit quit");
    assert!(
        terminal
            .wait_exit_for(Duration::from_secs(8))
            .expect("wait for natural editor exit")
            .success()
    );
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
    terminal
        .wait_until(|screen| current_row(screen).contains("[ready]> "))
        .expect("initial loaded patch prompt");
    let mut pgrep = super::Command::new("/usr/bin/pgrep");
    pgrep
        .args(["-P", &app_pid.to_string(), "."])
        .timeout(Duration::from_secs(2));
    let children = pgrep.output().expect("bounded direct-child pgrep");
    assert!(
        children.status.success(),
        "no direct editor/trace child for app PID {app_pid}: {}",
        String::from_utf8_lossy(&children.stderr)
    );
    let child_pids = String::from_utf8_lossy(&children.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .collect::<Vec<_>>();
    assert!(
        !child_pids.is_empty(),
        "pgrep returned no parseable child PIDs"
    );
    let child_list = child_pids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let mut ps = super::Command::new("/bin/ps");
    ps.args(["-p", &child_list, "-o", "pid=,ppid=,command="])
        .timeout(Duration::from_secs(2));
    let process_listing = ps.output().expect("bounded direct-child ps listing");
    assert!(process_listing.status.success());
    assert_eq!(
        String::from_utf8_lossy(&process_listing.stdout)
            .lines()
            .count(),
        child_pids.len(),
        "ps inventory differs from pgrep direct-child PIDs"
    );
    assert_eq!(
        child_pids.len(),
        2,
        "expected the known editor and trace helpers"
    );
    let process_listing = String::from_utf8_lossy(&process_listing.stdout);
    assert!(
        process_listing.contains("--editor-worker"),
        "{process_listing}"
    );
    assert!(
        process_listing.contains("--trace-worker"),
        "{process_listing}"
    );
    std::fs::write(
        fixture.path().join("ui-children.txt"),
        format!("parent={app_pid}\nchildren={child_pids:?}\n{process_listing}"),
    )
    .expect("persist direct editor/trace helper inventory in the fixture");
    eprintln!(
        "UI process inventory parent={app_pid} children={child_pids:?}\n{}",
        process_listing
    );

    terminal
        .send_str("get tm_main inversion_probability")
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.25")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("initial probability getter");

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
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.5")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("mid-token completion retained the value suffix and executed");

    terminal.send_str("get tm_main invX").unwrap();
    terminal.send(Key::Backspace).unwrap();
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "get tm_main inversion_probability",
    );
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.5")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("Backspace completion and execution");

    terminal
        .send_str("set tm_main inversion_probability 0.25")
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.25")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("restore probability for suffix completion");

    terminal.send_str("get tm_main invZZ").unwrap();
    terminal.send(Key::Left).unwrap();
    terminal.send(Key::Left).unwrap();
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "get tm_main inversion_probability",
    );
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.25")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("same-token suffix completion executed after suffix removal");

    terminal.send_str("set tm_main invZZ 0.375").unwrap();
    for _ in 0..8 {
        terminal.send(Key::Left).unwrap();
    }
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "set tm_main inversion_probability 0.375",
    );
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.375")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("FullBuffer completion preserved suffix value");
    terminal
        .send_str("get tm_main inversion_probability")
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.375")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("fresh getter observes FullBuffer set");

    terminal.send_str("get\u{2003}tm_m").unwrap();
    accept_candidate(&mut terminal, "TM_MAIN", "get\u{2003}tm_main");
    terminal.send_str("inv").unwrap();
    accept_candidate(
        &mut terminal,
        "INVERSION_PROBABILITY",
        "get\u{2003}tm_main inversion_probability",
    );
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.375")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("UTF-8 EM SPACE module and parameter completion");

    terminal
        .send_str("set tm_main inversion_probability 0.5")
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.5")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("set value for history edit");
    terminal.send(Key::Up).unwrap();
    terminal
        .wait_until_for(
            |screen| current_row(screen).contains("set tm_main inversion_probability 0.5"),
            Duration::from_secs(2),
        )
        .expect("recall set command for history edit");
    terminal.send(Key::End).unwrap();
    terminal.send_str("7").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.57")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("edit recalled history value to 0.57");
    terminal
        .send_str("get tm_main inversion_probability")
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.57")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("fresh getter sees edited history value");
    terminal.send(Key::Up).unwrap();
    terminal.send(Key::Down).unwrap();
    terminal
        .wait_until_for(
            |screen| current_row(screen).trim_end().ends_with("[ready]>"),
            Duration::from_secs(2),
        )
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
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("disconnected occurrence 0")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("unpatch occurrence zero");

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
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().matches("connected occurrence 0").count() > connected_before
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("directional patch occurrence zero");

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
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("label updated")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("set tags field through completion");
    terminal
        .send_str("label get cable clock_main pulse tm_main clock 0 t")
        .unwrap();
    accept_candidate(
        &mut terminal,
        "TAGS",
        "label get cable clock_main pulse tm_main clock 0 tags",
    );
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("from-tab") && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("get tags field through completion");

    terminal.send_str("note add (\"first\", None)").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("note added")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("add note one");
    terminal.send_str("note delete 1 None").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("note deleted id=1")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("delete note one");
    terminal.send_str("note add (\"second\", None)").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("note added")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("add note two");
    terminal.send_str("note history 1").unwrap();
    accept_candidate(&mut terminal, "1", "note history 1");
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("deleted=true")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("note one tombstone history");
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
            |screen| current_row(screen).contains("[ready]> note edit 2"),
            Duration::from_secs(2),
        )
        .expect("accept active note two");
    terminal.send_str("(\"edited\", None)").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("note edited id=2")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("edit active note two");
    terminal.send_str("note history 2").unwrap();
    accept_candidate(&mut terminal, "2", "note history 2");
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("text=Some(\"edited\")")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("edited note history");
    terminal.send_str("note delete ").unwrap();
    accept_candidate(&mut terminal, "2", "note delete 2");
    terminal.send_str("None").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("note deleted id=2")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("delete edited note two");
    terminal.send_str("note history 2").unwrap();
    accept_candidate(&mut terminal, "2", "note history 2");
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().matches("deleted=true").count() >= 2
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("deleted note two history");

    terminal.send_str("remove lfo_main").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("removed lfo_main")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("remove LFO module");
    terminal.send_str("get lfo").unwrap();
    terminal.send(Key::Tab).unwrap();
    terminal
        .wait_idle_for(Duration::from_millis(50), Duration::from_secs(2))
        .unwrap();
    assert!(!terminal.screen().text().contains("LFO_MAIN"));
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("usage:") && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("bounded negative candidate probe returned to prompt");
    terminal.send_str("unload").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("unloaded") && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("unload patch");
    terminal.send_str("remove ").unwrap();
    terminal.send(Key::Tab).unwrap();
    terminal
        .wait_idle_for(Duration::from_millis(50), Duration::from_secs(2))
        .unwrap();
    assert!(!terminal.screen().text().contains("CLOCK_MAIN"));
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("usage:") && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("unloaded negative candidate probe returned to prompt");
    terminal
        .send_str(&format!("load {}", patch.display()))
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("loaded") && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("reload patch");
    terminal.send_str("restart").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("restarted at sample 0")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("restart reloaded patch");
    terminal.send_str("get lfo_main fre").unwrap();
    accept_candidate(&mut terminal, "FREQUENCY_HZ", "get lfo_main frequency_hz");
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("lfo_main.frequency_hz=0.5")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("fresh completion after module reload");

    terminal
        .send_str(r#"scope-select [("lfo_main","bi"#)
        .unwrap();
    accept_candidate(
        &mut terminal,
        "BIPOLAR_OUT",
        r#"scope-select [("lfo_main","bipolar_out")"#,
    );
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("Scope selectors updated")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("Scope bipolar selector template");
    terminal.send_str("scope text").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("module=\"lfo_main\" port=\"bipolar_out\"")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("Scope text for bipolar selector");

    terminal
        .send_str("set tm_main inversion_probability 0.25")
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.25")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("set watched probability baseline");
    terminal.send_str("watch on").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("observation watch on")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("enable observation watch");
    terminal.send_str("play\rsta\t").unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("playing from sample")
                    && screen.text().contains("STATUS")
                    && screen.text().lines().any(|row| row.contains("sta"))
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
                screen.full_text().contains("change=Core(ParameterChanged")
                    && screen.text().lines().any(|row| row.contains("sta"))
                    && screen.text().contains("STATUS")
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
        watched_screen.text().lines().any(|row| row.contains("sta")),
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
            |screen| current_row(screen).contains("[ready]> status"),
            Duration::from_secs(2),
        )
        .expect("accept STATUS without submitting it");
    assert_eq!(status_count(&terminal.screen()), before_accept);
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("inversion_probability=0.5")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(3),
        )
        .expect("execute STATUS after separate acceptance Enter");

    let saved_patch = fixture.path().join("completion-saved-patch.ron");
    terminal.send_str("set clock_main bpm 1000").unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("clock_main.bpm=1000")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("set clock parameter before save");
    terminal
        .send_str("note add (\"completion recovery witness\", Some(\"Duncan\"))")
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("note added")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("add authored recovery note");
    terminal
        .send_str(&format!("save {}", saved_patch.display()))
        .unwrap();
    terminal.send(Key::Enter).unwrap();
    terminal
        .wait_until_for(
            |screen| {
                screen.full_text().contains("saved") && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("save edited patch");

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
    match nix::sys::signal::kill(nix::unistd::Pid::from_raw(app_pid as i32), None) {
        Err(nix::errno::Errno::ESRCH) => {}
        other => panic!("natural exit retained app PID {app_pid}: {other:?}"),
    }
    for child_pid in &child_pids {
        match nix::sys::signal::kill(nix::unistd::Pid::from_raw(*child_pid as i32), None) {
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
    assert_eq!(exited_children.status.code(), Some(1));
    assert!(exited_children.stdout.is_empty());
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
        .wait_until(|screen| current_row(screen).contains("[ready]> "))
        .expect("fresh saved-patch prompt");
    fresh.send_str("get clock_main bpm").unwrap();
    fresh.send(Key::Enter).unwrap();
    fresh
        .wait_until_for(
            |screen| {
                screen.full_text().contains("clock_main.bpm=1000")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("fresh saved clock getter");
    fresh.send_str("get tm_main inversion_probability").unwrap();
    fresh.send(Key::Enter).unwrap();
    fresh
        .wait_until_for(
            |screen| {
                screen
                    .full_text()
                    .contains("tm_main.inversion_probability=0.5")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("fresh saved probability getter");
    fresh.send_str("note list").unwrap();
    fresh.send(Key::Enter).unwrap();
    fresh
        .wait_until_for(
            |screen| {
                screen.full_text().contains("completion recovery witness")
                    && screen.full_text().contains("author=Some(\"Duncan\")")
                    && current_row(screen).contains("[ready]> ")
            },
            Duration::from_secs(2),
        )
        .expect("fresh authored note and author");
    fresh.send_str("status").unwrap();
    fresh.send(Key::Enter).unwrap();
    fresh
        .wait_until_for(
            |screen| screen.logical_text().contains("sample=0 running=false"),
            Duration::from_secs(2),
        )
        .expect("fresh sample-zero status");
    assert!(std::fs::read_to_string(&fresh_midi).unwrap().is_empty());
    fresh.send_str("quit").unwrap();
    fresh.send(Key::Enter).unwrap();
    assert!(
        fresh
            .wait_exit_for(Duration::from_secs(8))
            .unwrap()
            .success()
    );
    finish_fixture(fixture);
}
