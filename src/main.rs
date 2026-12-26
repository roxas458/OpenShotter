#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod capture;
mod selection;
mod platform;
mod overlay;
mod clipboard;
mod export;
use eframe::egui;

fn main() -> eframe::Result<()> {
    if !platform::init_dpi() {
        platform::show_error("Per-monitor DPI awareness could not be enabled. Screen coordinates may be inaccurate.");
    }
    let desktop = match capture::capture() {
        Ok(d) => d,
        Err(e) => { platform::show_error(&format!("Capture failed: {e}")); return Ok(()); }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false).with_always_on_top()
            .with_position([desktop.x as f32, desktop.y as f32])
            .with_inner_size([desktop.pixels.width() as f32, desktop.pixels.height() as f32]),
        ..Default::default()
    };
    eframe::run_native("OpenShotter", options, Box::new(move |_| Ok(Box::new(app::App::new(desktop)))))
}
