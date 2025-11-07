#![windows_subsystem = "windows"]

mod app;
mod gui;
mod logic;

use eframe::{NativeOptions, Result};

fn main() -> Result<()> {
    let native_options = NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(|_cc| Box::new(app::MyApp::default())),
    )
}
