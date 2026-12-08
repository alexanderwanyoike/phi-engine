use phi_core::Vec3;
use phi_render::SpriteDesc;
use phi_scene::ImageFilter;
use tiny_skia::{FilterQuality, Paint, Pattern, Pixmap, Rect, SpreadMode, Transform};

use crate::{hdr_image::HdrImage, sprite_placement::SpritePlacement, CpuRenderError};

pub(crate) fn draw(
    scene: &mut HdrImage,
    sprite: &SpriteDesc,
    placement: &SpritePlacement,
    region: &Pixmap,
) -> Result<(), CpuRenderError> {
    let SpritePlacement {
        left,
        top,
        width,
        height,
        transform,
    } = *placement;
    let mut layer =
        Pixmap::new(width, height).ok_or(CpuRenderError::TargetSize { width, height })?;
    let quality = match sprite.filter {
        ImageFilter::Smooth => FilterQuality::Bilinear,
        ImageFilter::Pixelated => FilterQuality::Nearest,
    };
    let paint = Paint {
        shader: Pattern::new(
            region.as_ref(),
            SpreadMode::Pad,
            quality,
            1.0,
            Transform::identity(),
        ),
        anti_alias: true,
        ..Default::default()
    };
    let (w, h) = (region.width() as f32, region.height() as f32);
    let source_to_local = Transform::from_row(2.0 / w, 0.0, 0.0, -2.0 / h, -1.0, 1.0);
    let rect = Rect::from_xywh(0.0, 0.0, w, h).expect("region pixmap is nonempty");
    layer.fill_rect(rect, &paint, transform.pre_concat(source_to_local), None);
    let tint_alpha = sprite.color.a.clamp(0.0, 1.0);
    let tint = Vec3::from(sprite.color.to_rgb_array()) * sprite.emissive * tint_alpha;
    for (index, pixel) in layer.pixels().iter().enumerate() {
        let x = left + index as u32 % width;
        let y = top + index as u32 / width;
        let alpha = f32::from(pixel.alpha()) / 255.0 * tint_alpha;
        let rgb = Vec3::new(
            f32::from(pixel.red()),
            f32::from(pixel.green()),
            f32::from(pixel.blue()),
        ) / 255.0;
        scene.set(x, y, scene.at(x, y) * (1.0 - alpha) + rgb * tint);
    }
    Ok(())
}
