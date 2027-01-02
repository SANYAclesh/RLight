#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
#[cfg(windows)]
mod tray;
mod win;

fn main() -> eframe::Result<()> {
    app::run()
}
