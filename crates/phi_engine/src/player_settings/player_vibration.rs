use phi_input::{VibrationError, VibrationStrength};
use serde::{Deserialize, Serialize};

use super::short_form::short_form;

/// The vibration strength of the settings file.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f64")]
pub(super) struct PlayerVibration(pub(super) VibrationStrength);

impl TryFrom<f32> for PlayerVibration {
    type Error = VibrationError;

    fn try_from(strength: f32) -> Result<Self, Self::Error> {
        VibrationStrength::new(strength).map(Self)
    }
}

impl From<PlayerVibration> for f64 {
    fn from(PlayerVibration(strength): PlayerVibration) -> Self {
        short_form(strength.get())
    }
}
