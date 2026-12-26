use std::borrow::Cow;

pub fn copy_image(img: image::RgbaImage) -> Result<(), arboard::Error> {
    let (w, h) = img.dimensions();
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_image(arboard::ImageData {
        width: w as usize,
        height: h as usize,
        bytes: Cow::Owned(img.into_raw()),
    })
}
