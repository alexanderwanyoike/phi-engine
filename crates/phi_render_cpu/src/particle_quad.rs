use std::f32::consts::SQRT_2;

use glam::{Vec2, Vec3, Vec4};
use phi_scene::{ImageFilter, ParticleBlend, Shape2D};
use tiny_skia::Point;

use crate::{
    hdr_image::HdrImage,
    linear_region::LinearRegion,
    shape_sdf::{shape_distance, smoothstep},
};

/// The look of the particles of one draw.
pub(crate) enum QuadLook<'a> {
    Shape(Shape2D),
    Image(&'a LinearRegion, ImageFilter),
}

/// The look, blend and fog colour of the particles of one draw.
pub(crate) struct QuadDraw<'a> {
    pub look: QuadLook<'a>,
    pub blend: ParticleBlend,
    pub fog_color: Vec3,
}

/// One particle as a turned square in scene pixels. A billboard faces the camera, so its
/// square on the screen has one depth.
pub(crate) struct ParticleQuad {
    pub centre: Vec2,
    /// Half the side, in scene pixels.
    pub half: f32,
    pub rotation: f32,
    /// The linear colour times `emissive`, and the alpha.
    pub color: Vec4,
    /// The fog amount at the particle, from 0 to 1.
    pub fog: f32,
}

impl QuadLook<'_> {
    /// The colour and alpha at a corner position from -1 to 1, not multiplied by alpha, as
    /// `particle_color` in `particle_look.wesl`.
    fn sample(&self, corner: Vec2, half: f32) -> Vec4 {
        match *self {
            QuadLook::Shape(shape) => {
                let d = shape_distance(shape, corner);
                // One scene pixel is 1 / half corner units, as `fwidth` in the shader.
                let aa = half.recip().max(0.015);
                Vec4::new(1.0, 1.0, 1.0, 1.0 - smoothstep(-aa, aa, d))
            }
            QuadLook::Image(region, filter) => {
                let size = Vec2::new(region.alpha.width() as f32, region.alpha.height() as f32);
                // Basic has no mip maps, so a small particle averages a grid of samples over
                // its pixel instead.
                let samples = (size.max_element() / (2.0 * half)).ceil().clamp(1.0, 4.0) as u32;
                let step = 1.0 / (half * samples as f32);
                let first = corner - Vec2::splat(0.5 / half) + Vec2::splat(step * 0.5);
                let mut sum = Vec4::ZERO;
                for j in 0..samples {
                    for i in 0..samples {
                        let at = first + Vec2::new(i as f32, -(j as f32)) * step;
                        let point = Vec2::new(at.x + 1.0, 1.0 - at.y) * 0.5 * size;
                        sum += region.rgba(Point::from_xy(point.x, point.y), filter);
                    }
                }
                sum / (samples * samples) as f32
            }
        }
    }
}

/// Blends the particle into the scene as the `add` and `alpha` pipelines of Full do.
/// `visible` tests the depth of a pixel.
pub(crate) fn blend_quad(
    scene: &mut HdrImage,
    quad: &ParticleQuad,
    draw: &QuadDraw<'_>,
    visible: impl Fn(u32, u32) -> bool,
) {
    if !quad.centre.is_finite() || !quad.half.is_finite() || quad.half <= 0.0 {
        return;
    }
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let extent = Vec2::splat(quad.half * SQRT_2);
    let min = (quad.centre - extent).floor().max(Vec2::ZERO);
    let max = (quad.centre + extent).ceil().min(size);
    let (sin, cos) = quad.rotation.sin_cos();
    for y in min.y as u32..max.y as u32 {
        for x in min.x as u32..max.x as u32 {
            let offset = (Vec2::new(x as f32, y as f32) + 0.5 - quad.centre) / quad.half;
            // The screen y goes down and the corner y goes up.
            let turned = Vec2::new(offset.x, -offset.y);
            let corner = Vec2::new(
                turned.x * cos + turned.y * sin,
                -turned.x * sin + turned.y * cos,
            );
            if corner.abs().max_element() > 1.0 || !visible(x, y) {
                continue;
            }
            let texel = draw.look.sample(corner, quad.half);
            let alpha = (quad.color.w * texel.w).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }
            let rgb = quad.color.truncate() * texel.truncate();
            let pixel = scene.at(x, y);
            let blended = match draw.blend {
                // Fog hides the light that an additive particle adds.
                ParticleBlend::Add => pixel + rgb * alpha * (1.0 - quad.fog),
                ParticleBlend::Alpha => pixel.lerp(rgb.lerp(draw.fog_color, quad.fog), alpha),
            };
            scene.set(x, y, blended);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use phi_scene::ImageRegion;

    use super::*;

    /// A 4 x 4 image with white top rows and black bottom rows.
    fn half_white() -> LinearRegion {
        let pixels: Vec<u8> = (0..16)
            .flat_map(|index| {
                let value = if index < 8 { 255 } else { 0 };
                [value, value, value, 255]
            })
            .collect();
        let region = ImageRegion {
            x: 0,
            y: 0,
            width: 4,
            height: 4,
        };
        LinearRegion::new(Arc::from(vec![pixels]), 4, region).unwrap()
    }

    /// A particle of one scene pixel covers the whole image, so the grid of samples over
    /// its centre pixel gives the mean of the image.
    #[test]
    fn the_sample_grid_of_a_small_image_particle_is_centred() {
        let region = half_white();
        let look = QuadLook::Image(&region, ImageFilter::Smooth);
        let color = look.sample(Vec2::ZERO, 0.5);
        assert!((color.x - 0.5).abs() < 1e-4, "{color}");
    }
}
