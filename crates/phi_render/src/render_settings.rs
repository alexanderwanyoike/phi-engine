use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::RenderLevel;

/// The maximum rendering level that the player requests.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderPreference {
    #[default]
    Auto,
    Full,
    Standard,
    Basic,
}

impl RenderPreference {
    pub fn forced(self) -> Option<RenderLevel> {
        match self {
            Self::Auto => None,
            Self::Full => Some(RenderLevel::Full),
            Self::Standard => Some(RenderLevel::Standard),
            Self::Basic => Some(RenderLevel::Basic),
        }
    }
}

#[derive(Debug, Error)]
#[error("render level must be auto, full, standard or basic")]
pub struct ParseRenderPreferenceError;

impl std::str::FromStr for RenderPreference {
    type Err = ParseRenderPreferenceError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "auto" => Ok(Self::Auto),
            "full" => Ok(Self::Full),
            "standard" => Ok(Self::Standard),
            "basic" => Ok(Self::Basic),
            _ => Err(ParseRenderPreferenceError),
        }
    }
}

/// The render settings of a game, from the project and player.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RenderSettings {
    pub level: RenderPreference,
}
