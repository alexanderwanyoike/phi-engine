use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{BusName, BusSettings, Volume};

/// A guard against a wrong file. kira itself allows 128 sub-tracks.
const MAX_BUSES: usize = 32;

/// The `[audio]` table of `phi.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AudioTable")]
pub struct AudioSettings {
    buses: BTreeMap<BusName, BusSettings>,
}

#[derive(Debug, Error, PartialEq)]
pub enum AudioSettingsError {
    #[error("[audio.buses]: {0:?} needs 1 to 32 letters, digits, _ or -, starting with a letter, such as music.")]
    BusName(String),
    #[error("[audio.buses] has {0} buses. Phi allows 32.")]
    BusCount(usize),
    #[error("[audio.buses] {bus}: volume needs a finite value of 0 or more, such as 0.8. It got {value}.")]
    Volume { bus: String, value: f32 },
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
                let volume = match bus.volume {
                    None => Volume::FULL,
                    Some(value) => {
                        Volume::new(value).ok_or_else(|| AudioSettingsError::Volume {
                            bus: name.clone(),
                            value,
                        })?
                    }
                };
                let name = BusName::new(&name).ok_or(AudioSettingsError::BusName(name))?;
                Ok((name, BusSettings { volume }))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { buses })
    }
}
