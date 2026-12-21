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

/// The `audio` step data: the master volume and the buses of the mixer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct WireAudio {
    volume: f32,
    buses: Vec<WireAudioBus>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct WireAudioBus {
    name: String,
    volume: f32,
    muted: bool,
}

impl WireAudio {
    /// An app with no mixer has the master volume of a new mixer and no buses.
    pub(crate) fn read(world: &World) -> Self {
        let Some(mixer) = world.get_resource::<AudioMixer>() else {
            return Self {
                volume: 1.0,
                buses: Vec::new(),
            };
        };
        let buses = mixer
            .bus_names()
            .filter_map(|name| {
                Some(WireAudioBus {
                    name: name.as_str().to_owned(),
                    volume: mixer.bus_volume(name)?,
                    muted: mixer.bus_muted(name)?,
                })
            })
            .collect();
        Self {
            volume: mixer.volume(),
            buses,
        }
    }
}
