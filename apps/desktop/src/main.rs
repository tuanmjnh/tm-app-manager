#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(err) = tm_app_desktop::run() {
        eprintln!("TM App Manager: {err}");
        std::process::exit(1);
    }
}
