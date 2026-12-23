use serde::{Deserialize, Serialize};

use super::player_volume::PlayerVolume;

/// One bus of `[audio.buses]` in the settings file. A missing value keeps its setting.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct PlayerBusSettings {
    pub(super) volume: Option<PlayerVolume>,
    pub(super) muted: Option<bool>,
}
