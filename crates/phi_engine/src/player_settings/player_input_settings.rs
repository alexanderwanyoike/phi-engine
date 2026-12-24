use phi_core::World;
use phi_input::Vibration;
use serde::{Deserialize, Serialize};

use super::player_vibration::PlayerVibration;

/// The `[input]` table of the settings file.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PlayerInputSettings {
    vibration: Option<PlayerVibration>,
}

impl PlayerInputSettings {
    pub(super) fn apply(&self, world: &mut World) {
        if let Some(PlayerVibration(strength)) = self.vibration {
            world
                .resource_or_default::<Vibration>()
                .set_strength(strength);
        }
    }
}

impl From<&Vibration> for PlayerInputSettings {
    fn from(vibration: &Vibration) -> Self {
        Self {
            vibration: Some(PlayerVibration(vibration.strength())),
        }
    }
}
