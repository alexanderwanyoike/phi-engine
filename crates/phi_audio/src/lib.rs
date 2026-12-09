//! Procedural synth & audio playback plugin with graceful headless fallback.

mod backend;
mod events;
mod playback_system;
#[cfg(not(target_arch = "wasm32"))]
mod player;
mod sound;
mod synth;

pub use backend::AudioOutput;
pub use events::{PlaySound, SoundId, StopSound};
pub use sound::{Sound, SoundFormat};
pub use synth::synthesize_sfx;

use phi_core::{App, Plugin, Stage};
use serde::{Deserialize, Serialize};

/// Built-in procedural sound effects (works out of the box with zero external audio assets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundEffect {
    Shoot,
    Hit,
    Explosion,
    Pickup,
    Dash,
    LevelUp,
    Jump,
}

impl SoundEffect {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "shoot" => Some(Self::Shoot),
            "hit" => Some(Self::Hit),
            "explosion" => Some(Self::Explosion),
            "pickup" => Some(Self::Pickup),
            "dash" => Some(Self::Dash),
            "level_up" | "levelup" => Some(Self::LevelUp),
            "jump" => Some(Self::Jump),
            _ => None,
        }
    }
}

/// Queue event for playing a sound effect on the current frame.
#[derive(Debug, Clone, Copy)]
pub struct PlaySoundEvent(pub SoundEffect);

/// Observable stats (useful in tests and RPC/MCP diagnostics even when running headlessly).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AudioStats {
    pub hardware_available: bool,
    pub total_played: u64,
    pub last_sound: Option<String>,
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
        });
        app.insert_resource(output);
        app.add_system(Stage::PostUpdate, playback_system::update_audio);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedural_sfx_generates_bounded_samples() {
        for sfx in [
            SoundEffect::Shoot,
            SoundEffect::Explosion,
            SoundEffect::Jump,
        ] {
            let samples = synthesize_sfx(sfx);
            assert!(samples.len() > 3000);
            assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        }
    }
}
