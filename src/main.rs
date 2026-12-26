#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod capture;
mod selection;
mod platform;
use eframe::egui;
use egui::{Color32, Pos2, Rect, Vec2};
use std::borrow::Cow;
struct App {
    desktop: capture::Desktop,
    texture: Option<egui::TextureHandle>,
    start: Option<Pos2>,
    end: Option<Pos2>,
    clipboard: Option<arboard::Clipboard>,
    status: String,
}
impl App {
    fn bounds(&self, area: Rect) -> Option<selection::PixelRect> {
        selection::pixels(self.start?, self.end?, area, self.desktop.pixels.width(), self.desktop.pixels.height())
    }
    fn crop(&self, area: Rect) -> Option<image::RgbaImage> {
        let r = self.bounds(area)?;
        Some(image::imageops::crop_imm(&self.desktop.pixels,r.x,r.y,r.w,r.h).to_image())
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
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
            let shade = Color32::from_black_alpha(140);
            if let (Some(a),Some(b)) = (self.start,self.end) {
                let r = Rect::from_two_pos(a.clamp(area.min,area.max),b.clamp(area.min,area.max));
                for q in [Rect::from_min_max(area.min,Pos2::new(area.max.x,r.min.y)),Rect::from_min_max(Pos2::new(area.min.x,r.max.y),area.max),Rect::from_min_max(Pos2::new(area.min.x,r.min.y),Pos2::new(r.min.x,r.max.y)),Rect::from_min_max(Pos2::new(r.max.x,r.min.y),Pos2::new(area.max.x,r.max.y))] {painter.rect_filled(q,0.,shade);}
                painter.rect_stroke(r,0.,egui::Stroke::new(1.,Color32::WHITE),egui::StrokeKind::Inside);
                if let Some(bounds)=self.bounds(area) {
                    painter.text(r.min,egui::Align2::LEFT_BOTTOM,format!("{} × {}",bounds.w,bounds.h),egui::FontId::monospace(14.),Color32::WHITE);
                }
            } else {painter.rect_filled(area,0.,shade);}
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
                        if let Some(path)=rfd::FileDialog::new().add_filter("PNG",&["png"]).set_file_name("screenshot.png").save_file(){
                            self.status=match img.save_with_format(path,image::ImageFormat::Png){Ok(())=>"Saved".into(),Err(e)=>e.to_string()};
                        }
                    } else {
                        let result=(|| {
                            if self.clipboard.is_none(){self.clipboard=Some(arboard::Clipboard::new()?);}
                            self.clipboard.as_mut().unwrap().set_image(arboard::ImageData{width:img.width() as usize,height:img.height() as usize,bytes:Cow::Owned(img.into_raw())})
                        })();
                        self.status=match result{Ok(())=>"Copied".into(),Err(e)=>e.to_string()};
                    }
                } else {self.status="Select an area first".into();}
            }
        });
    }
}
fn main()->eframe::Result<()> {
    if !platform::init_dpi() {
        platform::show_error("Per-monitor DPI awareness could not be enabled. Screen coordinates may be inaccurate.");
    }
    let desktop=match capture::capture(){Ok(d)=>d,Err(e)=>{platform::show_error(&format!("Capture failed: {e}"));return Ok(());}};
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_decorations(false).with_always_on_top().with_position([desktop.x as f32,desktop.y as f32]).with_inner_size([desktop.pixels.width() as f32,desktop.pixels.height() as f32]),..Default::default()};
    eframe::run_native("OpenShotter",options,Box::new(move |_|Ok(Box::new(App{desktop,texture:None,start:None,end:None,clipboard:None,status:"Drag to select".into()}))))
}
