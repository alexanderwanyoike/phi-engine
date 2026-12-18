use serde::Deserialize;

/// `Local` particles move with their entity. `World` particles stay where they start.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleSpace {
    #[default]
    Local,
    World,
}
