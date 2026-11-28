#[path = "app/mod.rs"]
mod app;

fn main() -> std::process::ExitCode {
    app::run()
}
