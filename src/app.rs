use eframe::egui;
use egui::{Color32, Pos2, Rect, Vec2};
use crate::{capture, selection, overlay, clipboard, export};
pub struct App {
    desktop: capture::Desktop,
    position_attempts: u8,
    textures: Vec<(egui::TextureHandle, [u32; 4])>,
    start: Option<Pos2>,
    end: Option<Pos2>,
    status: String,
    positioned: bool,
    saving: Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>>,
}
impl App {
    pub fn new(desktop: capture::Desktop) -> Self {
        Self { desktop, position_attempts: 0, textures: Vec::new(), start: None, end: None, status: "Drag to select".into(), positioned: false, saving: None }
    }
    fn bounds(&self, area: Rect) -> Option<selection::PixelRect> {
        selection::pixels(self.start?, self.end?, area, self.desktop.pixels.width(), self.desktop.pixels.height())
    }
    fn crop(&self, area: Rect) -> Result<image::RgbaImage, String> {
        let r = self.bounds(area).ok_or("Select an area first")?;
        let stride = self.desktop.pixels.width() as usize * 4;
        let row_bytes = r.w as usize * 4;
        let len = row_bytes.checked_mul(r.h as usize).ok_or("Selection size overflow")?;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(len).map_err(|_| "Not enough memory for selected area")?;
        for y in r.y..r.y+r.h {
            let start = y as usize * stride + r.x as usize * 4;
            bytes.extend_from_slice(&self.desktop.pixels.as_raw()[start..start+row_bytes]);
        }
        image::RgbaImage::from_raw(r.w,r.h,bytes).ok_or_else(|| "Invalid selection buffer".into())
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if let Some(rx) = &self.saving {
            match rx.try_recv() {
                Ok(Ok(path)) => { self.status = if path.as_os_str().is_empty() { "Copied".into() } else { format!("Saved: {}", path.display()) }; self.saving = None; }
                Ok(Err(e)) => { self.status = e; self.saving = None; }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { self.status = "Screenshot worker stopped".into(); self.saving = None; }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.saving.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else {
                return;
            }
        }
        if !self.positioned {
            self.positioned = crate::platform::position(frame, &self.desktop);
            if !self.positioned {
                self.position_attempts += 1;
                if self.position_attempts >= 3 {
                    crate::platform::show_error("Cannot position capture overlay accurately.");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                }
                return;
            }
            ctx.request_repaint();
            return;
        }
        if self.saving.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {ctx.send_viewport_cmd(egui::ViewportCommand::Close); return;}
        if self.textures.is_empty() {
            let p = &self.desktop.pixels;
            let limit = ctx.input(|i| i.raw.max_texture_side.unwrap_or(2048)).clamp(1, 4096) as u32;
            for y in (0..p.height()).step_by(limit as usize) {
                for x in (0..p.width()).step_by(limit as usize) {
                    let w = limit.min(p.width()-x);
                    let h = limit.min(p.height()-y);
                    // Build egui's pixel buffer directly. Avoid an intermediate
                    // cropped RgbaImage plus a second full tile copy.
                    let mut pixels = Vec::new();
                    if pixels.try_reserve_exact((w as usize) * (h as usize)).is_err() {
                        self.textures.clear();
                        crate::platform::show_error("Not enough memory for screenshot preview.");
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        return;
                    }
                    for row in y..y+h {
                        let start = ((row as usize) * (p.width() as usize) + x as usize) * 4;
                        let end = start + (w as usize) * 4;
                        for rgba in p.as_raw()[start..end].chunks_exact(4) {
                            pixels.push(Color32::from_rgba_unmultiplied(rgba[0],rgba[1],rgba[2],rgba[3]));
                        }
                    }
                    let image = egui::ColorImage { size: [w as usize,h as usize], pixels };
                    let tex = ctx.load_texture(format!("desktop-{x}-{y}"),image,egui::TextureOptions::NEAREST);
                    self.textures.push((tex,[x,y,w,h]));
                }
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx,|ui|{
            let area = ui.max_rect();
            if !area.is_finite() || area.width() <= 0.0 || area.height() <= 0.0 { return; }
            let response = ui.allocate_rect(area,egui::Sense::drag());
            let painter = ui.painter();
            let sx = area.width()/self.desktop.pixels.width() as f32;
            let sy = area.height()/self.desktop.pixels.height() as f32;
            for (tex, [x,y,w,h]) in &self.textures {
                let min = area.min + Vec2::new(*x as f32*sx,*y as f32*sy);
                let max = area.min + Vec2::new((*x+*w) as f32*sx,(*y+*h) as f32*sy);
                painter.image(tex.id(),Rect::from_min_max(min,max),Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::WHITE);
            }
            if self.saving.is_none() && response.drag_started_by(egui::PointerButton::Primary) {
                self.start = ctx.input(|i| i.pointer.press_origin());
                self.end = response.interact_pointer_pos();
            }
            if self.saving.is_none() && (response.dragged_by(egui::PointerButton::Primary) || response.drag_stopped_by(egui::PointerButton::Primary)) {self.end = response.interact_pointer_pos().or(self.end).map(|p| Pos2::new(p.x.clamp(area.min.x,area.max.x),p.y.clamp(area.min.y,area.max.y)));}
            overlay::paint(painter, area, self.start.zip(self.end), self.bounds(area));
            let mut cancel = false;
            let mut save=ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL,egui::Key::S));
            let mut copy=ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL,egui::Key::C));
            egui::Area::new(egui::Id::new("tools")).anchor(egui::Align2::CENTER_TOP,Vec2::new(0.,12.)).show(ctx,|ui|{
                egui::Frame::popup(ui.style()).show(ui,|ui|{ui.horizontal(|ui|{
                    ui.label("OpenShotter");
                    save |= ui.add_enabled(self.saving.is_none() && self.bounds(area).is_some(),egui::Button::new("Save PNG (Ctrl+S)")).clicked();
                    copy |= ui.add_enabled(self.saving.is_none() && self.bounds(area).is_some(),egui::Button::new("Copy (Ctrl+C)")).clicked();
                    if ui.add_enabled(self.saving.is_none(), egui::Button::new("Cancel")).clicked(){cancel = true;}
                    ui.add(egui::Label::new(&self.status).truncate()).on_hover_text(&self.status);
                });});
            });
            if cancel {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            if (save || copy) && self.saving.is_none() {
                match self.crop(area) {
                Ok(img) => {
                    let (tx, rx) = std::sync::mpsc::channel();
                    self.saving = Some(rx);
                    self.status = if save { "Saving...".into() } else { "Copying...".into() };
                    let repaint = ctx.clone();
                    let worker = std::thread::Builder::new().name("screenshot-export".into()).spawn(move || {
                        let result = if save {
                            export::save_png(&img).map_err(|e| e.to_string())
                        } else {
                            clipboard::copy_image(img).map(|()| std::path::PathBuf::new()).map_err(|e| e.to_string())
                        };
                        let _ = tx.send(result);
                        repaint.request_repaint();
                    });
                    if let Err(e) = worker {
                        self.saving = None;
                        self.status = format!("Cannot start screenshot worker: {e}");
                    }
                }
                Err(e) => self.status = e,
                }
            }
        });
    }
}
