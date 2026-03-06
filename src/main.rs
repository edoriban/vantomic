#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod models;
mod notifications;
mod persistence;
mod theme;
mod ui;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("Failed to load icon");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 500.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("vantomic")
            .with_icon(Arc::new(icon)),
        ..Default::default()
    };

    eframe::run_native(
        "vantomic",
        options,
        Box::new(|_cc| Ok(Box::new(app::VantomicApp::default()))),
    )
}
