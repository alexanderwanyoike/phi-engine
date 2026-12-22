use phi_asset::AssetServer;
use phi_audio::{AudioMixer, AudioOutput, BusFade, SoundEntry, SoundState, Volume};
use phi_core::World;
use serde::Serialize;

/// The `audio.state` result: the output, the master volume, the buses and the sounds.
#[derive(Serialize)]
pub(crate) struct AudioState {
    output: Output,
    volume: f32,
    buses: Vec<Bus>,
    sounds: Vec<Sound>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Output {
    Device,
    WaitingForPress,
    None,
}

#[derive(Serialize)]
struct Bus {
    name: String,
    volume: f32,
    muted: bool,
    fade: Option<Fade>,
}

#[derive(Serialize)]
struct Fade {
    to: f32,
    seconds_left: f32,
}

#[derive(Serialize)]
struct Sound {
    id: u64,
    path: Option<String>,
    bus: Option<String>,
    volume: f32,
    output_volume: f32,
    state: &'static str,
    #[serde(rename = "loop")]
    looped: bool,
    seconds: f64,
}

impl AudioState {
    /// A game with no mixer has the master volume of a new mixer, no buses and no sounds, as a
    /// script reads it.
    pub(crate) fn read(world: &World) -> Self {
        let output = output(world.get_resource::<AudioOutput>());
        let Some(mixer) = world.get_resource::<AudioMixer>() else {
            return Self {
                output,
                volume: Volume::FULL.get(),
                buses: Vec::new(),
                sounds: Vec::new(),
            };
        };
        let server = world.get_resource::<AssetServer>();
        let buses = mixer
            .buses()
            .map(|(name, volume, muted)| Bus {
                name: name.as_str().to_owned(),
                volume,
                muted,
                fade: mixer.bus_fade(name).map(Fade::from),
            })
            .collect();
        let sounds = mixer
            .sounds()
            .map(|entry| Sound::read(&entry, server))
            .collect();
        Self {
            output,
            volume: mixer.volume(),
            buses,
            sounds,
        }
    }
}

fn output(output: Option<&AudioOutput>) -> Output {
    match output {
        Some(output) if !output.is_started() => Output::WaitingForPress,
        Some(output) if output.is_available() => Output::Device,
        _ => Output::None,
    }
}

impl From<BusFade> for Fade {
    fn from(fade: BusFade) -> Self {
        Self {
            to: fade.to,
            seconds_left: fade.seconds_left,
        }
    }
}

impl Sound {
    fn read(entry: &SoundEntry, server: Option<&AssetServer>) -> Self {
        Self {
            id: entry.id.get(),
            path: server
                .and_then(|server| server.path(entry.sound))
                .map(ToString::to_string),
            bus: entry.bus.map(|bus| bus.as_str().to_owned()),
            volume: entry.volume,
            output_volume: entry.output_volume,
            state: match entry.state {
                SoundState::Waiting => "waiting",
                SoundState::Playing => "playing",
                SoundState::Stopping => "stopping",
            },
            looped: entry.looped,
            seconds: entry.seconds,
        }
    }
}
