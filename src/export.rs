use std::{fs::{self, OpenOptions}, io::BufWriter, path::PathBuf};
pub fn save_png(img: &image::RgbaImage) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = crate::config::folder();
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S-%3f").to_string();
    save_in(img, &dir, &stamp)
}
fn save_in(img: &image::RgbaImage, dir: &std::path::Path, stamp: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if img.width() == 0 || img.height() == 0 { return Err(std::io::Error::other("Empty screenshot").into()); }
    fs::create_dir_all(dir)?;
    for n in 0..1000 {
        let path = dir.join(format!("Screenshot_{stamp}_{n:03}.png"));
        let file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        };
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            use std::io::Write;
            let mut writer = BufWriter::new(file);
            img.write_to(&mut writer, image::ImageFormat::Png)?;
            writer.flush()?;
            writer.get_ref().sync_all()?;
            Ok(())
        })();
        if let Err(e) = result { let _ = fs::remove_file(&path); return Err(e); }
        return Ok(path);
    }
    Err(std::io::Error::other("Could not allocate screenshot filename").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_roundtrip_and_collision() {
        let dir = std::env::temp_dir().join(format!("openshotter-test-{}-{}", std::process::id(), chrono::Utc::now().timestamp_nanos_opt().unwrap()));
        let img = image::RgbaImage::from_pixel(3, 2, image::Rgba([1, 2, 3, 255]));
        let first = save_in(&img, &dir, "test").unwrap();
        let second = save_in(&img, &dir, "test").unwrap();
        assert_ne!(first, second);
        assert_eq!(image::open(first).unwrap().to_rgba8(), img);
        assert_eq!(image::open(second).unwrap().to_rgba8(), img);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn rejects_empty_image() {
        assert!(save_in(&image::RgbaImage::new(0, 0), &std::env::temp_dir(), "empty").is_err());
    }
}
