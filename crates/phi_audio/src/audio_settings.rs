use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{BusName, BusNameError, BusSettings, Volume, VolumeError};

/// A guard against a wrong file. kira itself allows 128 sub-tracks.
const MAX_BUSES: usize = 32;

/// The `[audio]` table of `phi.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AudioTable")]
pub struct AudioSettings {
    buses: BTreeMap<BusName, BusSettings>,
}

#[derive(Debug, Error, PartialEq)]
pub(crate) enum AudioSettingsError {
    #[error("[audio.buses]: {0}")]
    BusName(#[from] BusNameError),
    #[error("[audio.buses] has {0} buses. Phi allows {MAX_BUSES}.")]
    BusCount(usize),
    #[error("[audio.buses] {}: {source}", .bus.as_str())]
    Volume { bus: BusName, source: VolumeError },
}

impl AudioSettings {
    /// The buses by name, in sorted order.
    pub fn buses(&self) -> &BTreeMap<BusName, BusSettings> {
        &self.buses
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AudioTable {
    #[serde(default)]
    buses: BTreeMap<String, BusTable>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(expecting = "a bus table such as { volume = 0.8 }")]
struct BusTable {
    volume: Option<f32>,
}

impl TryFrom<AudioTable> for AudioSettings {
    type Error = AudioSettingsError;

    fn try_from(table: AudioTable) -> Result<Self, Self::Error> {
        if table.buses.len() > MAX_BUSES {
            return Err(AudioSettingsError::BusCount(table.buses.len()));
        }
        let buses = table
            .buses
            .into_iter()
            .map(|(name, bus)| {
                let name = BusName::new(&name)?;
                let volume = match bus.volume {
                    None => Volume::FULL,
                    Some(value) => match Volume::new(value) {
                        Ok(volume) => volume,
                        Err(source) => {
                            return Err(AudioSettingsError::Volume { bus: name, source });
                        }
                    },
                };
                Ok((name, BusSettings { volume }))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { buses })
    }
}
