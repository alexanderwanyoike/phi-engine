#[cfg(not(target_arch = "wasm32"))]
use crate::synth::synthesize_sfx;
#[cfg(not(target_arch = "wasm32"))]
use crate::SoundEffect;

#[cfg(not(target_arch = "wasm32"))]
pub struct AudioOutput {
    _stream: Option<rodio::OutputStream>,
    handle: Option<rodio::OutputStreamHandle>,
}

#[cfg(not(target_arch = "wasm32"))]
impl AudioOutput {
    pub fn try_open(headless: bool) -> Self {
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

    pub fn is_available(&self) -> bool {
        self.handle.is_some()
    }

    pub fn play(&self, sfx: SoundEffect) {
        let Some(handle) = self.handle.as_ref() else {
            return;
        };
        let samples = synthesize_sfx(sfx);
        let source = rodio::buffer::SamplesBuffer::new(1, 44_100, samples);
        let _ = handle.play_raw(source);
    }
}
