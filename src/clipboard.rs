use std::borrow::Cow;

pub fn copy_image(img: image::RgbaImage) -> Result<(), arboard::Error> {
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 { return Err(arboard::Error::ConversionFailure); }
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_image(arboard::ImageData {
        width: w as usize,
        height: h as usize,
        bytes: Cow::Owned(img.into_raw()),
    })
}
