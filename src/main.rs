#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod capture;
mod selection;
mod platform;
mod overlay;
mod clipboard;
mod export;
mod config;
#[cfg(windows)]
mod tray;
use eframe::egui;

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--settings") {
        #[cfg(windows)]
        let _settings_instance = match platform::Instance::acquire("Local\\OpenShotter.Settings") {
            Ok(Some(instance)) => instance,
            Ok(None) => return Ok(()),
            Err(e) => { platform::show_error(&e.to_string()); return Ok(()); }
        };
        if let Err(e) = config::choose() { platform::show_error(&e.to_string()); }
        return Ok(());
    }
    if !platform::init_dpi() {
        platform::show_error("Per-monitor DPI awareness could not be enabled. Screen coordinates may be inaccurate.");
    }
    #[cfg(windows)]
    if !std::env::args().any(|arg| arg == "--capture") {
        if let Err(e) = tray::run() { platform::show_error(&format!("Tray failed: {e}")); }
        return Ok(());
    }
    #[cfg(windows)]
    let _capture_instance = match platform::Instance::acquire("Local\\OpenShotter.Capture") {
        Ok(Some(instance)) => instance,
        Ok(None) => return Ok(()),
        Err(e) => { platform::show_error(&e.to_string()); return Ok(()); }
    };
    let desktop = match capture::capture() {
        Ok(d) => d,
        Err(e) => { platform::show_error(&format!("Capture failed: {e}")); return Ok(()); }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false).with_always_on_top().with_resizable(false)
            .with_position([desktop.x as f32, desktop.y as f32])
            .with_inner_size([desktop.pixels.width() as f32, desktop.pixels.height() as f32]),
        ..Default::default()
    };
    let result = eframe::run_native("OpenShotter", options, Box::new(move |_| Ok(Box::new(app::App::new(desktop)))));
    if let Err(ref e) = result { platform::show_error(&format!("Cannot open capture window: {e}")); }
    result
}
