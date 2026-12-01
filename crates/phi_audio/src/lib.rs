//! Lightweight procedural synth & audio playback plugin with graceful headless fallback.

use phi_core::{App, Plugin, Stage};
use serde::{Deserialize, Serialize};

/// Built-in procedural neon sound effects (requires zero external audio assets).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundEffect {
    Shoot,
    Hit,
    Explosion,
    Pickup,
    Dash,
    LevelUp,
}

impl SoundEffect {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "shoot" => Some(Self::Shoot),
            "hit" => Some(Self::Hit),
            "explosion" => Some(Self::Explosion),
            "pickup" => Some(Self::Pickup),
            "dash" => Some(Self::Dash),
            "level_up" | "levelup" => Some(Self::LevelUp),
            _ => None,
        }
    }
}

/// Queue event for playing a sound effect on the current frame.
#[derive(Debug, Clone, Copy)]
pub struct PlaySoundEvent(pub SoundEffect);

/// Observable stats (useful in tests and MCP diagnostics even when running headlessly).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AudioStats {
    pub hardware_available: bool,
    pub total_played: u64,
    pub last_sound: Option<SoundEffect>,
}

/// Synthesizes crisp mono PCM samples at 44.1 kHz for procedural arcade SFX.
pub fn synthesize_sfx(sfx: SoundEffect) -> Vec<f32> {
    const SR: f32 = 44_100.0;
    let (dur, f0, f1, noise_mix) = match sfx {
        SoundEffect::Shoot => (0.09, 980.0, 240.0, 0.08),
        SoundEffect::Hit => (0.07, 320.0, 110.0, 0.35),
        SoundEffect::Explosion => (0.24, 180.0, 38.0, 0.72),
        SoundEffect::Pickup => (0.14, 520.0, 1240.0, 0.0),
        SoundEffect::Dash => (0.13, 280.0, 740.0, 0.25),
        SoundEffect::LevelUp => (0.30, 440.0, 1320.0, 0.0),
    };

    let count = (SR * dur) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut seed = 0x1234_5678u32;

    for i in 0..count {
        let t = i as f32 / count as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += std::f32::consts::TAU * freq / SR;

        // Simple xorshift noise
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = ((seed as f32 / u32::MAX as f32) * 2.0) - 1.0;

        let tone = phase.sin() * 0.6 + (phase * 2.0).sin() * 0.25;
        let env = (1.0 - t).powf(1.8);
        let sample = (tone * (1.0 - noise_mix) + noise * noise_mix) * env * 0.25;
        out.push(sample);
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
struct AudioOutput {
    _stream: Option<rodio::OutputStream>,
    handle: Option<rodio::OutputStreamHandle>,
}

#[cfg(not(target_arch = "wasm32"))]
impl AudioOutput {
    fn try_open(headless: bool) -> Self {
        if headless {
            return Self {
                _stream: None,
                handle: None,
            };
        }
        match rodio::OutputStream::try_default() {
            Ok((stream, handle)) => {
                tracing::info!("Audio output initialized (rodio/cpal)");
                Self {
                    _stream: Some(stream),
                    handle: Some(handle),
                }
            }
            Err(err) => {
                tracing::debug!(%err, "No audio output device available; running headless audio");
                Self {
                    _stream: None,
                    handle: None,
                }
            }
        }
    }

    fn play(&self, sfx: SoundEffect) {
        let Some(handle) = self.handle.as_ref() else {
            return;
        };
        let samples = synthesize_sfx(sfx);
        let source = rodio::buffer::SamplesBuffer::new(1, 44_100, samples);
        let _ = handle.play_raw(source);
    }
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
        #[cfg(not(target_arch = "wasm32"))]
        let hardware_available = {
            let output = AudioOutput::try_open(self.headless);
            let ok = output.handle.is_some();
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
                if let Some(output) = world.get_resource::<AudioOutput>() {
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
        let samples = synthesize_sfx(SoundEffect::Explosion);
        assert!(samples.len() > 4000);
        assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }
}
