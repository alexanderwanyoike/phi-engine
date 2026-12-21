//! Sound file playback plugin with headless fallback.

mod audio_settings;
mod backend;
mod bus_name;
mod bus_settings;
#[cfg(test)]
mod capture_backend;
mod decode;
mod events;
mod ogg_decoder;
mod ogg_length;
mod playback_system;
mod player;
mod sound;
mod sound_handle;
#[cfg(test)]
mod test_files;
mod volume;

pub use audio_settings::AudioSettings;
pub use backend::AudioOutput;
pub use bus_name::{BusName, BusNameError};
pub use bus_settings::BusSettings;
pub use events::{PlaySound, SoundId, SoundIds, StopSound};
pub use playback_system::is_sound_active;
pub use sound::{Sound, SoundFormat};
pub use volume::{Volume, VolumeError};

use phi_core::{App, Plugin, Stage};
use serde::{Deserialize, Serialize};

/// Observable stats (useful in tests and RPC/MCP diagnostics even when running headlessly).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AudioStats {
    pub hardware_available: bool,
    pub total_played: u64,
    pub last_sound: Option<String>,
    /// The length of the last sound file, from its frames or the last page of its Ogg.
    pub last_sound_seconds: Option<f64>,
}

#[derive(Default)]
pub struct AudioPlugin {
    pub headless: bool,
}

impl Plugin for AudioPlugin {
    fn name(&self) -> &'static str {
        "phi_audio"
    }

    fn build(&self, app: &mut App) {
        app.world
            .resource_or_default::<phi_asset::AssetServer>()
            .add_loader(sound::SoundLoader);
        let output = AudioOutput::try_open(self.headless);
        app.insert_resource(AudioStats {
            hardware_available: output.is_available(),
            total_played: 0,
            last_sound: None,
            last_sound_seconds: None,
        });
        app.insert_resource(output);
        app.add_system(Stage::PostUpdate, playback_system::update_audio);
    }
}
