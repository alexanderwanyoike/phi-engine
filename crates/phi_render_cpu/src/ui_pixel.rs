use tiny_skia::Pixmap;

pub(crate) fn blend(picture: &mut Pixmap, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x as u32 >= picture.width() || y as u32 >= picture.height() {
        return;
    }
    let index = (y as usize * picture.width() as usize + x as usize) * 4;
    let pixel = &mut picture.data_mut()[index..index + 4];
    for (dst, source) in pixel.iter_mut().zip(rgb) {
        *dst = (*dst as f32 * (1.0 - alpha) + source as f32 * alpha).round() as u8;
    }
}
