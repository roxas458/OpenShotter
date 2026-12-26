use eframe::egui::{self, Color32, Pos2, Rect};
use crate::selection::PixelRect;
pub fn paint(painter: &egui::Painter, area: Rect, points: Option<(Pos2,Pos2)>, bounds: Option<PixelRect>) {
            let shade = Color32::from_black_alpha(140);
            if let Some((a,b)) = points {
                let r = Rect::from_two_pos(a.clamp(area.min,area.max),b.clamp(area.min,area.max));
                for q in [Rect::from_min_max(area.min,Pos2::new(area.max.x,r.min.y)),Rect::from_min_max(Pos2::new(area.min.x,r.max.y),area.max),Rect::from_min_max(Pos2::new(area.min.x,r.min.y),Pos2::new(r.min.x,r.max.y)),Rect::from_min_max(Pos2::new(r.max.x,r.min.y),Pos2::new(area.max.x,r.max.y))] {painter.rect_filled(q,0.,shade);}
                painter.rect_stroke(r,0.,egui::Stroke::new(1.,Color32::WHITE),egui::StrokeKind::Inside);
                if let Some(bounds)=bounds {
                    painter.text(r.min,egui::Align2::LEFT_BOTTOM,format!("{} × {}",bounds.w,bounds.h),egui::FontId::monospace(14.),Color32::WHITE);
                }
            } else {painter.rect_filled(area,0.,shade);}

}
