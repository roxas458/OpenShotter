use eframe::egui::{Pos2, Rect};

#[derive(Debug, PartialEq, Eq)]
pub struct PixelRect { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }

pub fn pixels(a: Pos2, b: Pos2, area: Rect, w: u32, h: u32) -> Option<PixelRect> {
    if w == 0 || h == 0 || !area.width().is_finite() || !area.height().is_finite() || !area.is_finite() || area.width() <= 0. || area.height() <= 0. || !a.x.is_finite() || !a.y.is_finite() || !b.x.is_finite() || !b.y.is_finite() || a.x == b.x || a.y == b.y { return None; }
    let r = Rect::from_two_pos(a,b).intersect(area);
    if r.width() <= 0. || r.height() <= 0. { return None; }
    let x = |v: f32| ((v-area.min.x)/area.width()*w as f32).clamp(0.,w as f32);
    let y = |v: f32| ((v-area.min.y)/area.height()*h as f32).clamp(0.,h as f32);
    let (l,t,r,b)=(x(r.min.x).floor() as u32,y(r.min.y).floor() as u32,x(r.max.x).ceil() as u32,y(r.max.y).ceil() as u32);
    let (l,t,r,b) = (l.min(w), t.min(h), r.min(w), b.min(h));
    if r<=l || b<=t { return None; }
    Some(PixelRect{x:l,y:t,w:r-l,h:b-t})
}
#[cfg(test)]
mod tests {
    use super::*;
    fn p(x:f32,y:f32)->Pos2 {Pos2::new(x,y)}
    fn area()->Rect {Rect::from_min_max(p(-100.,0.),p(100.,100.))}
    #[test] fn reverse_scaled() {assert_eq!(pixels(p(50.,50.),p(-50.,10.),area(),400,200),Some(PixelRect{x:100,y:20,w:200,h:80}));}
    #[test] fn clipped() {assert_eq!(pixels(p(-200.,-20.),p(0.,50.),area(),400,200),Some(PixelRect{x:0,y:0,w:200,h:100}));}
    #[test] fn empty() {assert_eq!(pixels(p(0.,0.),p(0.,50.),area(),400,200),None);}
    #[test] fn outside() {assert_eq!(pixels(p(110.,10.),p(150.,50.),area(),400,200),None);}
    #[test] fn full_desktop() {assert_eq!(pixels(p(-100.,0.),p(100.,100.),area(),7680,2160),Some(PixelRect{x:0,y:0,w:7680,h:2160}));}
    #[test] fn fractional_scale() {let a=Rect::from_min_max(p(0.,0.),p(100.,100.));assert_eq!(pixels(p(10.,10.),p(20.,20.),a,150,150),Some(PixelRect{x:15,y:15,w:15,h:15}));}
    #[test] fn invalid_input() {assert_eq!(pixels(p(f32::NAN,0.),p(10.,10.),area(),400,200),None);}
    #[test] fn overflow_area() { let a = Rect::from_min_max(p(-f32::MAX,0.),p(f32::MAX,100.)); assert_eq!(pixels(p(0.,10.),p(50.,50.),a,400,200),None); }
    #[test] fn zero_image() {assert_eq!(pixels(p(-50.,10.),p(50.,50.),area(),0,200),None);}
}
