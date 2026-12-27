use image::{GenericImage, RgbaImage};

pub struct Desktop {
    pub pixels: RgbaImage,
    pub x: i32,
    pub y: i32,
}

const MAX_DESKTOP_PIXELS: u64 = 100_000_000;

pub fn capture() -> Result<Desktop, Box<dyn std::error::Error>> {
    let screens = screenshots::Screen::all()?;
    let x = screens.iter().map(|s| s.display_info.x).min().ok_or("No displays")?;
    let y = screens.iter().map(|s| s.display_info.y).min().ok_or("No displays")?;

    // Calculate the virtual desktop bounds from display metadata before
    // capturing pixels, so frames do not all remain resident at once.
    let mut w = 0u32;
    let mut h = 0u32;
    for screen in &screens {
        let dx = u32::try_from(i64::from(screen.display_info.x) - i64::from(x))?;
        let dy = u32::try_from(i64::from(screen.display_info.y) - i64::from(y))?;
        w = w.max(dx.checked_add(screen.display_info.width).ok_or("Width overflow")?);
        h = h.max(dy.checked_add(screen.display_info.height).ok_or("Height overflow")?);
    }
    let pixels = u64::from(w).checked_mul(u64::from(h)).ok_or("Desktop size overflow")?;
    if w == 0 || h == 0 || pixels > MAX_DESKTOP_PIXELS {
        return Err("Desktop too large or invalid".into());
    }

    if screens.len() == 1 {
        let captured = screens[0].capture()?;
        if captured.width() != w || captured.height() != h {
            return Err("Captured monitor dimensions differ from display metadata".into());
        }
        let pixels = RgbaImage::from_raw(w, h, captured.into_raw()).ok_or("Invalid captured frame")?;
        return Ok(Desktop { pixels, x, y });
    }
    let bytes = usize::try_from(pixels.checked_mul(4).ok_or("Desktop byte size overflow")?)?;
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(bytes)?;
    buffer.resize(bytes, 0u8);
    for alpha in buffer.iter_mut().skip(3).step_by(4) { *alpha = 255; }
    let mut desktop = RgbaImage::from_raw(w, h, buffer).ok_or("Invalid desktop buffer")?;
    for screen in screens {
        let dx = u32::try_from(i64::from(screen.display_info.x) - i64::from(x))?;
        let dy = u32::try_from(i64::from(screen.display_info.y) - i64::from(y))?;
        let captured = screen.capture()?;
        if captured.width() != screen.display_info.width || captured.height() != screen.display_info.height {
            return Err("Captured monitor dimensions differ from display metadata".into());
        }
        let frame = RgbaImage::from_raw(captured.width(), captured.height(), captured.into_raw())
            .ok_or("Invalid captured frame")?;
        if dx.checked_add(frame.width()).filter(|right| *right <= w).is_none()
            || dy.checked_add(frame.height()).filter(|bottom| *bottom <= h).is_none() {
            return Err("Captured monitor dimensions differ from display metadata".into());
        }
        desktop.copy_from(&frame, dx, dy)?;
    }
    Ok(Desktop { pixels: desktop, x, y })
}
