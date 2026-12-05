/// Precomputed angular attenuation for a spot light. Angles are half-angles in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotCone {
    pub scale: f32,
    pub offset: f32,
}

impl SpotCone {
    /// Bevy 0.18.1 (MIT/Apache-2.0), bevy_pbr/src/render/light.rs, uses the
    /// Filament punctual light formula. See THIRD_PARTY.md.
    pub fn new(inner_angle: f32, outer_angle: f32) -> Self {
        let cos_outer = outer_angle.cos();
        let scale = 1.0 / (inner_angle.cos() - cos_outer).max(1e-4);
        Self {
            scale,
            offset: -cos_outer * scale,
        }
    }

    /// The squared angular attenuation from Bevy 0.18.1, pbr_lighting.wgsl.
    pub fn attenuation(self, direction_cosine: f32) -> f32 {
        let attenuation = (direction_cosine * self.scale + self.offset).clamp(0.0, 1.0);
        attenuation * attenuation
    }
}
