use phi_core::Vec3;
use phi_render::SpriteDesc;
use phi_scene::ImageFilter;
use tiny_skia::{FilterQuality, Paint, Pattern, Pixmap, Point, Rect, SpreadMode, Transform};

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
        left,
        top,
        width,
        height,
        transform,
    } = *placement;
    let quality = match sprite.filter {
        ImageFilter::Smooth => FilterQuality::Bilinear,
        ImageFilter::Pixelated => FilterQuality::Nearest,
    };
    let (w, h) = (region.alpha.width() as f32, region.alpha.height() as f32);
    let source_to_local = Transform::from_row(2.0 / w, 0.0, 0.0, -2.0 / h, -1.0, 1.0);
    let source_to_screen = transform.pre_concat(source_to_local);
    let Some(screen_to_source) = source_to_screen.invert() else {
        return Ok(());
    };
    let mut mask =
        Pixmap::new(width, height).ok_or(CpuRenderError::TargetSize { width, height })?;
    let paint = Paint {
        shader: Pattern::new(
            region.alpha.as_ref(),
            SpreadMode::Pad,
            quality,
            1.0,
            Transform::identity(),
        ),
        anti_alias: true,
        ..Default::default()
    };
    let rect = Rect::from_xywh(0.0, 0.0, w, h).expect("region pixmap is nonempty");
    mask.fill_rect(rect, &paint, source_to_screen, None);

    let tint_alpha = sprite.color.a.clamp(0.0, 1.0);
    let tint = Vec3::from(sprite.color.to_rgb_array()) * sprite.emissive;
    for (index, pixel) in mask.pixels().iter().enumerate() {
        let opacity = f32::from(pixel.red()) / 255.0 * tint_alpha;
        if opacity == 0.0 {
            continue;
        }
        let x = index as u32 % width;
        let y = index as u32 / width;
        let mut point = Point::from_xy(x as f32 + 0.5, y as f32 + 0.5);
        screen_to_source.map_point(&mut point);
        // Keep the linear RGB sample in float precision. The pattern's eight-bit output
        // is sufficient for coverage, but can lose dark colors before an emissive tint.
        let rgb = region.rgb(point, sprite.filter) * tint;
        scene.set(
            left + x,
            top + y,
            scene.at(left + x, top + y).lerp(rgb, opacity),
        );
    }
    Ok(())
}
