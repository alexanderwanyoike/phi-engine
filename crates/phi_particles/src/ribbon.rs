use phi_core::Vec3;
use phi_scene::ParticleInstance;

/// Makes the instances of one emitter, oldest first, the points of one ribbon. Each point gets
/// the mean of the directions to its two neighbours as its tangent, as THREE.MeshLine
/// `src/THREE.MeshLine.js` (MIT, see THIRD_PARTY.md). Two segments then share the tangent and
/// the width of their common point, so a corner has no gap. The texture `u` goes from 0 at the
/// oldest point to 1 at the newest. Rotation and flipbooks do not apply.
pub(crate) fn join_ribbon(points: &mut [ParticleInstance]) {
    let positions: Vec<Vec3> = points
        .iter()
        .map(|point| Vec3::from_slice(&point.position_size[..3]))
        .collect();
    let last = positions.len().saturating_sub(1);
    for (index, point) in points.iter_mut().enumerate() {
        let position = positions[index];
        let from_previous = index.checked_sub(1).map_or(Vec3::ZERO, |previous| {
            (position - positions[previous]).normalize_or_zero()
        });
        let to_next = positions
            .get(index + 1)
            .map_or(Vec3::ZERO, |next| (*next - position).normalize_or_zero());
        let tangent = (from_previous + to_next).normalize_or_zero();
        let u = if last == 0 {
            0.0
        } else {
            index as f32 / last as f32
        };
        point.axis_rotation = [tangent.x, tangent.y, tangent.z, 0.0];
        point.frame_u = [0.0, u, 0.0, 0.0];
    }
}
