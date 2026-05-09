// src/main.rs
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;

use crate::gui::adapter::EguiApp;

mod app;
mod core;
mod gui;
mod runtime;
mod streamlink;

#[tokio::main]
async fn main() {
    // let options = eframe::NativeOptions::default();
    let options = eframe::NativeOptions { 
        viewport: egui::ViewportBuilder::default()
        .with_inner_size([380.0, 275.0])
        .with_min_inner_size([380.0, 275.0])
        .with_max_inner_size([380.0, 275.0])
        .with_title("Streamlink GUI"),
        ..Default::default()
    };
    eframe::run_native(
        "Streamlink GUI",
        options,
        Box::new(|cc| Ok(Box::new(EguiApp::new(cc)))),
    )
    .unwrap();
}
