use serde::Deserialize;

/// One emitter of an effect file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    pub lifetime: f32,
    #[serde(default)]
    pub spread_degrees: f32,
}
