use glam::{Vec2, Vec3};
use phi_scene::ParticleInstance;

use crate::ribbon_segment::RibbonCorner;

/// The value of `MIN_SQUARED_LENGTH` in `particle_look.wesl`.
const MIN_SQUARED_LENGTH: f32 = 1e-12;

/// The unit side of a 3D ribbon point, normal to its tangent and to the direction to the
/// camera, as `vs_ribbon` in `particle.wesl`.
pub(crate) fn side_3d(point: &ParticleInstance, camera: Vec3, up: Vec3) -> Vec3 {
    let [x, y, z, _] = point.position_size;
    let tangent = Vec3::from_slice(&point.axis_rotation[..3]);
    let side = tangent.cross(camera - Vec3::new(x, y, z));
    if side.length_squared() > MIN_SQUARED_LENGTH {
        side.normalize()
    } else {
        up
    }
}

/// The unit side of a 2D ribbon point, its tangent turned by 90 degrees, as `vs_ribbon` in
/// `particle_2d.wesl`.
pub(crate) fn side_2d(point: &ParticleInstance) -> Vec2 {
    let side = Vec2::new(-point.axis_rotation[1], point.axis_rotation[0]);
    if side.length_squared() > MIN_SQUARED_LENGTH {
        side.normalize()
    } else {
        Vec2::Y
    }
}

/// Gives the segments of a ribbon as their four corners, from the two corners of each point.
/// A point with no corners, for example behind the camera, ends the segments at it.
pub(crate) fn segments(
    corners: impl Iterator<Item = Option<[RibbonCorner; 2]>>,
) -> impl Iterator<Item = [RibbonCorner; 4]> {
    let corners: Vec<_> = corners.collect();
    (1..corners.len()).filter_map(move |index| {
        let ([a, a_side], [b, b_side]) = (corners[index - 1]?, corners[index]?);
        Some([a, b, b_side, a_side])
    })
}
