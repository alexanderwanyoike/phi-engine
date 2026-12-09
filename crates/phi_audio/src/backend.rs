use std::collections::BTreeMap;

use thiserror::Error;

use crate::{PlaySound, Sound, SoundId};

pub struct AudioOutput {
    stream: Option<rodio::MixerDeviceSink>,
    playing: BTreeMap<SoundId, Playing>,
    start: OutputStart,
}

enum OutputStart {
    WaitingForGesture { headless: bool },
    Started,
}

enum Playing {
    Device(rodio::Player),
    SilentLoop,
}

impl Playing {
    fn is_playing(&self) -> bool {
        match self {
            Self::Device(player) => !player.empty(),
            Self::SilentLoop => true,
        }
    }
}

#[derive(Debug, Error)]
pub(crate) enum PlaybackError {
    #[error("sound volume must be finite and nonnegative, got {0}")]
    InvalidVolume(f32),
    #[error(transparent)]
    Decode(#[from] rodio::decoder::DecoderError),
}

impl Default for AudioOutput {
    fn default() -> Self {
        Self::try_open(true)
    }
}

impl AudioOutput {
    pub fn try_open(headless: bool) -> Self {
        if cfg!(target_arch = "wasm32") && !headless {
            Self::waiting_for_gesture(false)
        } else {
            Self {
                stream: if headless { None } else { open_stream() },
                playing: BTreeMap::new(),
                start: OutputStart::Started,
            }
        }
    }

    fn waiting_for_gesture(headless: bool) -> Self {
        Self {
            stream: None,
            playing: BTreeMap::new(),
            start: OutputStart::WaitingForGesture { headless },
        }
    }

    /// Starts the browser output on a user gesture. Returns whether a device is available.
    pub fn resume(&mut self) -> bool {
        if let OutputStart::WaitingForGesture { headless } = self.start {
            if !headless {
                self.stream = open_stream();
            }
            self.start = OutputStart::Started;
        }
        self.is_available()
    }

    pub(crate) fn is_started(&self) -> bool {
        matches!(self.start, OutputStart::Started)
    }

    pub fn is_available(&self) -> bool {
        self.stream.is_some()
    }

    pub fn is_playing(&self, id: SoundId) -> bool {
        self.playing.get(&id).is_some_and(Playing::is_playing)
    }

    pub(crate) fn play_file(
        &mut self,
        event: PlaySound,
        sound: &Sound,
    ) -> Result<(), PlaybackError> {
        if !event.volume.is_finite() || event.volume < 0.0 {
            return Err(PlaybackError::InvalidVolume(event.volume));
        }

        if let Some(stream) = &self.stream {
            let player = crate::player::start(stream.mixer(), sound, event.volume, event.looped)?;
            self.playing.insert(event.id, Playing::Device(player));
            return Ok(());
        }

        if event.looped {
            self.playing.insert(event.id, Playing::SilentLoop);
        } else {
            self.playing.remove(&event.id);
        }
        Ok(())
    }

    pub(crate) fn stop(&mut self, id: SoundId) {
        self.playing.remove(&id);
    }

    pub(crate) fn prune_finished(&mut self) {
        self.playing.retain(|_, player| player.is_playing());
    }
}

fn open_stream() -> Option<rodio::MixerDeviceSink> {
    // rodio opens and starts the cpal stream in this call.
    match rodio::DeviceSinkBuilder::open_default_sink() {
        Ok(stream) => {
            tracing::info!("Audio output initialized (rodio/cpal)");
            Some(stream)
        }
        Err(error) => {
            tracing::debug!(%error, "No audio output device available; running headless audio");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_core::App;

    use super::*;
    use crate::{is_sound_active, AudioPlugin, AudioStats, StopSound};

    #[test]
    fn before_the_gesture_one_shots_are_dropped_and_loops_wait() {
        let path = "assets/sounds/jump.wav";
        let reader = MemoryReader::default();
        reader
            .insert(
                path,
                include_bytes!("../../../templates/3d/assets/sounds/jump.wav").to_vec(),
            )
            .unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(AudioPlugin { headless: true });
        app.insert_resource(AudioOutput::waiting_for_gesture(true));
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let sound = server.load::<Sound>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();

        let once = SoundId::new(1);
        let repeated = SoundId::new(2);
        let cancelled = SoundId::new(3);
        for (id, looped) in [(once, false), (repeated, true), (cancelled, true)] {
            app.world.send_event(PlaySound {
                id,
                sound,
                volume: 1.0,
                looped,
            });
        }
        app.tick(0.016);
        assert_eq!(
            app.world.get_resource::<AudioStats>().unwrap().total_played,
            0
        );
        assert!(!is_sound_active(&app.world, once));
        assert!(is_sound_active(&app.world, repeated));
        assert!(!app
            .world
            .get_resource::<AudioOutput>()
            .unwrap()
            .is_playing(repeated));

        app.world.send_event(StopSound { id: cancelled });
        app.tick(0.016);
        app.world
            .get_resource_mut::<AudioOutput>()
            .unwrap()
            .resume();
        app.tick(0.016);
        assert_eq!(
            app.world.get_resource::<AudioStats>().unwrap().total_played,
            1
        );
        let output = app.world.get_resource::<AudioOutput>().unwrap();
        assert!(output.is_playing(repeated));
        assert!(!output.is_playing(once));
        assert!(!output.is_playing(cancelled));
    }
}
