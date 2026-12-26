pub fn save_png(img: &image::RgbaImage) -> Result<bool, image::ImageError> {
    let Some(path) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("screenshot.png").save_file() else { return Ok(false); };
    img.save_with_format(path, image::ImageFormat::Png)?;
    Ok(true)
}
