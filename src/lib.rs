//! # Crate-Ton Fertility Tracker
//!
//! This is a fertility tracker application built with Rust and egui.
//! It can be run as a native application or as a web app.

// Export the app for the binary to use
pub use app::FertilityApp;

mod app;
mod data;

// PERF: Investigate if there is a more efficient way to handle wasm32-specific code
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::spawn_local;

/// This is the entry-point for the web app.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start() {
    // Redirect `log` message to `console.log` and friends:
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();
    log::debug!("Starting Crate-Ton Fertility Tracker (WASM)");

    let web_options = eframe::WebOptions::default();

    spawn_local(async {
        eframe::WebRunner::new()
            .start(
                "the_canvas_id", // hardcode it
                web_options,
                Box::new(|cc| Box::new(app::FertilityApp::new(cc))),
            )
            .await
            .expect("failed to start eframe");
    });
}