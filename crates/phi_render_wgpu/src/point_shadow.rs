use phi_core::{Mat4, Vec3};
use phi_render::{FrameDesc, RenderLevel, ShadowedLightLimit, MAX_FRAME_LIGHTS};

use crate::shadow_atlas_layout::POINT_FACE_COUNT;
use crate::shadowed_lights::nearest_light_indices;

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
    let eligible = frame
        .point_lights
        .iter()
        .take(MAX_FRAME_LIGHTS)
        .enumerate()
        .filter(|(_, light)| {
            light.shadows
                && !light.shadow_caster_mask.is_empty()
                && light.intensity > 0.0
                && light.position.is_finite()
                && light.range().is_finite()
        })
        .map(|(index, light)| (index, light.position));
    nearest_light_indices(
        frame.camera_3d.position,
        eligible,
        frame.graphics.max_shadowed_point_lights,
        level,
    )
}
