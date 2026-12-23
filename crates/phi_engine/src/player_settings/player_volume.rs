use phi_audio::{Volume, VolumeError};
use serde::{Deserialize, Serialize};

use super::short_form::short_form;

/// A volume of the settings file.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f64")]
pub(super) struct PlayerVolume(pub(super) Volume);

impl TryFrom<f32> for PlayerVolume {
    type Error = VolumeError;

    fn try_from(volume: f32) -> Result<Self, Self::Error> {
        Volume::new(volume).map(Self)
    }
}

impl From<PlayerVolume> for f64 {
    fn from(PlayerVolume(volume): PlayerVolume) -> Self {
        short_form(volume.get())
    }
}
