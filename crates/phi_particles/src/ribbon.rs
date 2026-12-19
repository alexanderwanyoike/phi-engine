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
    let tangents = carry_to_gaps(&own_tangents(&positions));
    let last = positions.len().saturating_sub(1);
    for (index, (point, tangent)) in points.iter_mut().zip(tangents).enumerate() {
        let u = if last == 0 {
            0.0
        } else {
            index as f32 / last as f32
        };
        point.axis_rotation = [tangent.x, tangent.y, tangent.z, 0.0];
        point.frame_u = [0.0, u, 0.0, 0.0];
    }
}

/// The tangent of each point from its neighbours. At an exact turn back the mean is zero, so
/// the point takes the direction to the next point. A point at the same place as
/// both neighbours has no tangent.
fn own_tangents(positions: &[Vec3]) -> Vec<Option<Vec3>> {
    (0..positions.len())
        .map(|index| {
            let position = positions[index];
            let from_previous = index.checked_sub(1).map_or(Vec3::ZERO, |previous| {
                (position - positions[previous]).normalize_or_zero()
            });
            let to_next = positions
                .get(index + 1)
                .map_or(Vec3::ZERO, |next| (*next - position).normalize_or_zero());
            let mean = (from_previous + to_next).normalize_or_zero();
            [mean, to_next]
                .into_iter()
                .find(|tangent| *tangent != Vec3::ZERO)
        })
        .collect()
}

/// A point with no tangent, where the entity stood still, takes the tangent of the nearest
/// point that has one. So the ribbon does not turn there.
fn carry_to_gaps(tangents: &[Option<Vec3>]) -> Vec<Vec3> {
    let mut before = vec![None; tangents.len()];
    let mut last = None;
    for (index, tangent) in tangents.iter().enumerate() {
        last = tangent.map(|tangent| (index, tangent)).or(last);
        before[index] = last;
    }
    let mut after = None;
    let mut carried = vec![Vec3::ZERO; tangents.len()];
    for index in (0..tangents.len()).rev() {
        after = tangents[index].map(|tangent| (index, tangent)).or(after);
        carried[index] = match (before[index], after) {
            (Some((b, before)), Some((a, after))) => {
                if index - b <= a - index {
                    before
                } else {
                    after
                }
            }
            (Some((_, tangent)), None) | (None, Some((_, tangent))) => tangent,
            (None, None) => Vec3::ZERO,
        };
    }
    carried
}
