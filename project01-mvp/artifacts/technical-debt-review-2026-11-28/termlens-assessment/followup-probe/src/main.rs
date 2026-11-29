//! Assessment-only exec adapter. All terminal/pipe handles remain real OS handles.
use nix::{
    sys::termios::tcgetattr,
    unistd::{getpgrp, getsid, ttyname},
};
use std::{
    fs::{self, OpenOptions},
    os::{fd::AsFd, unix::process::CommandExt},
    process::{Command, Stdio},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let metadata = args.next().ok_or("missing metadata path")?;
    let fifo = args.next().ok_or("missing MIDI fifo")?;
    let program = args.next().ok_or("missing compiled product path")?;
    let stdin = std::io::stdin();
    fs::write(
        metadata,
        serde_json::to_vec_pretty(&serde_json::json!({
            "pid": std::process::id(), "sid": getsid(None)?.as_raw(), "pgid": getpgrp().as_raw(),
            "tty": ttyname(stdin.as_fd())?, "termios": format!("{:?}", tcgetattr(stdin.as_fd())?),
        }))?,
    )?;
    let output = OpenOptions::new().write(true).open(fifo)?;
    Err(Command::new(program)
        .args(args)
        .stdout(Stdio::from(output))
        .exec()
        .into())
}
