use phi_core::Color;
use serde::{de, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::particle_effect::{check_color, read_effect, EffectFieldError};

// The effect files give colours as [r, g, b, a], so the tint of an effect uses that form too.
pub(crate) fn write_rgba<S: Serializer>(color: &Color, serializer: S) -> Result<S::Ok, S::Error> {
    [color.r, color.g, color.b, color.a].serialize(serializer)
}

pub(crate) fn read_rgba<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Color, D::Error> {
    let [r, g, b, a] = <[f32; 4]>::deserialize(deserializer)?;
    let color = Color::rgba(r, g, b, a);
    check_color(color).map_err(de::Error::custom)?;
    Ok(color)
}

pub(crate) fn read_tint(value: &Value) -> Result<Color, EffectFieldError> {
    let [r, g, b, a]: [f32; 4] = read_effect(value)?;
    let color = Color::rgba(r, g, b, a);
    check_color(color)?;
    Ok(color)
}

pub(crate) fn write_optional_rgba<S: Serializer>(
    color: &Option<Color>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match color {
        Some(color) => write_rgba(color, serializer),
        None => serializer.serialize_none(),
    }
}

/// Reads a `tint` field with the checks and the messages of an effect file.
pub(crate) fn read_optional_tint<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Color>, D::Error> {
    read_tint(&Value::deserialize(deserializer)?)
        .map(Some)
        .map_err(|error| de::Error::custom(error.within("tint")))
}
