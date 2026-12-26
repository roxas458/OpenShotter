use std::borrow::Cow;
#[derive(Default)]
pub struct Clipboard(Option<arboard::Clipboard>);
impl Clipboard {
    pub fn copy(&mut self, img: image::RgbaImage) -> Result<(), arboard::Error> {
        if self.0.is_none() { self.0 = Some(arboard::Clipboard::new()?); }
        let (w,h) = img.dimensions();
        self.0.as_mut().unwrap().set_image(arboard::ImageData { width: w as usize, height: h as usize, bytes: Cow::Owned(img.into_raw()) })
    }
}
