//! TM App Manager — desktop entry point.
//!
//! The module tree lives in the library target (`tm_app_desktop`); this file only
//! configures the window and launches it. Styles ship through `custom_head`
//! because the renderer never lifts rsx `head` into the served document.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::LaunchBuilder;
use directories::BaseDirs;
use std::path::PathBuf;

use tm_app_desktop::App;

/// WebView storage lives beside Core's data, mirroring `NativePlatform::data_dir`.
fn data_dir() -> PathBuf {
    match BaseDirs::new() {
        Some(dirs) => dirs.data_local_dir().join("tm-app-manager"),
        None => PathBuf::from("tm-app-manager-data"),
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let data_dir = data_dir();
    std::fs::create_dir_all(&data_dir).ok();

    let cfg = Config::new()
        .with_window(
            WindowBuilder::new()
                .with_title("TM App Manager")
                .with_inner_size(LogicalSize::new(1280.0, 800.0))
                .with_min_inner_size(LogicalSize::new(1024.0, 600.0))
                .with_resizable(true)
                .with_decorations(true),
        )
        .with_data_directory(data_dir)
        .with_custom_head(format!("<style>{}</style>", include_str!("../assets/app.css")));

    LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}
