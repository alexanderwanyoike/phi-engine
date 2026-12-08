use phi_core::{Mat4, Vec3};
use phi_render::{FrameDesc, RenderLevel, ShadowedLightLimit, MAX_FRAME_LIGHTS};

use crate::shadow_atlas_layout::{local_light_limit, POINT_FACE_COUNT};

pub(crate) const MAX_POINT_SHADOWS: usize = ShadowedLightLimit::MAX as usize;
pub(crate) const POINT_FACE_AXES: [Vec3; POINT_FACE_COUNT] = [
    Vec3::X,
    Vec3::NEG_X,
    Vec3::Y,
    Vec3::NEG_Y,
    Vec3::Z,
    Vec3::NEG_Z,
];

pub(crate) fn point_shadow_projections(position: Vec3, range: f32) -> [Mat4; POINT_FACE_COUNT] {
    // Bevy 0.18.1 light.rs (MIT or Apache-2.0): each cube face uses a 90 degree view.
    let projection = Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, 0.1, range);
    POINT_FACE_AXES.map(|axis| {
        let up = if axis == Vec3::Y {
            Vec3::Z
        } else if axis == Vec3::NEG_Y {
            Vec3::NEG_Z
        } else {
            Vec3::Y
        };
        projection * Mat4::look_to_rh(position, axis, up)
    })
}

pub(crate) fn selected_point_lights(frame: &FrameDesc, level: RenderLevel) -> Vec<usize> {
    let cap = local_light_limit(level);
    let request = u32::from(frame.graphics.max_shadowed_point_lights);
    let count = if request == 0 { cap } else { cap.min(request) };
    let mut eligible: Vec<_> = frame
        .point_lights
        .iter()
        .take(MAX_FRAME_LIGHTS)
        .enumerate()
        .filter(|(_, light)| {
            light.shadows
                && light.intensity > 0.0
                && light.position.is_finite()
                && light.range().is_finite()
        })
        .map(|(index, light)| {
            (
                index,
                light.position.distance_squared(frame.camera_3d.position),
            )
        })
        .collect();
    eligible.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    eligible
        .into_iter()
        .take(count as usize)
        .map(|(index, _)| index)
        .collect()
}
