//! Sound file playback plugin with headless fallback.

mod audio_command;
mod audio_error;
mod audio_settings;
mod audio_state;
mod backend;
mod bus_fade;
mod bus_name;
mod bus_settings;
#[cfg(test)]
mod capture_backend;
mod decode;
mod fade;
mod fade_seconds;
mod level;
mod mixer;
mod mixer_bus;
mod mixer_sound;
mod mixer_system;
mod ogg_decoder;
mod ogg_length;
mod output_system;
mod playback_system;
mod player;
#[cfg(any(test, target_arch = "wasm32"))]
mod pulled_ogg;
mod sound;
mod sound_entry;
mod sound_event;
mod sound_file;
mod sound_handle;
mod sound_id;
mod sound_path;
mod sound_state;
mod sound_warnings;
#[cfg(test)]
mod test_files;
mod volume;
mod volume_change;

pub use audio_command::{AudioCommand, PlaySoundArgs, SetBusArgs};
pub use audio_error::AudioError;
pub use audio_settings::AudioSettings;
pub use audio_state::AudioState;
pub use backend::AudioOutput;
pub use bus_fade::BusFade;
pub use bus_name::{BusName, BusNameError};
pub use bus_settings::BusSettings;
pub use fade_seconds::{FadeSeconds, FadeSecondsError};
pub use mixer::AudioMixer;
pub use playback_system::{apply_audio_command, is_sound_active};
pub use sound::{Sound, SoundFormat};
pub use sound_entry::SoundEntry;
pub use sound_id::{SoundId, SoundIds};
pub use sound_path::{SoundPath, SoundPathError};
pub use sound_state::SoundState;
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
        let settings = app.world.resource_or_default::<AudioSettings>().clone();
        app.insert_resource(AudioMixer::new(&settings));
        let output = AudioOutput::try_open(self.headless);
        app.insert_resource(AudioStats {
            hardware_available: output.is_available(),
            total_played: 0,
            last_sound: None,
            last_sound_seconds: None,
        });
        app.insert_resource(output);
        app.add_system(Stage::PostUpdate, mixer_system::update_mixer);
        app.add_system(Stage::PostUpdate, output_system::sync_output);
    }
}
