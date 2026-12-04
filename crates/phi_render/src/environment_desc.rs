use phi_core::Color;

/// The light and the colours around the scene of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentDesc {
    /// The background of a frame with no meshes.
    pub clear_color: Color,
    pub sky_zenith: Color,
    pub sky_horizon: Color,
    /// The ambient light from above.
    pub sky_ambient: Color,
    /// The ambient light from below.
    pub ground_ambient: Color,
}
