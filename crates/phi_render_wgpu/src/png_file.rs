use crate::RenderError;

/// A PNG and its size in pixels.
pub struct RenderedPng {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

/// The picture as a PNG file in memory.
pub(crate) fn png_file(image: &image::RgbaImage) -> Result<Vec<u8>, RenderError> {
    let mut png = std::io::Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png)?;
    Ok(png.into_inner())
}
