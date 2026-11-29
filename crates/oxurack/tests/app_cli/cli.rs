//! Ordinary application CLI contracts using the compiled binary.

use std::path::{Path, PathBuf};
use std::time::Duration;

use assert_cmd::{
    Command,
    cargo::{cargo_bin, cargo_bin_cmd},
};
use assert_fs::TempDir;
use assert_fs::prelude::*;
use predicates::prelude::*;

pub(super) use super::{decode_pgrep_rows, parse_process_rows};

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

const SEEDED_CSV: &str = concat!(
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

pub(super) fn fixture() -> TempDir {
    let keep = std::env::var_os("OXURACK_TEST_KEEP_FILES").is_some();
    let fixture = TempDir::new().unwrap().into_persistent_if(keep);
    if keep {
        eprintln!("retained oxurack CLI fixture: {}", fixture.path().display());
    }
    fixture
}

pub(super) fn finish_fixture(fixture: TempDir) {
    if std::env::var_os("OXURACK_TEST_KEEP_FILES").is_none() {
        fixture.close().unwrap();
    }
}

pub(super) fn app_command(fixture: &TempDir) -> Command {
    for directory in ["home", "xdg/config", "xdg/data", "xdg/cache"] {
        fixture.child(directory).create_dir_all().unwrap();
    }

    let mut command = cargo_bin_cmd!("oxurack");
    command
        .env("HOME", fixture.path().join("home"))
        .env("XDG_CONFIG_HOME", fixture.path().join("xdg/config"))
        .env("XDG_DATA_HOME", fixture.path().join("xdg/data"))
        .env("XDG_CACHE_HOME", fixture.path().join("xdg/cache"))
        .env_remove("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE")
        .env_remove("OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE")
        .env_remove("OXURACK_RACK_LIVE_TEST_POST_REAP_MS")
        .timeout(Duration::from_secs(20));
    command
}

fn resource(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("resources/patches")
        .join(name)
}

#[cfg(unix)]
#[path = "ui.rs"]
mod ui;

#[test]
fn empty_pipe_session_and_failed_load_remain_unloaded() {
    let fixture = fixture();
    let empty_eof = app_command(&fixture)
        .write_stdin("")
        .assert()
        .success()
        .stdout(predicate::str::is_empty());
    assert!(empty_eof.get_output().stdout.is_empty());
    #[cfg(unix)]
    {
        let mut null_eof = Command::new("/bin/sh");
        null_eof
            .args(["-c", "exec \"$@\" < /dev/null", "oxurack-null-eof"])
            .arg(cargo_bin("oxurack"))
            .env("HOME", fixture.path().join("home"))
            .env("XDG_CONFIG_HOME", fixture.path().join("xdg/config"))
            .env("XDG_DATA_HOME", fixture.path().join("xdg/data"))
            .env("XDG_CACHE_HOME", fixture.path().join("xdg/cache"))
            .env_remove("OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE")
            .env_remove("OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE")
            .env_remove("OXURACK_RACK_LIVE_TEST_POST_REAP_MS")
            .timeout(Duration::from_secs(20))
            .write_stdin("")
            .assert()
            .success()
            .stdout(predicate::str::is_empty());
    }
    let missing = fixture.path().join("missing.ron");
    let save = fixture.path().join("save.ron");
    let input = format!(
        "help\nstatus\nplay\nget clock_main bpm\nset clock_main bpm 90\nsave {}\nrestart\nload {}\nstatus\nquit\n",
        save.display(),
        missing.display()
    );

    let assertion = app_command(&fixture)
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains(
            "patch=<unloaded> sample=0 running=false",
        ))
        .stderr(predicate::str::contains(
            "play rejected; no patch is loaded",
        ))
        .stderr(predicate::str::contains("get failed: no patch loaded"))
        .stderr(predicate::str::contains("set failed: no patch loaded"))
        .stderr(predicate::str::contains("save failed: no patch loaded"))
        .stderr(predicate::str::contains("restart failed: no patch loaded"))
        .stderr(predicate::str::contains("load failed:"));
    let stderr = String::from_utf8_lossy(&assertion.get_output().stderr);
    assert_eq!(stderr.matches("patch=<unloaded>").count(), 2);
    assert!(!save.exists());
    finish_fixture(fixture);
}

#[test]
fn inactive_controller_config_is_accepted_empty_and_input_selection_is_rejected_early() {
    let fixture = fixture();
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/rack-live-controller.ron");
    app_command(&fixture)
        .args(["--config", config.to_str().unwrap()])
        .write_stdin("status\nquit\n")
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "patch=<unloaded> sample=0 running=false",
        ));

    let assertion = app_command(&fixture)
        .args([
            "--config",
            config.to_str().unwrap(),
            "--controller-input-index",
            "0",
        ])
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains(
            "explicit controller input requires --patch",
        ));
    assert!(assertion.get_output().stdout.is_empty());
    finish_fixture(fixture);
}

#[test]
fn finite_run_matches_the_seeded_legacy_midi_trace() {
    let fixture = fixture();
    let patch = resource("turing-machine-midi.ron");
    app_command(&fixture)
        .args([
            "run",
            "--patch",
            patch.to_str().unwrap(),
            "--samples",
            "2000",
        ])
        .assert()
        .success()
        .stdout(predicate::eq(SEEDED_MIDI.as_bytes()))
        .stderr(predicate::str::is_empty());
    finish_fixture(fixture);
}

#[test]
fn finite_run_matches_the_seeded_legacy_scope_csv() {
    let fixture = fixture();
    let csv = fixture.child("run.csv");
    let patch = resource("turing-machine-midi.ron");
    let assertion = app_command(&fixture)
        .args([
            "run",
            "--patch",
            patch.to_str().unwrap(),
            "--samples",
            "2000",
            "--scope-csv",
        ])
        .arg(csv.path())
        .assert()
        .success()
        .stdout(predicate::eq(SEEDED_MIDI.as_bytes()))
        .stderr(predicate::str::contains(
            "Scope capacity=100000 retained=15 overwritten=0",
        ));
    assert!(
        assertion
            .get_output()
            .stderr
            .ends_with(b"Scope capacity=100000 retained=15 overwritten=0\n")
    );
    assert_eq!(std::fs::read(csv.path()).unwrap(), SEEDED_CSV.as_bytes());
    finish_fixture(fixture);
}

#[test]
fn root_and_run_help_use_one_discoverable_cli_grammar() {
    let fixture = fixture();
    app_command(&fixture)
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage: oxurack"))
        .stdout(predicate::str::contains("run"));
    app_command(&fixture)
        .args(["run", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage: oxurack run"));

    let patch = resource("turing-machine-midi.ron");
    app_command(&fixture)
        .args([
            "--trace-capacity",
            "4096",
            "run",
            "--patch",
            patch.to_str().unwrap(),
            "--samples",
            "1",
        ])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("error:"));
    finish_fixture(fixture);
}

#[cfg(unix)]
#[test]
fn ui_diagnostics_default_off_and_startup_errors_are_public() {
    use std::os::unix::fs::symlink;

    let fixture = fixture();
    let patch = resource("turing-machine-midi.ron");
    let default_off = app_command(&fixture)
        .args(["--patch", patch.to_str().unwrap()])
        .write_stdin("status\nquit\n")
        .assert()
        .success()
        .stdout(predicate::str::is_empty());
    assert!(!String::from_utf8_lossy(&default_off.get_output().stderr).contains("diagnostics"));

    let existing = fixture.child("existing");
    existing.create_dir_all().unwrap();
    app_command(&fixture)
        .args(["--patch", patch.to_str().unwrap(), "--ui-diagnostics"])
        .arg(existing.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("create diagnostics directory"))
        .stderr(predicate::str::contains(
            existing.path().display().to_string(),
        ));
    assert_eq!(std::fs::read_dir(existing.path()).unwrap().count(), 0);

    let target = fixture.child("symlink-target");
    target.create_dir_all().unwrap();
    let link = fixture.child("diagnostics-link");
    symlink(target.path(), link.path()).unwrap();
    app_command(&fixture)
        .args(["--patch", patch.to_str().unwrap(), "--ui-diagnostics"])
        .arg(link.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("create diagnostics directory"))
        .stderr(predicate::str::contains(link.path().display().to_string()));
    assert_eq!(std::fs::read_dir(target.path()).unwrap().count(), 0);

    let list_mode = fixture.child("list-mode");
    app_command(&fixture)
        .args(["--list-outputs", "--ui-diagnostics"])
        .arg(list_mode.path())
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("cannot be used"));
    assert!(!list_mode.path().exists());
    finish_fixture(fixture);
}

#[test]
fn public_config_write_validation_and_formatter_are_preserved() {
    let fixture = fixture();
    let default_path = fixture.child("default.ron");
    app_command(&fixture)
        .args(["--write-config"])
        .arg(default_path.path())
        .assert()
        .success();
    let defaults = std::fs::read_to_string(default_path.path()).unwrap();
    assert!(defaults.contains("capacity: 1000"), "{defaults}");
    assert!(defaults.contains("separators:"), "{defaults}");
    assert!(defaults.contains("'_'"), "{defaults}");

    let custom = fixture.child("custom.ron");
    custom
        .write_str(
            "(version:1,mappings:[],history:(capacity:3,file:None),formatter:(acronyms:{\"tm\":\"Synth\"},separators:['_','-']))",
        )
        .unwrap();
    let normalized = fixture.child("normalized.ron");
    app_command(&fixture)
        .args(["--config"])
        .arg(custom.path())
        .arg("--write-config")
        .arg(normalized.path())
        .assert()
        .success();
    let normalized_text = std::fs::read_to_string(normalized.path()).unwrap();
    assert!(normalized_text.contains("capacity: 3"), "{normalized_text}");
    assert!(
        normalized_text.contains("\"tm\": \"Synth\""),
        "{normalized_text}"
    );

    let patch = resource("turing-machine-lfo.ron");
    let display = app_command(&fixture)
        .arg("--config")
        .arg(custom.path())
        .arg("--patch")
        .arg(patch)
        .write_stdin("status\nquit\n")
        .assert()
        .success();
    assert!(
        String::from_utf8_lossy(&display.get_output().stderr)
            .contains("display_name=\"Synth Main\"")
    );

    let unknown = fixture.child("unknown.ron");
    unknown.write_str("(version:1,unknown:true)").unwrap();
    app_command(&fixture)
        .arg("--config")
        .arg(unknown.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("Unexpected field named"));

    let oversized = fixture.child("oversized.ron");
    oversized.write_binary(&vec![b' '; 65_537]).unwrap();
    app_command(&fixture)
        .arg("--config")
        .arg(oversized.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("65536"));
    finish_fixture(fixture);
}

#[test]
fn missing_and_malformed_patch_are_rejected_before_session() {
    let fixture = fixture();
    let missing = fixture.child("missing-patch.ron");
    app_command(&fixture)
        .arg("--patch")
        .arg(missing.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("patch error"));

    let malformed = fixture.child("malformed-patch.ron");
    malformed.write_str("(").unwrap();
    app_command(&fixture)
        .arg("--patch")
        .arg(malformed.path())
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("patch"));
    finish_fixture(fixture);
}
