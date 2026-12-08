use phi_core::Vec3;
use phi_render::SpriteDesc;
use phi_scene::ImageFilter;
use tiny_skia::{
    FilterQuality, Paint, Pattern, Pixmap, PremultipliedColorU8, Rect, SpreadMode, Transform,
};

use crate::{
    hdr_image::HdrImage, linear_region::LinearRegion, sprite_placement::SpritePlacement,
    CpuRenderError,
};

pub(crate) fn draw(
    scene: &mut HdrImage,
    sprite: &SpriteDesc,
    placement: &SpritePlacement,
    region: &LinearRegion,
) -> Result<(), CpuRenderError> {
    let SpritePlacement {
        left, top, width, ..
    } = *placement;
    let quality = match sprite.filter {
        ImageFilter::Smooth => FilterQuality::Bilinear,
        ImageFilter::Pixelated => FilterQuality::Nearest,
    };
    let upper = sample(&region.upper, placement, quality)?;
    let lower = sample(&region.lower, placement, quality)?;
    let alpha = region
        .alpha
        .as_ref()
        .map(|plane| sample(plane, placement, quality))
        .transpose()?;
    let tint_alpha = sprite.color.a.clamp(0.0, 1.0);
    let tint = Vec3::from(sprite.color.to_rgb_array()) * sprite.emissive;
    for (index, high) in upper.pixels().iter().enumerate() {
        let coverage = f32::from(high.alpha()) / 255.0;
        if coverage == 0.0 {
            continue;
        }
        let low = lower.pixels()[index];
        let opacity = alpha.as_ref().map_or(coverage, |mask| {
            f32::from(mask.pixels()[index].red()) / 255.0
        }) * tint_alpha;
        let rgb = ((channels(*high) * 256.0 + channels(low)) / (65535.0 * coverage))
            .clamp(Vec3::ZERO, Vec3::ONE);
        let x = left + index as u32 % width;
        let y = top + index as u32 / width;
        scene.set(x, y, scene.at(x, y).lerp(rgb * tint, opacity));
    }
    Ok(())
}

fn channels(pixel: PremultipliedColorU8) -> Vec3 {
    Vec3::new(
        f32::from(pixel.red()),
        f32::from(pixel.green()),
        f32::from(pixel.blue()),
    )
}

fn sample(
    source: &Pixmap,
    placement: &SpritePlacement,
    quality: FilterQuality,
) -> Result<Pixmap, CpuRenderError> {
    let SpritePlacement {
        width,
        height,
        transform,
        ..
    } = *placement;
    let mut layer =
        Pixmap::new(width, height).ok_or(CpuRenderError::TargetSize { width, height })?;
    let paint = Paint {
        shader: Pattern::new(
            source.as_ref(),
            SpreadMode::Pad,
            quality,
            1.0,
            Transform::identity(),
        ),
        anti_alias: true,
        ..Default::default()
    };
    let (w, h) = (source.width() as f32, source.height() as f32);
    let source_to_local = Transform::from_row(2.0 / w, 0.0, 0.0, -2.0 / h, -1.0, 1.0);
    let rect = Rect::from_xywh(0.0, 0.0, w, h).expect("region pixmap is nonempty");
    layer.fill_rect(rect, &paint, transform.pre_concat(source_to_local), None);
    Ok(layer)
}
