use std::path::Path;

use phi_render_wgpu::RenderTextureReadback;

pub fn save(texture: &RenderTextureReadback, path: &Path) {
    let to_srgb = |value: f32| {
        let value = value.clamp(0.0, 1.0);
        let srgb = if value <= 0.0031308 {
            value * 12.92
        } else {
            1.055 * value.powf(1.0 / 2.4) - 0.055
        };
        (srgb * 255.0).round() as u8
    };
    let picture = image::RgbaImage::from_fn(texture.width, texture.height, |x, y| {
        let [r, g, b, a] = texture.pixels[(y * texture.width + x) as usize];
        image::Rgba([
            to_srgb(r),
            to_srgb(g),
            to_srgb(b),
            (a.clamp(0.0, 1.0) * 255.0).round() as u8,
        ])
    });
    picture.save(path).unwrap();
}
