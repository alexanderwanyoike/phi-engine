use phi_core::Vec3;
use phi_render::{RenderLevel, ShadowedLightLimit};

use crate::shadow_atlas_layout::local_light_limit;

pub(crate) fn nearest_light_indices(
    camera: Vec3,
    eligible: impl Iterator<Item = (usize, Vec3)>,
    request: ShadowedLightLimit,
    level: RenderLevel,
) -> Vec<usize> {
    let cap = local_light_limit(level);
    let request = u32::from(request);
    let count = if request == 0 { cap } else { cap.min(request) };
    let mut distances: Vec<_> = eligible
        .map(|(index, position)| (index, position.distance_squared(camera)))
        .collect();
    distances.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    distances
        .into_iter()
        .take(count as usize)
        .map(|(index, _)| index)
        .collect()
}
