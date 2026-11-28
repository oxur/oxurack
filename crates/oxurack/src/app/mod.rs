mod finite;
mod live;
pub(super) mod playback;
pub(super) mod workbench;

pub fn run() -> std::process::ExitCode {
    let mut args = std::env::args_os().skip(1).peekable();
    if args.peek().is_some_and(|arg| arg == "run") {
        args.next();
        finite::run_from_args(args)
    } else {
        live::run_from_args(args)
    }
}
