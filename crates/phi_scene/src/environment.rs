use phi_core::Color;
use serde::{Deserialize, Serialize};

/// The sky, the ambient light and the fog of a 3D scene, as in the `Environment` resource of
/// Godot (MIT). A value that a scene file does not give gets its default.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Environment {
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
    /// The turn of the sky and its light about the world Y axis, in radians. A positive turn is
    /// counter-clockwise seen from above, as `Quat::from_rotation_y`.
    #[serde(skip_serializing_if = "is_zero", deserialize_with = "deserialize_turn")]
    pub sky_turn: f32,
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
            sky_zenith: Color::rgb(0.12, 0.17, 0.26),
            sky_horizon: horizon,
            sky_horizon_glow: Color::BLACK,
            sky_ambient: Color::rgb(0.12, 0.17, 0.26),
            ground_ambient: Color::rgb(0.04, 0.035, 0.03),
            sky_light_intensity: 0.0,
            sky_light_rotation: 0.0,
            sky_turn: 0.0,
            fog_color: horizon,
            fog_density: 0.0,
        }
    }
}

fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

fn deserialize_turn<'de, D: serde::Deserializer<'de>>(input: D) -> Result<f32, D::Error> {
    finite_turn(f32::deserialize(input)?)
}

pub(crate) fn deserialize_optional_turn<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<Option<f32>, D::Error> {
    Option::<f32>::deserialize(input)?
        .map(finite_turn)
        .transpose()
}

fn finite_turn<E: serde::de::Error>(turn: f32) -> Result<f32, E> {
    if turn.is_finite() {
        Ok(turn)
    } else {
        Err(E::custom("sky_turn must be a finite number of radians"))
    }
}

/// Writes the lighting values of a live state, such as `engine.state`. A live state always has
/// `sky_turn`, so an agent can tell a turn of 0 from a field that is not there.
pub fn serialize_live_lighting<S: serde::Serializer>(
    lighting: &Environment,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut value = serde_json::to_value(lighting).map_err(serde::ser::Error::custom)?;
    if let Some(fields) = value.as_object_mut() {
        fields.insert("sky_turn".to_owned(), lighting.sky_turn.into());
    }
    value.serialize(serializer)
}
