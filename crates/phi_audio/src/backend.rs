#[cfg(not(target_arch = "wasm32"))]
use crate::{synth::synthesize_sfx, SoundEffect};

#[cfg(not(target_arch = "wasm32"))]
pub struct AudioOutput {
    stream: Option<rodio::MixerDeviceSink>,
}

#[cfg(not(target_arch = "wasm32"))]
impl AudioOutput {
    pub fn try_open(headless: bool) -> Self {
        if headless {
            return Self { stream: None };
        }
        match rodio::DeviceSinkBuilder::open_default_sink() {
            Ok(stream) => {
                tracing::info!("Audio output initialized (rodio/cpal)");
                Self {
                    stream: Some(stream),
                }
            }
            Err(err) => {
                tracing::debug!(%err, "No audio output device available; running headless audio");
                Self { stream: None }
            }
        }
    }

    pub fn is_available(&self) -> bool {
        self.stream.is_some()
    }

    pub fn play(&self, sfx: SoundEffect) {
        let Some(stream) = &self.stream else { return };
        let source = rodio::buffer::SamplesBuffer::new(
            rodio::ChannelCount::new(1).expect("mono channel count"),
            rodio::SampleRate::new(44_100).expect("positive sample rate"),
            synthesize_sfx(sfx),
        );
        stream.mixer().add(source);
    }
}
