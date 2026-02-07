#![allow(dead_code)]

mod application;
mod accessibility;
mod collector;
mod config;
mod model;
mod shortcuts;
mod ui;
mod util;
mod window;

fn main() -> gtk4::glib::ExitCode {
    env_logger::init();

    let app = application::ProcwatchApplication::new();

    // Parse CLI args for initial tab
    let args: Vec<String> = std::env::args().collect();
    let initial_tab = parse_initial_tab(&args);
    if let Some(tab) = initial_tab {
        app.set_initial_tab(tab);
    }

    app.run_with_args_filtered(&args)
}

fn parse_initial_tab(args: &[String]) -> Option<u32> {
    for arg in args.iter().skip(1) {
        match arg.as_str() {
            "-s" | "--system" => return Some(0),
            "-p" | "--processes" => return Some(1),
            "-r" | "--resources" => return Some(2),
            "-f" | "--filesystems" => return Some(3),
            _ => {}
        }
    }
    None
}
