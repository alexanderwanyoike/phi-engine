use std::collections::BTreeMap;

use thiserror::Error;

use crate::{PlaySound, Sound, SoundId};

pub struct AudioOutput {
    #[cfg(not(target_arch = "wasm32"))]
    stream: Option<rodio::MixerDeviceSink>,
    playing: BTreeMap<SoundId, Playing>,
}

enum Playing {
    #[cfg(not(target_arch = "wasm32"))]
    Native(rodio::Player),
    SilentLoop,
}

impl Playing {
    fn is_playing(&self) -> bool {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::Native(player) => !player.empty(),
            Self::SilentLoop => true,
        }
    }
}

#[derive(Debug, Error)]
pub(crate) enum PlaybackError {
    #[error("sound volume must be finite and nonnegative, got {0}")]
    InvalidVolume(f32),
    #[cfg(not(target_arch = "wasm32"))]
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
        #[cfg(not(target_arch = "wasm32"))]
        let stream = if headless {
            None
        } else {
            match rodio::DeviceSinkBuilder::open_default_sink() {
                Ok(stream) => {
                    tracing::info!("Audio output initialized (rodio/cpal)");
                    Some(stream)
                }
                Err(err) => {
                    tracing::debug!(%err, "No audio output device available; running headless audio");
                    None
                }
            }
        };
        #[cfg(target_arch = "wasm32")]
        let _ = headless;
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            stream,
            playing: BTreeMap::new(),
        }
    }

    pub fn is_available(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.stream.is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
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

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(stream) = &self.stream {
            let player = crate::player::start(stream.mixer(), sound, event.volume, event.looped)?;
            self.playing.insert(event.id, Playing::Native(player));
            return Ok(());
        }
        #[cfg(target_arch = "wasm32")]
        let _ = sound;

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
