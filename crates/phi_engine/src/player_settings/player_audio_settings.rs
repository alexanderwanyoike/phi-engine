use std::collections::BTreeMap;

use phi_audio::{
    apply_audio_command, AudioCommand, AudioMixer, AudioSettings, BusName, FadeSeconds, SetBusArgs,
    Volume,
};
use phi_core::World;
use serde::{Deserialize, Serialize};

use super::player_bus_settings::PlayerBusSettings;
use super::player_volume::PlayerVolume;

/// The `[audio]` table of the settings file. A missing value keeps its setting.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct PlayerAudioSettings {
    /// The master volume.
    volume: Option<PlayerVolume>,
    buses: BTreeMap<BusName, PlayerBusSettings>,
}

impl PlayerAudioSettings {
    /// Changes the mixer at once, so this also ends the fades of the buses.
    pub(super) fn apply(&self, world: &mut World) {
        let master = self
            .volume
            .map(|PlayerVolume(volume)| AudioCommand::SetVolume { volume });
        let buses = self.buses.iter().map(|(bus, settings)| {
            AudioCommand::SetBus(SetBusArgs {
                bus: bus.clone(),
                volume: settings.volume.map(|PlayerVolume(volume)| volume),
                muted: settings.muted,
                seconds: FadeSeconds::ZERO,
            })
        });
        for command in master.into_iter().chain(buses) {
            // An update of the game can remove a bus, and that must not stop the game.
            if let Err(error) = apply_audio_command(world, command) {
                tracing::warn!(%error, "Phi does not use the saved volume of an audio bus");
            }
        }
    }
}

impl From<&AudioSettings> for PlayerAudioSettings {
    /// The volumes that the game starts with.
    fn from(settings: &AudioSettings) -> Self {
        let buses = settings.buses().iter().map(|(name, bus)| {
            let bus = PlayerBusSettings {
                volume: Some(PlayerVolume(bus.volume)),
                muted: Some(false),
            };
            (name.clone(), bus)
        });
        Self {
            volume: Some(PlayerVolume(Volume::FULL)),
            buses: buses.collect(),
        }
    }
}

impl From<&AudioMixer> for PlayerAudioSettings {
    /// A bus that fades gives the volume at the end of its fade.
    fn from(mixer: &AudioMixer) -> Self {
        let buses = mixer.buses().map(|(name, volume, muted)| {
            let volume = mixer.bus_fade(name).map_or(volume, |fade| fade.to);
            let bus = PlayerBusSettings {
                volume: Some(mixer_volume(volume)),
                muted: Some(muted),
            };
            (name.clone(), bus)
        });
        Self {
            volume: Some(mixer_volume(mixer.volume())),
            buses: buses.collect(),
        }
    }
}

fn mixer_volume(volume: f32) -> PlayerVolume {
    PlayerVolume::try_from(volume).expect("the mixer has only volumes that `Volume` accepts")
}
