//! Assessment-only exec adapter: preserve PTY stdin/stderr, isolate MIDI stdout.
use std::{
    fs::File,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let stdout_path = args.next().ok_or("missing owned stdout path")?;
    let program = args.next().ok_or("missing compiled product path")?;
    let error = Command::new(program)
        .args(args)
        .stdout(Stdio::from(File::create_new(stdout_path)?))
        .exec();
    Err(error.into())
}
