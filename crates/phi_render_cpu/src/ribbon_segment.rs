use glam::{DVec2, Vec2, Vec4};

use crate::{
    hdr_image::HdrImage,
    particle_quad::{blend_pixel, QuadDraw, QuadLook},
    screen_triangle::{covers_sample, EdgeEquation},
};

/// One corner of a ribbon segment in scene pixels.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RibbonCorner {
    pub screen: Vec2,
    /// The depth from 0 to 1 in 3D, and 0 in 2D.
    pub depth: f32,
    /// The linear colour times `emissive`, and the alpha.
    pub color: Vec4,
    pub fog: f32,
    /// The texture `u` of the ribbon point.
    pub u: f32,
    /// -1 on one side of the ribbon and 1 on the other.
    pub across: f32,
}

/// Blends one ribbon segment with the corners `[a, b, b', a']`, as the ribbon pipelines of
/// Full and Standard do. `a` and `a'` are the corners of the first point. The values blend
/// linearly on the screen. A segment is short, so this is near the perspective blend of the
/// GPU. `visible` tests a pixel at a depth.
pub(crate) fn blend_segment(
    scene: &mut HdrImage,
    corners: [RibbonCorner; 4],
    draw: &QuadDraw<'_>,
    visible: impl Fn(u32, u32, f32) -> bool,
) {
    if corners.iter().any(|corner| !corner.screen.is_finite()) {
        return;
    }
    let [a, b, b_side, a_side] = corners;
    // The scene pixels for each corner unit, as the image sample needs them. A corner unit
    // along the ribbon is half of the whole `u` range.
    let along = (b.screen + b_side.screen - a.screen - a_side.screen).length() * 0.5;
    let half_width = (a.screen.distance(a_side.screen) + b.screen.distance(b_side.screen)) * 0.25;
    let scale = Vec2::new(along / (2.0 * (b.u - a.u)).max(f32::EPSILON), half_width);
    // The two triangles share one edge, so the top-left rule blends each pixel once.
    for triangle in [[a, b, b_side], [a, b_side, a_side]] {
        blend_triangle(scene, triangle, scale, draw, &visible);
    }
}

fn blend_triangle(
    scene: &mut HdrImage,
    [a, b, c]: [RibbonCorner; 3],
    scale: Vec2,
    draw: &QuadDraw<'_>,
    visible: &impl Fn(u32, u32, f32) -> bool,
) {
    let ab = EdgeEquation::new(a.screen, b.screen);
    let bc = EdgeEquation::new(b.screen, c.screen);
    let ca = EdgeEquation::new(c.screen, a.screen);
    let area = ab.at(c.screen.as_dvec2());
    if area.abs() < f64::from(f32::EPSILON) {
        return;
    }
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let min = a.screen.min(b.screen).min(c.screen).floor().max(Vec2::ZERO);
    let max = a.screen.max(b.screen).max(c.screen).ceil().min(size);
    let winding = area.signum();
    let top_left = [&bc, &ca, &ab].map(|edge| edge.is_top_left(winding));
    for y in min.y as u32..max.y as u32 {
        for x in min.x as u32..max.x as u32 {
            let point = DVec2::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
            let weights = [bc.at(point), ca.at(point), ab.at(point)].map(|edge| edge / area);
            if !weights
                .iter()
                .zip(top_left)
                .all(|(weight, top_left)| covers_sample(*weight, top_left))
            {
                continue;
            }
            let [wa, wb, wc] = weights.map(|weight| weight as f32);
            let blend =
                |value: fn(&RibbonCorner) -> f32| value(&a) * wa + value(&b) * wb + value(&c) * wc;
            let depth = blend(|corner| corner.depth);
            if !(0.0..=1.0).contains(&depth) || !visible(x, y, depth) {
                continue;
            }
            let across = blend(|corner| corner.across);
            let corner = match draw.look {
                // A shape gives the profile across the ribbon, on its centre line.
                QuadLook::Shape(_) => Vec2::new(0.0, across),
                QuadLook::Image(..) => Vec2::new(blend(|corner| corner.u) * 2.0 - 1.0, across),
            };
            let color = a.color * wa + b.color * wb + c.color * wc;
            let texel = draw.look.sample(corner, scale, 0.0);
            blend_pixel(
                scene,
                (x, y),
                color * texel,
                blend(|corner| corner.fog),
                draw,
            );
        }
    }
}
