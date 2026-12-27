use eframe::egui::{self, Color32, Pos2, Rect};
use crate::selection::PixelRect;
pub fn paint(painter: &egui::Painter, area: Rect, points: Option<(Pos2,Pos2)>, bounds: Option<PixelRect>) {
            let shade = Color32::from_black_alpha(140);
            if let Some((a,b)) = points.filter(|(a,b)| a.x.is_finite() && a.y.is_finite() && b.x.is_finite() && b.y.is_finite()) {
                let clamp = |p: Pos2| Pos2::new(p.x.clamp(area.min.x,area.max.x),p.y.clamp(area.min.y,area.max.y));
                let r = Rect::from_two_pos(clamp(a),clamp(b));
                for q in [Rect::from_min_max(area.min,Pos2::new(area.max.x,r.min.y)),Rect::from_min_max(Pos2::new(area.min.x,r.max.y),area.max),Rect::from_min_max(Pos2::new(area.min.x,r.min.y),Pos2::new(r.min.x,r.max.y)),Rect::from_min_max(Pos2::new(r.max.x,r.min.y),Pos2::new(area.max.x,r.max.y))] {painter.rect_filled(q,0.,shade);}
                painter.rect_stroke(r,0.,egui::Stroke::new(1.0_f32,Color32::WHITE),egui::StrokeKind::Inside);
                if let Some(bounds)=bounds {
                    painter.text(r.min,egui::Align2::LEFT_BOTTOM,format!("{} × {}",bounds.w,bounds.h),egui::FontId::monospace(14.),Color32::WHITE);
                }
            } else {painter.rect_filled(area,0.,shade);}

}
