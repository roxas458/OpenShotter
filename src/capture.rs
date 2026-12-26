use image::{GenericImage, RgbaImage};

pub struct Desktop {
    pub pixels: RgbaImage,
    pub x: i32,
    pub y: i32,
}

pub fn capture() -> Result<Desktop, Box<dyn std::error::Error>> {
    let screens = screenshots::Screen::all()?;
    let x = screens.iter().map(|s| s.display_info.x).min().ok_or("No displays")?;
    let y = screens.iter().map(|s| s.display_info.y).min().ok_or("No displays")?;
    let mut frames = Vec::new();
    let (mut w, mut h) = (0u32, 0u32);
    let mut total = 0u64;
    for s in screens {
        let dx = u32::try_from(i64::from(s.display_info.x) - i64::from(x))?;
        let dy = u32::try_from(i64::from(s.display_info.y) - i64::from(y))?;
        let img = s.capture()?;
        w = w.max(dx.checked_add(img.width()).ok_or("Width overflow")?);
        h = h.max(dy.checked_add(img.height()).ok_or("Height overflow")?);
        total = total.checked_add(u64::from(img.width()) * u64::from(img.height())).ok_or("Capture overflow")?;
        if total > 100_000_000 || u64::from(w)*u64::from(h) > 100_000_000 {
            return Err("Desktop too large".into());
        }
        frames.push((dx, dy, img));
    }
    let mut pixels = RgbaImage::from_pixel(w,h,image::Rgba([0,0,0,255]));
    for (dx,dy,img) in frames {
        let frame = RgbaImage::from_raw(img.width(),img.height(),img.into_raw()).ok_or("Invalid capture")?;
        pixels.copy_from(&frame,dx,dy)?;
    }
    Ok(Desktop { pixels,x,y })
}
