use eframe::egui;
use egui::{Color32, Pos2, Rect, Vec2};
use crate::{capture, selection, overlay, clipboard, export};
pub struct App {
    desktop: capture::Desktop,
    texture: Option<egui::TextureHandle>,
    start: Option<Pos2>,
    end: Option<Pos2>,
    clipboard: clipboard::Clipboard,
    status: String,
    positioned: bool,
}
impl App {
    pub fn new(desktop: capture::Desktop) -> Self {
        Self { desktop, texture: None, start: None, end: None, clipboard: clipboard::Clipboard::default(), status: "Drag to select".into(), positioned: false }
    }
    fn bounds(&self, area: Rect) -> Option<selection::PixelRect> {
        selection::pixels(self.start?, self.end?, area, self.desktop.pixels.width(), self.desktop.pixels.height())
    }
    fn crop(&self, area: Rect) -> Option<image::RgbaImage> {
        let r = self.bounds(area)?;
        Some(image::imageops::crop_imm(&self.desktop.pixels,r.x,r.y,r.w,r.h).to_image())
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !self.positioned {
            self.positioned = crate::platform::position(frame, &self.desktop);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
        let tex = self.texture.get_or_insert_with(|| {
            let p = &self.desktop.pixels;
            ctx.load_texture("desktop",egui::ColorImage::from_rgba_unmultiplied([p.width() as usize,p.height() as usize],p.as_raw()),egui::TextureOptions::LINEAR)
        }).id();
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx,|ui|{
            let area = ui.max_rect();
            let response = ui.allocate_rect(area,egui::Sense::drag());
            let painter = ui.painter();
            painter.image(tex,area,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::WHITE);
            if response.drag_started() {
                self.start = ctx.input(|i| i.pointer.press_origin());
                self.end = response.interact_pointer_pos();
            }
            if response.dragged() || response.drag_stopped() {self.end = response.interact_pointer_pos().or(self.end).map(|p| p.clamp(area.min,area.max));}
            overlay::paint(painter, area, self.start.zip(self.end), self.bounds(area));
            let mut save=ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL,egui::Key::S));
            let mut copy=ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL,egui::Key::C));
            egui::Area::new(egui::Id::new("tools")).anchor(egui::Align2::CENTER_TOP,Vec2::new(0.,12.)).show(ctx,|ui|{
                egui::Frame::popup(ui.style()).show(ui,|ui|{ui.horizontal(|ui|{
                    ui.label("OpenShotter");
                    save |= ui.add_enabled(self.bounds(area).is_some(),egui::Button::new("Save PNG (Ctrl+S)")).clicked();
                    copy |= ui.add_enabled(self.bounds(area).is_some(),egui::Button::new("Copy (Ctrl+C)")).clicked();
                    if ui.button("Cancel").clicked(){ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                    ui.label(&self.status);
                });});
            });
            if save || copy {
                if let Some(img)=self.crop(area) {
                    if save {
                        self.status = match export::save_png(&img) {
                            Ok(true) => "Saved".into(),
                            Ok(false) => "Save cancelled".into(),
                            Err(e) => e.to_string(),
                        };
                    } else {
                        self.status = match self.clipboard.copy(img) {
                            Ok(()) => "Copied".into(),
                            Err(e) => e.to_string(),
                        };
                    }
                } else {self.status="Select an area first".into();}
            }
        });
    }
}
