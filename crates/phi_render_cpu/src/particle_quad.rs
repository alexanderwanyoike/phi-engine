use glam::{Mat2, Vec2, Vec3, Vec4};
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
    /// The image, its filter, and the columns and rows of its flipbook grid.
    Image(&'a LinearRegion, ImageFilter, [u32; 2]),
}

/// The look, blend and fog colour of the particles of one draw.
pub(crate) struct QuadDraw<'a> {
    pub look: QuadLook<'a>,
    pub blend: ParticleBlend,
    pub fog_color: Vec3,
}

/// One 2D particle or 3D billboard as a parallelogram in scene pixels. All of it has one depth.
pub(crate) struct ParticleQuad {
    pub centre: Vec2,
    /// The screen offsets in scene pixels of the corners (1, 0) and (0, 1). The screen y goes
    /// down and the corner y goes up.
    pub axes: [Vec2; 2],
    /// The linear colour times `emissive`, and the alpha.
    pub color: Vec4,
    /// The fog amount at the particle, from 0 to 1.
    pub fog: f32,
    /// The flipbook frame. Frames go along the rows from the top left cell.
    pub frame: f32,
}

/// The axes of a square with half sides of `half` scene pixels, turned by `rotation`, as a
/// billboard.
pub(crate) fn turned_square(half: f32, rotation: f32) -> [Vec2; 2] {
    let (sin, cos) = rotation.sin_cos();
    [Vec2::new(cos, -sin) * half, Vec2::new(-sin, -cos) * half]
}

impl QuadLook<'_> {
    /// The colour and alpha at a corner position from -1 to 1, not multiplied by alpha, as
    /// `particle_color` in `particle_look.wesl`. `scale` gives the scene pixels for each corner
    /// unit along each axis.
    pub(crate) fn sample(&self, corner: Vec2, scale: Vec2, frame: f32) -> Vec4 {
        match *self {
            QuadLook::Shape(shape) => {
                shape_color(shape_distance(shape, corner), scale.min_element().recip())
            }
            QuadLook::Image(region, filter, [columns, rows]) => {
                let image = Vec2::new(region.alpha.width() as f32, region.alpha.height() as f32);
                let size = image / Vec2::new(columns as f32, rows as f32);
                // The same integer cell as `particle_uv` in `particle_look.wesl`.
                let frame = (frame + 0.5) as u32;
                let origin = Vec2::new((frame % columns) as f32, (frame / columns) as f32) * size;
                // Basic has no mip maps, so a small particle averages a grid of samples over
                // its pixel instead.
                let samples = (size.max_element() / (2.0 * scale.min_element()))
                    .ceil()
                    .clamp(1.0, 4.0) as u32;
                let step = 1.0 / (scale * samples as f32);
                let first = corner - 0.5 / scale + step * 0.5;
                let mut sum = Vec4::ZERO;
                for j in 0..samples {
                    for i in 0..samples {
                        let at = first + Vec2::new(i as f32, j as f32) * step;
                        let point = origin + Vec2::new(at.x + 1.0, 1.0 - at.y) * 0.5 * size;
                        // Half a texel inside the frame cell, as `particle_color` in
                        // `particle_look.wesl`.
                        let point = point.max(origin + 0.5).min(origin + size - 0.5);
                        sum += region.rgba(Point::from_xy(point.x, point.y), filter);
                    }
                }
                sum / (samples * samples) as f32
            }
        }
    }

    /// The sample of a quad in perspective, where the axes of the quad can have any angle on the
    /// screen. The columns of `pixel` give the change of the corner position to the next scene
    /// pixel along x and y.
    pub(crate) fn sample_in_perspective(&self, corner: Vec2, pixel: Mat2, frame: f32) -> Vec4 {
        match *self {
            QuadLook::Shape(shape) => {
                let distance = shape_distance(shape, corner);
                let change = |step| (shape_distance(shape, corner + step) - distance).abs();
                // `fwidth` of the shader.
                shape_color(distance, change(pixel.x_axis) + change(pixel.y_axis))
            }
            QuadLook::Image(..) => {
                let along = pixel.transpose();
                let size = Vec2::new(along.x_axis.length(), along.y_axis.length());
                self.sample(corner, size.recip(), frame)
            }
        }
    }
}

/// White with the alpha of a shape edge that is `pixel` corner units wide, as `particle_color`
/// in `particle_look.wesl`.
fn shape_color(distance: f32, pixel: f32) -> Vec4 {
    let aa = pixel.max(0.015);
    Vec4::new(1.0, 1.0, 1.0, 1.0 - smoothstep(-aa, aa, distance))
}

/// Blends the particle into the scene as the `add` and `alpha` pipelines of Full do.
/// `visible` tests the depth of a pixel.
pub(crate) fn blend_quad(
    scene: &mut HdrImage,
    quad: &ParticleQuad,
    draw: &QuadDraw<'_>,
    visible: impl Fn(u32, u32) -> bool,
) {
    let [a, b] = quad.axes;
    if !quad.centre.is_finite() || !a.is_finite() || !b.is_finite() {
        return;
    }
    // The inverse of the axes over their largest component stays finite for a huge particle.
    let largest = a.abs().max_element().max(b.abs().max_element());
    let to_corner = Mat2::from_cols(a / largest, b / largest).inverse();
    if !to_corner.is_finite() {
        return;
    }
    let scale = Vec2::new(a.length(), b.length());
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let extent = a.abs() + b.abs();
    let min = (quad.centre - extent).floor().max(Vec2::ZERO);
    let max = (quad.centre + extent).ceil().min(size);
    for y in min.y as u32..max.y as u32 {
        for x in min.x as u32..max.x as u32 {
            let offset = Vec2::new(x as f32, y as f32) + 0.5 - quad.centre;
            let corner = to_corner * (offset / largest);
            if corner.abs().max_element() > 1.0 || !visible(x, y) {
                continue;
            }
            let texel = draw.look.sample(corner, scale, quad.frame);
            blend_pixel(scene, (x, y), quad.color * texel, quad.fog, draw);
        }
    }
}

/// Blends a colour and alpha that are not multiplied by alpha into one scene pixel.
pub(crate) fn blend_pixel(
    scene: &mut HdrImage,
    (x, y): (u32, u32),
    color: Vec4,
    fog: f32,
    draw: &QuadDraw<'_>,
) {
    let alpha = color.w.clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return;
    }
    let rgb = color.truncate();
    let pixel = scene.at(x, y);
    let blended = match draw.blend {
        // Fog hides the light that an additive particle adds.
        ParticleBlend::Add => pixel + rgb * alpha * (1.0 - fog),
        ParticleBlend::Alpha => pixel.lerp(rgb.lerp(draw.fog_color, fog), alpha),
    };
    scene.set(x, y, blended);
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, sync::Arc};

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
        let look = QuadLook::Image(&region, ImageFilter::Smooth, [1, 1]);
        let color = look.sample(Vec2::ZERO, Vec2::splat(0.5), 0.0);
        assert!((color.x - 0.5).abs() < 1e-4, "{color}");
    }

    /// A flipbook of 2 frames of 2 by 1 texels. Frame 0 is white and frame 1 is black.
    fn white_then_black() -> LinearRegion {
        let pixels: Vec<u8> = [255, 255, 0, 0]
            .into_iter()
            .flat_map(|value| [value, value, value, 255])
            .collect();
        let region = ImageRegion {
            x: 0,
            y: 0,
            width: 4,
            height: 1,
        };
        LinearRegion::new(Arc::from(vec![pixels]), 4, region).unwrap()
    }

    /// The samples of a small particle near the edge of its frame stay in the frame, so no
    /// black of the next frame shows.
    #[test]
    fn a_small_flipbook_particle_samples_only_its_own_frame() {
        let region = white_then_black();
        let look = QuadLook::Image(&region, ImageFilter::Smooth, [2, 1]);
        let color = look.sample(Vec2::new(0.9, 0.0), Vec2::splat(0.25), 0.0);
        assert!((color.x - 1.0).abs() < 1e-4, "{color}");
    }

    const SHAPE: QuadDraw<'static> = QuadDraw {
        look: QuadLook::Shape(Shape2D::Quad),
        blend: ParticleBlend::Add,
        fog_color: Vec3::ZERO,
    };

    fn quad(centre: Vec2, half: f32) -> ParticleQuad {
        ParticleQuad {
            centre,
            axes: turned_square(half, 0.0),
            color: Vec4::ONE,
            fog: 0.0,
            frame: 0.0,
        }
    }

    #[test]
    fn a_particle_half_off_screen_draws_only_its_part_on_screen() {
        let mut scene = HdrImage::new(8, 8).unwrap();
        blend_quad(
            &mut scene,
            &quad(Vec2::new(-4.0, 4.0), 8.0),
            &SHAPE,
            |_, _| true,
        );
        assert_eq!(scene.at(0, 4), Vec3::ONE);
        assert_eq!(scene.at(4, 4), Vec3::ZERO);
    }

    #[test]
    fn a_huge_particle_visits_each_scene_pixel_once() {
        let region = half_white();
        let draw = QuadDraw {
            look: QuadLook::Image(&region, ImageFilter::Smooth, [1, 1]),
            blend: ParticleBlend::Add,
            fog_color: Vec3::ZERO,
        };
        let mut scene = HdrImage::new(8, 8).unwrap();
        let visits = Cell::new(0);
        let visible = |_, _| {
            visits.set(visits.get() + 1);
            true
        };
        blend_quad(
            &mut scene,
            &quad(Vec2::splat(4.0), f32::MAX),
            &draw,
            visible,
        );
        assert_eq!(visits.get(), 64);
        assert!(scene.at(4, 4).is_finite());
    }

    #[test]
    fn a_particle_with_a_centre_or_size_that_is_not_finite_draws_nothing() {
        let bad = [
            quad(Vec2::new(f32::NAN, 4.0), 2.0),
            quad(Vec2::new(4.0, f32::INFINITY), 2.0),
            quad(Vec2::splat(f32::NEG_INFINITY), 2.0),
            quad(Vec2::splat(4.0), f32::NAN),
            quad(Vec2::splat(4.0), f32::INFINITY),
        ];
        let mut scene = HdrImage::new(8, 8).unwrap();
        for particle in &bad {
            blend_quad(&mut scene, particle, &SHAPE, |_, _| {
                panic!("no pixel to test")
            });
        }
        assert_eq!(scene.at(4, 4), Vec3::ZERO);
    }
}
