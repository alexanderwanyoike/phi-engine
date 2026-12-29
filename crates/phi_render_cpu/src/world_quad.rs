use glam::{Mat4, Vec2, Vec3, Vec4};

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
            // The scene pixels for each corner unit change over the quad, because its near
            // part is larger on the screen.
            let at = clip(corner);
            let pixels = |axis: Vec4| {
                let slope = axis.truncate().truncate() - at.truncate().truncate() * (axis.w / at.w);
                (slope / at.w * size * 0.5).length()
            };
            let scale = Vec2::new(pixels(x_axis), pixels(y_axis)).max(Vec2::splat(f32::EPSILON));
            let texel = draw.look.sample(corner, scale, quad.frame);
            let place = quad.centre + quad.axes[0] * corner.x + quad.axes[1] * corner.y;
            blend_pixel(scene, (x, y), quad.color * texel, fog(place), draw);
        });
    });
}
