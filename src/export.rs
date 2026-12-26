use std::{fs::{self, OpenOptions}, io::BufWriter, path::PathBuf};
pub fn save_png(img: &image::RgbaImage) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = crate::config::folder();
    fs::create_dir_all(&dir)?;
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S-%3f").to_string();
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
            Ok(())
        })();
        if let Err(e) = result { let _ = fs::remove_file(&path); return Err(e); }
        return Ok(path);
    }
    Err(std::io::Error::other("Could not allocate screenshot filename").into())
}
