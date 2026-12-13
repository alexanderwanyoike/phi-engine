use phi_core::Color;
use serde::{Deserialize, Serialize};

/// The sky, the ambient light and the fog of a 3D scene, as in the `Environment` resource of
/// Godot (MIT). A value that a scene file does not give gets its default.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Environment {
    /// Draw the experimental space background on GPU renderers.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub procedural_sky: bool,
    /// The sky colour straight up.
    pub sky_zenith: Color,
    /// The sky colour at the horizon.
    pub sky_horizon: Color,
    /// A band of light that the sky adds at the horizon. Black adds no band.
    pub sky_horizon_glow: Color,
    /// The ambient light from above.
    pub sky_ambient: Color,
    /// The ambient light from below.
    pub ground_ambient: Color,
    /// The intensity of procedural sky light. Zero keeps the legacy ambient light.
    pub sky_light_intensity: f32,
    /// The tilt of the sky light about the world X axis, in radians.
    pub sky_light_rotation: f32,
    /// The colour of the fog. The alpha is the part of the colour that the fog gives to a surface
    /// at a very large distance, as in `DistanceFog` of Bevy (MIT or Apache 2.0).
    pub fog_color: Color,
    /// How fast the fog increases with the distance from the camera, for each world unit.
    /// 0 gives no fog.
    pub fog_density: f32,
}

impl Default for Environment {
    /// A plain day sky with no glow and no fog.
    fn default() -> Self {
        let horizon = Color::rgb(0.37, 0.39, 0.41);
        Self {
            procedural_sky: false,
            sky_zenith: Color::rgb(0.12, 0.17, 0.26),
            sky_horizon: horizon,
            sky_horizon_glow: Color::BLACK,
            sky_ambient: Color::rgb(0.12, 0.17, 0.26),
            ground_ambient: Color::rgb(0.04, 0.035, 0.03),
            sky_light_intensity: 0.0,
            sky_light_rotation: 0.0,
            fog_color: horizon,
            fog_density: 0.0,
        }
    }
}
