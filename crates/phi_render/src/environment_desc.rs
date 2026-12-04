use phi_core::Color;

/// The light and the colours around the scene of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentDesc {
    /// The background of a frame with no meshes.
    pub clear_color: Color,
    pub sky_zenith: Color,
    pub sky_horizon: Color,
    pub sky_horizon_glow: Color,
    /// The ambient light from above.
    pub sky_ambient: Color,
    /// The ambient light from below.
    pub ground_ambient: Color,
    /// The alpha is the part of the colour that the fog gives at a very large distance.
    pub fog_color: Color,
    /// 0 gives no fog.
    pub fog_density: f32,
}
