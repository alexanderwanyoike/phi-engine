use phi_core::{Mat4, Vec3};
use phi_render::{
    FrameDesc, RenderLevel, ShadowQuality, ShadowedLightLimit, SpotLightDesc, MAX_FRAME_LIGHTS,
};

use crate::shadowed_lights::nearest_light_indices;

pub(crate) const MAX_SPOT_SHADOWS: usize = ShadowedLightLimit::MAX as usize;

pub(crate) struct SpotProjection {
    pub(crate) clip_from_world: Mat4,
    pub(crate) normal_offset_per_unit: f32,
}

impl SpotProjection {
    pub(crate) fn fit(
        light: &SpotLightDesc,
        resolution: u32,
        quality: ShadowQuality,
    ) -> Option<Self> {
        let direction = light.direction.try_normalize()?;
        if !light.position.is_finite()
            || !light.range.is_finite()
            || light.range <= 0.0001
            || !light.cone.cos_outer.is_finite()
            || !light.shadow_depth_bias.is_finite()
            || !light.shadow_normal_bias.is_finite()
            || resolution == 0
        {
            return None;
        }
        // Bevy 0.18.1 light.rs (MIT or Apache-2.0): the perspective view covers the outer cone.
        let half_angle = light
            .cone
            .cos_outer
            .clamp(0.0, 1.0)
            .acos()
            .clamp(0.0001, std::f32::consts::FRAC_PI_2 - 0.0001);
        let filter_margin = if quality == ShadowQuality::High {
            3.0
        } else {
            0.5
        };
        // Keep at least half of the slot for the lit cone even at large bias values.
        let bias_limit =
            ((resolution as f32 * 0.25 - filter_margin).max(0.0)) / std::f32::consts::SQRT_2;
        let normal_bias = light.shadow_normal_bias.clamp(-bias_limit, bias_limit);
        let margin = normal_bias.abs() * std::f32::consts::SQRT_2 + filter_margin;
        let interior = 1.0 - 2.0 * margin / resolution as f32;
        if interior <= 0.0 {
            return None;
        }
        let tangent = half_angle.tan() / interior;
        let up = if direction.y.abs() < 0.99 {
            Vec3::Y
        } else {
            Vec3::X
        };
        let near = (light.range * 0.1).min(0.1);
        let projection = Mat4::perspective_rh(2.0 * tangent.atan(), 1.0, near, light.range);
        Some(Self {
            clip_from_world: projection * Mat4::look_to_rh(light.position, direction, up),
            // With a wide cone, one texel can be wider than the axial distance.
            // Limit the offset so the normal cannot move a receiver behind the light.
            normal_offset_per_unit: (normal_bias
                * (2.0 * tangent / resolution as f32)
                * std::f32::consts::SQRT_2)
                .clamp(-0.5, 0.5),
        })
    }
}

pub(crate) fn selected_spot_lights(frame: &FrameDesc, level: RenderLevel) -> Vec<usize> {
    let eligible = frame
        .spot_lights
        .iter()
        .take(MAX_FRAME_LIGHTS.saturating_sub(frame.point_lights.len()))
        .enumerate()
        .filter(|(_, light)| {
            light.shadows
                && light.intensity > 0.0
                && light.position.is_finite()
                && light.direction.is_finite()
                && light.direction.length_squared() > 0.0
                && light.range.is_finite()
                && light.range > 0.0001
        })
        .map(|(index, light)| (index, light.position));
    nearest_light_indices(
        frame.camera_3d.position,
        eligible,
        frame.graphics.max_shadowed_spot_lights,
        level,
    )
}
