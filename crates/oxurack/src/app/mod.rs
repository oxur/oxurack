mod finite;
mod live;
#[cfg(test)]
#[path = "../../tests/support/midi_oracle.rs"]
pub(super) mod oracle;
pub(super) mod playback;
pub(super) mod workbench;

use clap::{Parser, Subcommand};
use std::ffi::OsString;

#[derive(Debug, Parser)]
#[command(name = "oxurack", about = "An interactive MIDI rack and finite runner")]
#[command(args_conflicts_with_subcommands = true)]
#[command(group(clap::ArgGroup::new("output-selection").args(["output_name", "output_index"]).multiple(false)))]
#[command(group(clap::ArgGroup::new("controller-selection").args(["controller_input_name", "controller_input_index"]).multiple(false)))]
struct Cli {
    #[command(flatten)]
    live: live::Cli,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run the finite seeded patch and export or play its MIDI output.
    Run(finite::Cli),
}

#[cfg(test)]
fn command() -> clap::Command {
    use clap::CommandFactory;
    Cli::command()
}

#[cfg(test)]
fn parse_live_from<I, T>(args: I) -> Result<live::Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let argv = args.into_iter().map(Into::into).collect::<Vec<_>>();
    let parsed = Cli::try_parse_from(argv)?;
    if parsed.command.is_some() {
        return Err(clap::Error::raw(
            clap::error::ErrorKind::InvalidSubcommand,
            "expected the default live command",
        ));
    }
    Ok(parsed.live)
}

#[cfg(test)]
fn parse_finite_from<I, T>(args: I) -> Result<finite::Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let mut args = args.into_iter();
    let _program = args.next();
    let mut argv = vec![OsString::from("oxurack"), OsString::from("run")];
    argv.extend(args.map(Into::into));
    let parsed = Cli::try_parse_from(argv)?;
    match parsed.command {
        Some(Command::Run(cli)) => Ok(cli),
        None => Err(clap::Error::raw(
            clap::error::ErrorKind::MissingSubcommand,
            "expected the run subcommand",
        )),
    }
}

pub fn run() -> std::process::ExitCode {
    let cli = match Cli::try_parse_from(
        std::iter::once(OsString::from("oxurack")).chain(std::env::args_os().skip(1)),
    ) {
        Ok(cli) => cli,
        Err(error) => {
            let code = error.exit_code();
            let _ = error.print();
            return std::process::ExitCode::from(code as u8);
        }
    };
    match cli.command {
        Some(Command::Run(run)) => finite::run_cli(run),
        None => live::run_cli(cli.live),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, error::ErrorKind};

    #[test]
    fn root_cli_builds_and_help_errors_use_the_run_namespace() {
        Cli::command().debug_assert();
        let root_help = Cli::try_parse_from(["oxurack", "--help"]).unwrap_err();
        assert_eq!(root_help.kind(), ErrorKind::DisplayHelp);
        assert!(root_help.to_string().contains("Usage: oxurack"));
        assert!(root_help.to_string().contains("run"));

        let run_help = Cli::try_parse_from(["oxurack", "run", "--help"]).unwrap_err();
        assert_eq!(run_help.kind(), ErrorKind::DisplayHelp);
        assert!(run_help.to_string().contains("Usage: oxurack run"));

        let mixed = Cli::try_parse_from([
            "oxurack",
            "--patch",
            "unused.ron",
            "run",
            "--patch",
            "unused.ron",
            "--samples",
            "1",
        ])
        .expect_err("root live options must not leak into the run command");
        assert_eq!(mixed.kind(), ErrorKind::ArgumentConflict);
    }
}
