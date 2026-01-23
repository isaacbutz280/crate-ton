#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![cfg(not(target_arch = "wasm32"))] // Compile this file only for native targets

use crate_ton::FertilityApp;

// When compiling natively:
fn main() -> eframe::Result<()> {
    // Log to stdout (if you run with `RUST_LOG=debug`).
    env_logger::init();
    log::debug!("Starting Crate-Ton Fertility Tracker");

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Crate-Ton Fertility Tracker",
        native_options,
        Box::new(|cc| Box::new(FertilityApp::new(cc))),
    )
}
