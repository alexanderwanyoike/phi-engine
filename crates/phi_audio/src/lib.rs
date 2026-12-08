//! Procedural synth & audio playback plugin with graceful headless fallback.

mod backend;
mod sound;
mod synth;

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
    pub last_sound: Option<SoundEffect>,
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
        #[cfg(not(target_arch = "wasm32"))]
        let hardware_available = {
            let output = backend::AudioOutput::try_open(self.headless);
            let ok = output.is_available();
            app.insert_resource(output);
            ok
        };
        #[cfg(target_arch = "wasm32")]
        let hardware_available = false;

        app.insert_resource(AudioStats {
            hardware_available,
            total_played: 0,
            last_sound: None,
        });

        app.add_system(Stage::PostUpdate, |world| {
            let events = world.drain_events::<PlaySoundEvent>();
            if events.is_empty() {
                return;
            }
            for PlaySoundEvent(sfx) in events {
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(output) = world.get_resource::<backend::AudioOutput>() {
                    output.play(sfx);
                }
                if let Some(stats) = world.get_resource_mut::<AudioStats>() {
                    stats.total_played += 1;
                    stats.last_sound = Some(sfx);
                }
            }
        });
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
