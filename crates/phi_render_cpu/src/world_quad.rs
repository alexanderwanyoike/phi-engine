use glam::{Mat2, Mat4, Vec2, Vec3, Vec4, Vec4Swizzles};

use crate::{
    clip::ClipVertex,
    hdr_image::HdrImage,
    particle_quad::{blend_pixel, QuadDraw},
    screen_triangle::visible_triangles,
};

/// A streak or a flat quad in the world.
pub(crate) struct WorldQuad {
    pub centre: Vec3,
    /// The offsets of the corners (1, 0) and (0, 1) from the centre.
    pub axes: [Vec3; 2],
    /// The linear colour times `emissive`, and the alpha.
    pub color: Vec4,
    /// The flipbook frame. Frames go along the rows from the top left cell.
    pub frame: f32,
}

/// Blends the quad with perspective into the scene, as Full and Standard do. The near plane
/// cuts it. `fog` gives the fog amount at a world place, and `visible` tests a pixel at a
/// depth.
pub(crate) fn blend_world_quad(
    scene: &mut HdrImage,
    view_projection: Mat4,
    quad: &WorldQuad,
    draw: &QuadDraw<'_>,
    fog: impl Fn(Vec3) -> f32,
    visible: impl Fn(u32, u32, f32) -> bool,
) {
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let centre = view_projection * quad.centre.extend(1.0);
    let [x_axis, y_axis] = quad.axes.map(|axis| view_projection * axis.extend(0.0));
    let clip = |corner: Vec2| centre + x_axis * corner.x + y_axis * corner.y;
    let corners = [
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
    ]
    .map(|corner| ClipVertex {
        clip: clip(corner),
        attributes: corner,
    });
    visible_triangles(corners, size, |triangle| {
        triangle.for_each_fragment(|fragment| {
            let (x, y) = (fragment.x, fragment.y);
            if !visible(x, y, fragment.depth) {
                return;
            }
            let Some(corner) = fragment.attributes() else {
                return;
            };
            // The near part of the quad is larger on the screen, so each pixel has its own size
            // in corner units.
            let at = clip(corner);
            let screen_slope = |axis: Vec4| {
                let slope = axis.xy() - at.xy() * (axis.w / at.w);
                slope / at.w * Vec2::new(0.5, -0.5) * size
            };
            let pixel = Mat2::from_cols(screen_slope(x_axis), screen_slope(y_axis)).inverse();
            if !pixel.is_finite() {
                return;
            }
            let texel = draw.look.sample_in_perspective(corner, pixel, quad.frame);
            let place = quad.centre + quad.axes[0] * corner.x + quad.axes[1] * corner.y;
            blend_pixel(scene, (x, y), quad.color * texel, fog(place), draw);
        });
    });
}

#[cfg(test)]
mod tests {
    use phi_scene::{ParticleBlend, Shape2D};

    use super::*;
    use crate::particle_quad::QuadLook;

    const SIZE: u32 = 32;

    /// A camera at the origin that looks along -Z.
    fn camera() -> Mat4 {
        Mat4::perspective_rh(1.0, 1.0, 0.1, 100.0)
    }

    fn quad(centre: Vec3, axes: [Vec3; 2]) -> WorldQuad {
        WorldQuad {
            centre,
            axes,
            color: Vec4::ONE,
            frame: 0.0,
        }
    }

    /// Adds the quad to a black scene. A pixel that blends two times is brighter than 1.
    fn draw(quad: &WorldQuad) -> Vec<Vec3> {
        let mut scene = HdrImage::new(SIZE, SIZE).unwrap();
        let draw = QuadDraw {
            look: QuadLook::Shape(Shape2D::Quad),
            blend: ParticleBlend::Add,
            fog_color: Vec3::ZERO,
        };
        blend_world_quad(&mut scene, camera(), quad, &draw, |_| 0.0, |_, _, _| true);
        scene.pixels
    }

    #[test]
    fn a_quad_blends_each_pixel_once_also_where_the_view_cuts_it() {
        let inside = quad(Vec3::new(0.0, 0.0, -5.0), [Vec3::X * 2.0, Vec3::Y * 2.0]);
        let cut = quad(Vec3::new(0.3, -0.5, -1.0), [Vec3::X * 9.0, Vec3::Z * 9.0]);
        for quad in [&inside, &cut] {
            let pixels = draw(quad);
            assert!(pixels.contains(&Vec3::ONE), "the quad draws");
            assert!(pixels.iter().all(|pixel| pixel.max_element() <= 1.0));
        }
        // The two triangles share this diagonal, which goes through the pixel centres.
        let pixels = draw(&inside);
        for y in 12..20 {
            let index = y * SIZE + (SIZE - 1 - y);
            assert_eq!(pixels[index as usize], Vec3::ONE, "row {y}");
        }
    }

    #[test]
    fn a_quad_from_its_side_or_with_a_bad_size_draws_nothing() {
        let ahead = Vec3::new(0.0, 0.0, -5.0);
        let bad = [
            quad(ahead, [Vec3::X, Vec3::Z]),
            quad(ahead, [Vec3::X, Vec3::new(0.0, 1e-20, 1.0)]),
            quad(ahead, [Vec3::ZERO, Vec3::Y]),
            quad(ahead, [Vec3::X * f32::MAX, Vec3::Y * f32::MAX]),
            quad(ahead, [Vec3::X * f32::NAN, Vec3::Y]),
            quad(Vec3::Z * 5.0, [Vec3::X, Vec3::Y]),
        ];
        for quad in &bad {
            assert!(draw(quad).iter().all(|&pixel| pixel == Vec3::ZERO));
        }
    }

    #[test]
    fn a_nearly_edge_on_or_a_huge_quad_gives_only_finite_pixels() {
        let hard = [
            quad(Vec3::new(0.0, -1e-3, -5.0), [Vec3::X, Vec3::Z * 4.99]),
            quad(Vec3::new(0.0, -1.0, 0.0), [Vec3::X * 1e6, Vec3::Z * 1e6]),
            quad(Vec3::new(0.0, -1.0, 0.0), [Vec3::X * 1e18, Vec3::Z * 1e18]),
        ];
        for quad in &hard {
            let pixels = draw(quad);
            assert!(pixels.iter().all(|pixel| pixel.is_finite()));
            assert!(pixels.iter().all(|pixel| pixel.max_element() <= 1.0));
        }
    }
}
