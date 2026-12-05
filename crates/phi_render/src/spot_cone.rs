/// Precomputed angular attenuation for a spot light. Angles are half-angles in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotCone {
    pub cos_inner: f32,
    pub cos_outer: f32,
}

impl SpotCone {
    /// Bevy 0.18.1 (MIT/Apache-2.0), bevy_pbr/src/render/light.rs, uses the
    /// Filament punctual light formula. See THIRD_PARTY.md.
    pub fn new(inner_angle: f32, outer_angle: f32) -> Self {
        let outer = finite_angle(outer_angle).clamp(0.0, std::f32::consts::FRAC_PI_2);
        let inner = finite_angle(inner_angle).clamp(0.0, outer);
        Self {
            cos_inner: inner.cos().max(0.0),
            cos_outer: outer.cos().max(0.0),
        }
    }

    /// The squared angular attenuation from Bevy 0.18.1, pbr_lighting.wgsl.
    /// Test the boundaries before division so the inner cone stays fully lit even when
    /// the two cosines are almost equal.
    pub fn attenuation(self, direction_cosine: f32) -> f32 {
        if direction_cosine >= self.cos_inner {
            return 1.0;
        }
        if direction_cosine <= self.cos_outer {
            return 0.0;
        }
        let attenuation = (direction_cosine - self.cos_outer) / (self.cos_inner - self.cos_outer);
        attenuation * attenuation
    }
}

fn finite_angle(angle: f32) -> f32 {
    if angle.is_finite() {
        angle
    } else {
        0.0
    }
}
