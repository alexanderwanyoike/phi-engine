use phi_audio::AudioMixer;
use phi_core::World;
use serde::{Deserialize, Serialize};

/// The `play_sound` command. `id` is the script ID of the sound.
#[derive(Debug, Deserialize)]
pub struct PlaySoundCommand {
    pub(crate) id: u64,
    pub(crate) path: String,
    pub(crate) volume: f32,
    #[serde(rename = "loop")]
    pub(crate) looped: bool,
    pub(crate) bus: Option<String>,
    pub(crate) fade_in_seconds: f32,
}

/// The `set_bus` command. A missing `volume` or `muted` keeps that value.
#[derive(Debug, Deserialize)]
pub struct SetBusCommand {
    pub(crate) bus: String,
    #[serde(default)]
    pub(crate) volume: Option<f32>,
    #[serde(default)]
    pub(crate) muted: Option<bool>,
    pub(crate) seconds: f32,
}

/// The `stop_bus` command.
#[derive(Debug, Deserialize)]
pub struct StopBusCommand {
    pub(crate) bus: String,
    pub(crate) fade_seconds: f32,
}

/// The `audio` step data: the master volume and the buses of the mixer, and the sounds of the
/// scripts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct WireAudio {
    volume: f32,
    buses: Vec<WireAudioBus>,
    sounds: Vec<WireSound>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct WireAudioBus {
    name: String,
    volume: f32,
    muted: bool,
}

/// A sound of the scripts by its script ID. A sound that ended is in one step with `playing`
/// false. `stopping` is true during a stop fade, from a script or from a tool.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct WireSound {
    pub(crate) id: u64,
    pub(crate) volume: f32,
    pub(crate) playing: bool,
    pub(crate) stopping: bool,
}

impl WireAudio {
    /// An app with no mixer has the master volume of a new mixer and no buses.
    pub(crate) fn read(world: &World, sounds: Vec<WireSound>) -> Self {
        let Some(mixer) = world.get_resource::<AudioMixer>() else {
            return Self {
                volume: 1.0,
                buses: Vec::new(),
                sounds,
            };
        };
        let buses = mixer
            .buses()
            .map(|(name, volume, muted)| WireAudioBus {
                name: name.as_str().to_owned(),
                volume,
                muted,
            })
            .collect();
        Self {
            volume: mixer.volume(),
            buses,
            sounds,
        }
    }

    /// Removes the sounds that ended, and gives their script IDs.
    pub(crate) fn remove_ended(&mut self) -> Vec<u64> {
        let (playing, ended): (Vec<_>, Vec<_>) = std::mem::take(&mut self.sounds)
            .into_iter()
            .partition(|sound| sound.playing);
        self.sounds = playing;
        ended.into_iter().map(|sound| sound.id).collect()
    }
}
