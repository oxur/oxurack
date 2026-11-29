use std::error::Error;
#[cfg(not(unix))]
use std::io::BufWriter;
#[cfg(unix)]
use std::io::IsTerminal;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use clap::Args;
use midir::{MidiInput, MidiOutput, MidiOutputConnection};
mod config;
mod controller;
#[cfg(unix)]
use self::trace::TraceSink;
use super::playback;
use oxurack::{MidiOutModule, Oxurack, ScopeSelector, SimulationDriver};
use oxurack_mod_clock::ClockModule;
use oxurack_mod_lfo::LfoModule;
use oxurack_mod_turingmachine::TuringMachineModule;

#[cfg(unix)]
#[derive(Debug)]
struct SupervisedRunFailure(Box<dyn Error>);

#[cfg(unix)]
impl std::fmt::Display for SupervisedRunFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(unix)]
impl Error for SupervisedRunFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.0.as_ref())
    }
}

#[cfg(unix)]
#[derive(Debug)]
struct TraceStartupFailure {
    primary: Box<dyn Error>,
    cleanup: Vec<String>,
}

#[cfg(unix)]
impl std::fmt::Display for TraceStartupFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "editor startup failed: {}", self.primary)?;
        if !self.cleanup.is_empty() {
            write!(formatter, "; trace cleanup: {}", self.cleanup.join("; "))?;
        }
        Ok(())
    }
}

#[cfg(unix)]
impl Error for TraceStartupFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.primary.as_ref())
    }
}

#[cfg(unix)]
fn trace_cleanup_errors<W: TraceSink>(trace: &mut W, limit: std::time::Duration) -> Vec<String> {
    trace.begin_stop(std::time::Instant::now());
    let deadline = std::time::Instant::now() + limit;
    let mut service_error = None;
    while !trace.is_drained() && std::time::Instant::now() < deadline {
        if let Err(error) = trace.service(std::time::Instant::now())
            && service_error.is_none()
        {
            service_error = Some(error.to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    let mut cleanup = Vec::new();
    if let Some(error) = service_error {
        cleanup.push(format!("trace service: {error}"));
    }
    if !trace.is_drained() {
        if let Err(error) = trace.force_reap() {
            cleanup.push(format!("trace force-reap: {error}"));
        } else if !trace.is_drained() {
            cleanup.push("trace sink remained undrained after force-reap".to_owned());
        }
    }
    let status = trace.status();
    if !cleanup.is_empty() && !status.is_empty() {
        cleanup.push(format!("trace status: {status}"));
    }
    cleanup
}

#[cfg(unix)]
fn trace_startup_failure<W: TraceSink>(primary: Box<dyn Error>, trace: &mut W) -> Box<dyn Error> {
    trace_startup_failure_with_limit(primary, trace, trace::ProcessTrace::drain_deadline())
}

#[cfg(unix)]
fn trace_startup_failure_with_limit<W: TraceSink>(
    primary: Box<dyn Error>,
    trace: &mut W,
    limit: std::time::Duration,
) -> Box<dyn Error> {
    let cleanup = trace_cleanup_errors(trace, limit);
    Box::new(TraceStartupFailure { primary, cleanup })
}

#[cfg(unix)]
fn map_startup_failure<W: TraceSink>(
    failure: supervisor::SpawnFailure,
    trace: &mut W,
) -> Box<dyn Error> {
    match failure {
        supervisor::SpawnFailure::BeforeChild(error) => {
            trace_startup_failure(Box::new(error), trace)
        }
        supervisor::SpawnFailure::AfterChild(error) => {
            trace_startup_failure(Box::new(error), trace)
        }
    }
}

#[cfg(unix)]
fn write_parent_error(error: &(dyn Error + 'static), writer: &mut impl Write) {
    if error.downcast_ref::<SupervisedRunFailure>().is_none() {
        let _ = writeln!(writer, "oxurack: {error}");
        let _ = writer.flush();
    }
}

#[cfg(unix)]
mod completion;
mod control;
#[cfg(unix)]
mod editor;
mod input;
mod protocol;
mod scope_live;
mod scope_plot;
#[cfg(unix)]
mod supervisor;
mod trace;
#[cfg(unix)]
mod ui_diagnostics;

#[derive(Debug, Args)]
#[group(skip)]
pub(super) struct Cli {
    /// RON patch to load.
    #[arg(long, conflicts_with = "list_outputs")]
    patch: Option<PathBuf>,
    /// List current MIDI output names and exit.
    #[arg(long, conflicts_with_all = ["output_name", "output_index"])]
    list_outputs: bool,
    /// List current MIDI input names and exit without connecting.
    #[arg(long, conflicts_with_all = ["controller_input_name", "controller_input_index", "config", "write_config"])]
    list_inputs: bool,
    /// Select one exact, unambiguous MIDI input for configured CC mappings.
    #[arg(long, value_parser = nonempty, requires = "config")]
    controller_input_name: Option<String>,
    /// Select a zero-based MIDI input position for configured CC mappings.
    #[arg(long, requires = "config")]
    controller_input_index: Option<usize>,
    /// Explicit user configuration RON path.
    #[arg(long, conflicts_with = "list_outputs")]
    config: Option<PathBuf>,
    /// Atomically write normalized effective configuration and exit.
    #[arg(long)]
    write_config: Option<PathBuf>,
    /// Select one exact, unambiguous MIDI output name.
    #[arg(long, value_parser = nonempty)]
    output_name: Option<String>,
    /// Select a zero-based MIDI output position from the current list.
    #[arg(long)]
    output_index: Option<usize>,
    /// Select exact scalar ports for bounded Scope capture.
    #[arg(
        long,
        value_parser = scope_selector,
        conflicts_with = "list_outputs"
    )]
    scope_port: Vec<ScopeSelector>,
    /// Compatibility flag; Scope capture is always enabled for a loaded patch.
    #[arg(long, conflicts_with = "list_outputs")]
    scope_view: bool,
    /// Maximum mixed Scope records (default 100000).
    #[arg(
        long,
        value_parser = positive_usize,
        conflicts_with = "list_outputs"
    )]
    scope_capacity: Option<usize>,
    /// Maximum trace rows retained until child acknowledgement (default 4096).
    #[arg(long, value_parser = trace_capacity, conflicts_with = "list_outputs")]
    trace_capacity: Option<usize>,
    /// Hidden supervised editor helper mode.
    #[arg(long, hide = true, requires = "editor_mode", conflicts_with_all = ["patch", "list_outputs", "list_inputs", "config", "write_config", "controller_input_name", "controller_input_index", "output_name", "output_index", "scope_port", "scope_view", "scope_capacity", "trace_capacity", "trace_worker"])]
    editor_worker: Option<PathBuf>,
    /// Hidden supervised editor frontend selection.
    #[arg(long, hide = true, value_enum, requires = "editor_worker")]
    editor_mode: Option<protocol::FrontendMode>,
    /// Hidden bounded trace writer process mode.
    #[arg(long, hide = true, conflicts_with_all = ["patch", "list_outputs", "output_name", "output_index", "scope_port", "scope_view", "scope_capacity", "trace_capacity", "editor_worker", "editor_mode"])]
    trace_worker: Option<PathBuf>,
    /// Hidden child history capacity.
    #[arg(long, hide = true, requires = "editor_worker")]
    history_capacity: Option<usize>,
    /// Hidden child-only history file.
    #[arg(long, hide = true, requires = "editor_worker")]
    history_file: Option<PathBuf>,
    /// Save bounded local terminal diagnostics in a newly created directory (Unix supervised mode only).
    #[arg(long, conflicts_with_all = ["list_outputs", "list_inputs", "write_config", "editor_worker", "trace_worker", "ui_diagnostics_worker_dir"])]
    ui_diagnostics: Option<PathBuf>,
    /// Hidden diagnostics directory passed to the existing editor helper.
    #[arg(long, hide = true, requires = "editor_worker")]
    ui_diagnostics_worker_dir: Option<PathBuf>,
}

fn trace_capacity(value: &str) -> Result<usize, String> {
    let value = value
        .parse::<usize>()
        .map_err(|_| "trace capacity must be an integer in 1..=65536".to_owned())?;
    if !(1..=65_536).contains(&value) {
        return Err("trace capacity must be in 1..=65536".to_owned());
    }
    Ok(value)
}

fn nonempty(value: &str) -> Result<String, String> {
    if value.is_empty() {
        Err("output name must not be empty".to_owned())
    } else {
        Ok(value.to_owned())
    }
}

fn positive_usize(value: &str) -> Result<usize, String> {
    let value = value
        .parse::<usize>()
        .map_err(|_| "Scope capacity must be a positive integer".to_owned())?;
    if value == 0 {
        Err("Scope capacity must be positive".to_owned())
    } else {
        Ok(value)
    }
}

fn scope_selector(value: &str) -> Result<ScopeSelector, String> {
    let Some((module, port)) = value.rsplit_once('.') else {
        return Err("Scope port must be MODULE.PORT".to_owned());
    };
    if module.is_empty() || port.is_empty() {
        return Err("Scope module and port must not be empty".to_owned());
    }
    Ok(ScopeSelector::new(module, port))
}

#[cfg(test)]
fn prepare_rack(cli: &Cli) -> Result<Oxurack, Box<dyn Error>> {
    prepare_rack_with_config(cli, None)
}

fn prepare_rack_with_config(
    cli: &Cli,
    config: Option<&config::UserConfig>,
) -> Result<Oxurack, Box<dyn Error>> {
    let mut rack = Oxurack::new();
    if let Some(config) = config {
        let mut formatter = rack.display_name_formatter().clone();
        for (key, value) in &config.formatter.acronyms {
            formatter.acronyms.insert(key.clone(), value.clone());
        }
        formatter.separators = config.formatter.separators.clone();
        rack.set_display_name_formatter(formatter);
    }
    rack.try_install::<ClockModule>()?;
    rack.try_install::<LfoModule>()?;
    rack.try_install::<TuringMachineModule>()?;
    rack.try_install::<MidiOutModule>()?;
    if let Some(patch) = cli.patch.as_deref() {
        rack.load_patch(patch)?;
        rack.configure_scope(&cli.scope_port, cli.scope_capacity.unwrap_or(100_000))?;
    }
    rack.set_driver_mode(SimulationDriver::Manual);
    Ok(rack)
}

fn output_names(
    output: &MidiOutput,
) -> Result<(Vec<midir::MidiOutputPort>, Vec<String>), Box<dyn Error>> {
    let ports = output.ports();
    let names = ports
        .iter()
        .map(|port| output.port_name(port))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((ports, names))
}

fn list_outputs() -> Result<(), Box<dyn Error>> {
    let output = MidiOutput::new("oxurack rack-live")?;
    let (ports, names) = output_names(&output)?;
    let mut stdout = io::stdout().lock();
    for (index, name) in names.iter().enumerate() {
        writeln!(stdout, "{index}|{name}")?;
    }
    stdout.flush()?;
    drop(ports);
    Ok(())
}

struct NativeSender(MidiOutputConnection);

impl playback::MidiSender for NativeSender {
    fn send(&mut self, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
        self.0.send(bytes)?;
        Ok(())
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    #[cfg(unix)]
    if let Some(directory) = &cli.trace_worker {
        return trace::run_worker(directory);
    }
    #[cfg(not(unix))]
    if cli.trace_worker.is_some() {
        return Err("the bounded trace helper is available only on Unix".into());
    }
    #[cfg(not(unix))]
    if cli.ui_diagnostics.is_some() || cli.ui_diagnostics_worker_dir.is_some() {
        return Err("terminal UI diagnostics are available only on Unix".into());
    }
    #[cfg(unix)]
    if let Some(directory) = &cli.ui_diagnostics_worker_dir {
        return editor::run_worker_with_diagnostics(
            cli.editor_worker
                .as_deref()
                .ok_or("--editor-worker is required")?,
            cli.editor_mode.ok_or("--editor-mode is required")?,
            cli.history_capacity.unwrap_or(1000),
            cli.history_file.clone(),
            Some(directory),
        );
    }
    #[cfg(unix)]
    if let Some(directory) = &cli.ui_diagnostics {
        ui_diagnostics::prepare_parent(directory)?;
    }
    #[cfg(not(unix))]
    if cli.trace_capacity.is_some() {
        trace::reject_capacity()?;
    }
    #[cfg(unix)]
    if let Some(directory) = &cli.editor_worker {
        return editor::run_worker(
            directory,
            cli.editor_mode.ok_or("--editor-mode is required")?,
            cli.history_capacity.unwrap_or(1000),
            cli.history_file.clone(),
        );
    }
    #[cfg(not(unix))]
    if cli.editor_worker.is_some() {
        return Err("the supervised editor helper is available only on Unix".into());
    }
    if cli.list_outputs {
        return list_outputs();
    }
    if let Some(path) = cli.write_config.as_deref() {
        let effective = cli
            .config
            .as_deref()
            .map(config::UserConfig::load)
            .transpose()?
            .unwrap_or_default();
        effective.write_atomic(path)?;
        return Ok(());
    }
    if cli.list_inputs {
        #[cfg(not(unix))]
        return Err("native controller input listing is available only on Unix".into());
        #[cfg(unix)]
        {
            let input = MidiInput::new("oxurack rack-live")?;
            let (ports, names) = controller::input_names(&input)?;
            let mut stdout = io::stdout().lock();
            for (index, name) in names.iter().enumerate() {
                writeln!(stdout, "{index}|{name}")?;
            }
            stdout.flush()?;
            drop(ports);
            return Ok(());
        }
    }
    let user_config = cli
        .config
        .as_deref()
        .map(config::UserConfig::load)
        .transpose()?;
    let patch = cli.patch.as_deref();
    #[cfg(not(unix))]
    if user_config
        .as_ref()
        .is_some_and(|config| config.history.file.is_some())
    {
        return Err("persistent editor history is available only on Unix".into());
    }
    #[cfg(all(unix, debug_assertions))]
    let cc_fixture_requested = std::env::var("OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE")
        .ok()
        .as_deref()
        == Some("300");
    #[cfg(not(all(unix, debug_assertions)))]
    let cc_fixture_requested = false;
    let controller_selected =
        cli.controller_input_name.is_some() || cli.controller_input_index.is_some();
    if controller_selected && patch.is_none() {
        return Err("an explicit controller input requires --patch".into());
    }
    if controller_selected
        && !user_config
            .as_ref()
            .is_some_and(|config| !config.mappings.is_empty())
    {
        return Err(
            "an explicit controller input requires a config with at least one mapping".into(),
        );
    }
    if patch.is_some()
        && user_config
            .as_ref()
            .is_some_and(|config| !config.mappings.is_empty())
        && cli.controller_input_name.is_none()
        && cli.controller_input_index.is_none()
        && !cc_fixture_requested
    {
        return Err("--config contains CC mappings; select an input with --controller-input-name or --controller-input-index".into());
    }
    #[cfg(not(unix))]
    if cli.controller_input_name.is_some() || cli.controller_input_index.is_some() {
        return Err("native controller input is available only on Unix".into());
    }
    if patch.is_none() && (cli.output_name.is_some() || cli.output_index.is_some()) {
        return Err("selected MIDI output requires --patch".into());
    }
    let scope_preferences = Some((
        cli.scope_port.clone(),
        cli.scope_capacity.unwrap_or(100_000),
    ));
    let mut rack = prepare_rack_with_config(&cli, user_config.as_ref())?;
    if let Some(config) = &user_config {
        #[cfg(unix)]
        if patch.is_some() {
            controller::preflight(&rack, config)?;
        }
    }
    #[cfg(unix)]
    let mut controller_ingress = if let Some(name) = &cli.controller_input_name {
        Some(controller::connect(
            name,
            None,
            &user_config
                .as_ref()
                .ok_or("controller input requires --config")?
                .mappings,
        )?)
    } else if let Some(index) = cli.controller_input_index {
        Some(controller::connect(
            "",
            Some(index),
            &user_config
                .as_ref()
                .ok_or("controller input requires --config")?
                .mappings,
        )?)
    } else {
        None
    };
    #[cfg(all(unix, debug_assertions))]
    if controller_ingress.is_none()
        && std::env::var("OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE")
            .ok()
            .as_deref()
            == Some("300")
        && let Some(config) = user_config
            .as_ref()
            .filter(|config| !config.mappings.is_empty())
    {
        controller_ingress = Some(controller::fixture(&config.mappings));
    }
    let cancellation = Arc::new(AtomicBool::new(false));
    let handler_flag = Arc::clone(&cancellation);
    ctrlc::try_set_handler(move || handler_flag.store(true, std::sync::atomic::Ordering::SeqCst))?;
    let native_sender = if cli.output_name.is_some() || cli.output_index.is_some() {
        let output = MidiOutput::new("oxurack rack-live")?;
        let (ports, names) = output_names(&output)?;
        let selected = if let Some(name) = &cli.output_name {
            playback::select_name(&names, name).map_err(io::Error::other)?
        } else {
            playback::select_index(&names, cli.output_index.unwrap_or_default())
                .map_err(io::Error::other)?
        };
        let connection = output.connect(&ports[selected], "oxurack rack-live")?;
        Some((NativeSender(connection), selected, names[selected].clone()))
    } else {
        None
    };
    #[cfg(unix)]
    let mut trace = trace::ProcessTrace::spawn(cli.trace_capacity.unwrap_or(4096))?;
    #[cfg(not(unix))]
    let mut trace = {
        let stdout = io::stdout();
        BufWriter::new(stdout.lock())
    };
    let mut startup_message = control::bounded_startup_message(
        native_sender
            .as_ref()
            .map(|(_, selected, name)| (*selected, name.as_str())),
    );
    #[cfg(unix)]
    {
        startup_message.push_str(&format!(
            "\noxurack: Unix trace capacity={} rows (reservations and unACKed commits); batch<=64; observed oldest-row deadline=500ms; stop drain<=1500ms",
            cli.trace_capacity.unwrap_or(4096)
        ));
        let mode = if io::stdin().is_terminal() {
            protocol::FrontendMode::Tty
        } else {
            protocol::FrontendMode::Pipe
        };
        let history = user_config.as_ref().map(|config| &config.history);
        let mut supervisor = match supervisor::ChildSupervisor::spawn_with_diagnostics(
            mode,
            history.map_or(1000, |settings| settings.capacity),
            if mode == protocol::FrontendMode::Tty {
                history.and_then(|settings| settings.file.clone())
            } else {
                None
            },
            ui_diagnostics::directory().as_deref(),
        ) {
            Ok(supervisor) => supervisor,
            Err(error) => return Err(map_startup_failure(error, &mut trace)),
        };
        let result = if let Some((sender, _, _)) = native_sender {
            let mut session = playback::Session::new(sender);
            control::run_supervised(
                &mut rack,
                control::SessionInit {
                    patch,
                    scope_preferences,
                },
                (Some(&mut session), &mut trace),
                &startup_message,
                &cancellation,
                &mut supervisor,
                (controller_ingress.as_mut(), user_config.as_ref()),
            )
        } else {
            control::run_supervised::<NativeSender, _>(
                &mut rack,
                control::SessionInit {
                    patch,
                    scope_preferences,
                },
                (None, &mut trace),
                &startup_message,
                &cancellation,
                &mut supervisor,
                (controller_ingress.as_mut(), user_config.as_ref()),
            )
        };
        result.map_err(|error| Box::new(SupervisedRunFailure(error)) as Box<dyn Error>)
    }
    #[cfg(not(unix))]
    {
        let stderr = io::stderr();
        let mut diagnostics = BufWriter::new(stderr.lock());
        write!(diagnostics, "{startup_message}")?;
        diagnostics.flush()?;
        let reader = input::Reader::spawn(io::stdin());
        let result = if let Some((sender, _, _)) = native_sender {
            let mut session = playback::Session::new(sender);
            control::run(
                &mut rack,
                control::SessionInit {
                    patch,
                    scope_preferences,
                },
                Some(&mut session),
                &mut trace,
                &mut diagnostics,
                reader.receiver(),
                &cancellation,
            )
        } else {
            control::run::<NativeSender, _, _>(
                &mut rack,
                control::SessionInit {
                    patch,
                    scope_preferences,
                },
                None,
                &mut trace,
                &mut diagnostics,
                reader.receiver(),
                &cancellation,
            )
        };
        let reader_result = reader.shutdown();
        control::combine_results(result, reader_result)
    }
}

pub(super) fn run_cli(cli: Cli) -> ExitCode {
    #[cfg(unix)]
    let editor_worker = cli.editor_worker.is_some();
    let outcome = run(cli);
    #[cfg(unix)]
    for warning in ui_diagnostics::finish_all() {
        let mut stderr = io::stderr().lock();
        let _ = writeln!(stderr, "oxurack: {warning}").and_then(|()| stderr.flush());
    }
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            #[cfg(unix)]
            if editor_worker {
                let message = protocol::bounded_format(
                    format_args!("oxurack: {error}"),
                    protocol::MAX_REASON,
                );
                let mut stderr = io::stderr().lock();
                let _ = writeln!(stderr, "{message}").and_then(|()| stderr.flush());
            }
            #[cfg(unix)]
            if !editor_worker {
                let mut stderr = io::stderr().lock();
                write_parent_error(error.as_ref(), &mut stderr);
            }
            #[cfg(not(unix))]
            {
                let mut stderr = io::stderr().lock();
                let _ = writeln!(stderr, "oxurack: {error}");
                let _ = stderr.flush();
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Cli {
        fn try_parse_from<I, T>(args: I) -> Result<Self, clap::Error>
        where
            I: IntoIterator<Item = T>,
            T: Into<std::ffi::OsString>,
        {
            super::super::parse_live_from(args)
        }

        fn command() -> clap::Command {
            super::super::command()
        }
    }

    #[cfg(unix)]
    #[derive(Default)]
    struct StartupCleanupTrace {
        service_calls: usize,
        force_calls: usize,
    }

    #[cfg(unix)]
    impl TraceSink for StartupCleanupTrace {
        fn reserve_batch(&mut self, _count: usize) -> Result<(), Box<dyn Error>> {
            Ok(())
        }

        fn commit_reserved(
            &mut self,
            _event: oxurack::MidiOutputEvent,
        ) -> Result<(), Box<dyn Error>> {
            Ok(())
        }

        fn release_unused(&mut self) {}

        fn flush_batch(&mut self) -> Result<(), Box<dyn Error>> {
            Ok(())
        }

        fn service(&mut self, _now: std::time::Instant) -> Result<(), Box<dyn Error>> {
            self.service_calls += 1;
            Err(io::Error::other("unique service cleanup error").into())
        }

        fn is_drained(&self) -> bool {
            false
        }

        fn force_reap(&mut self) -> Result<(), Box<dyn Error>> {
            self.force_calls += 1;
            Err(io::Error::other("unique force-reap cleanup error").into())
        }

        fn status(&self) -> String {
            "unique final helper status".to_owned()
        }
    }

    #[cfg(unix)]
    #[test]
    fn editor_startup_error_retains_primary_service_reap_and_status() {
        let mut trace = StartupCleanupTrace::default();
        let failure = trace_startup_failure_with_limit(
            Box::new(io::Error::other("primary editor startup error")),
            &mut trace,
            std::time::Duration::from_millis(3),
        );
        let detail = failure.to_string();
        assert!(detail.contains("primary editor startup error"));
        assert!(detail.contains("unique service cleanup error"));
        assert!(detail.contains("unique force-reap cleanup error"));
        assert!(detail.contains("unique final helper status"));
        assert!(trace.service_calls > 0);
        assert_eq!(trace.force_calls, 1);
    }

    #[cfg(unix)]
    #[test]
    fn startup_failure_visibility_uses_parent_writer_and_preserves_established_suppression() {
        let mut before_trace = StartupCleanupTrace::default();
        let before = map_startup_failure(
            supervisor::SpawnFailure::BeforeChild(supervisor::SupervisorFailure {
                stage: "before child",
                message: "unique before-child failure".to_owned(),
            }),
            &mut before_trace,
        );
        let mut output = Vec::new();
        write_parent_error(before.as_ref(), &mut output);
        let before_text = String::from_utf8(output.clone()).unwrap();
        assert!(before_text.contains("unique before-child failure"));
        assert!(before_text.contains("unique service cleanup error"));
        assert_eq!(before_text.lines().count(), 1);

        let mut after_trace = StartupCleanupTrace::default();
        let after = map_startup_failure(
            supervisor::SpawnFailure::AfterChild(supervisor::SupervisorFailure {
                stage: "after child",
                message: "unique after-child failure".to_owned(),
            }),
            &mut after_trace,
        );
        output.clear();
        write_parent_error(after.as_ref(), &mut output);
        let after_text = String::from_utf8(output.clone()).unwrap();
        assert!(after_text.contains("unique after-child failure"));
        assert!(after_text.contains("unique service cleanup error"));
        assert_eq!(after_text.lines().count(), 1);
        assert!(after.downcast_ref::<SupervisedRunFailure>().is_none());

        let established: Box<dyn Error> = Box::new(SupervisedRunFailure(Box::new(
            io::Error::other("unique established failure"),
        )));
        output.clear();
        write_parent_error(established.as_ref(), &mut output);
        assert!(output.is_empty());
        assert!(before_trace.service_calls > 0);
        assert_eq!(before_trace.force_calls, 1);
        assert!(after_trace.service_calls > 0);
        assert_eq!(after_trace.force_calls, 1);
    }

    #[test]
    fn cli_requires_exact_selection_and_always_accepts_scope_options() {
        assert!(Cli::try_parse_from(["rack-live", "--patch", "x"]).is_ok());
        assert!(Cli::try_parse_from(["rack-live", "--list-outputs"]).is_ok());
        assert!(Cli::try_parse_from(["rack-live", "--trace-worker", "/tmp/owned"]).is_ok());
        assert!(Cli::try_parse_from(["oxurack"]).is_ok());
        assert!(Cli::try_parse_from(["rack-live", "--patch", "x", "--output-name", ""]).is_err());
        assert!(
            Cli::try_parse_from([
                "rack-live",
                "--patch",
                "x",
                "--output-name",
                "A",
                "--output-index",
                "0"
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from(["rack-live", "--patch", "x", "--scope-port", "lfo_main.out"])
                .is_ok()
        );
        assert!(
            Cli::try_parse_from(["rack-live", "--patch", "x", "--scope-capacity", "1"]).is_ok()
        );
        for value in ["1", "65536"] {
            assert!(
                Cli::try_parse_from(["rack-live", "--patch", "x", "--trace-capacity", value])
                    .is_ok()
            );
        }
        for value in ["0", "65537", "many"] {
            assert!(
                Cli::try_parse_from(["rack-live", "--patch", "x", "--trace-capacity", value])
                    .is_err()
            );
        }
        assert!(
            Cli::try_parse_from(["rack-live", "--list-outputs", "--trace-capacity", "1"]).is_err()
        );
        assert!(
            Cli::try_parse_from([
                "rack-live",
                "--patch",
                "x",
                "--scope-view",
                "--scope-port",
                "lfo_main.out",
                "--scope-capacity",
                "1"
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "rack-live",
                "--patch",
                "x",
                "--scope-view",
                "--scope-capacity",
                "0"
            ])
            .is_err()
        );
        assert!(Cli::try_parse_from(["rack-live", "--list-outputs", "--scope-view"]).is_err());
        Cli::command().debug_assert();
    }

    #[test]
    fn prepare_rack_enables_scope_by_default_and_honors_capacity_and_selectors() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/patches/turing-machine-lfo.ron");
        let plain =
            Cli::try_parse_from(["rack-live", "--patch", fixture.to_str().unwrap()]).unwrap();
        let rack = prepare_rack(&plain).unwrap();
        let capture = rack.scope().unwrap();
        assert!(capture.selectors().is_empty());
        assert_eq!(capture.capacity(), 100_000);

        let selected = Cli::try_parse_from([
            "rack-live",
            "--patch",
            fixture.to_str().unwrap(),
            "--scope-port",
            "lfo_main.bipolar_out",
            "--scope-capacity",
            "16",
        ])
        .unwrap();
        let rack = prepare_rack(&selected).unwrap();
        let capture = rack.scope().unwrap();
        assert_eq!(capture.capacity(), 16);
        assert_eq!(capture.selectors()[0].module, "lfo_main");
        assert_eq!(capture.selectors()[0].port, "bipolar_out");
    }
}
