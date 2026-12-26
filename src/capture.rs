use image::RgbaImage;
pub struct Desktop { pub pixels: RgbaImage, pub x: i32, pub y: i32 }
pub fn capture() -> Result<Desktop, Box<dyn std::error::Error>> {
    let screens = screenshots::Screen::all()?;
    let x = screens.iter().map(|s| s.display_info.x).min().ok_or("No displays")?;
    let y = screens.iter().map(|s| s.display_info.y).min().ok_or("No displays")?;
    let mut frames = Vec::new();
    let (mut w, mut h) = (0u32, 0u32);
    for s in screens {
        let dx = (s.display_info.x - x) as u32;
        let dy = (s.display_info.y - y) as u32;
        let img = s.capture()?;
        w = w.max(dx.checked_add(img.width()).ok_or("Width overflow")?);
        h = h.max(dy.checked_add(img.height()).ok_or("Height overflow")?);
        frames.push((dx, dy, img));
    }
    if u64::from(w)*u64::from(h) > 100_000_000 { return Err("Desktop too large".into()); }
    let mut pixels = RgbaImage::new(w,h);
    for (dx,dy,img) in frames {
        let frame = RgbaImage::from_raw(img.width(),img.height(),img.into_raw()).ok_or("Invalid capture")?;
        image::imageops::overlay(&mut pixels,&frame,i64::from(dx),i64::from(dy));
    }
    Ok(Desktop { pixels,x,y })
}
