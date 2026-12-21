use kira::sound::static_sound::StaticSoundHandle;
#[cfg(not(target_arch = "wasm32"))]
use kira::sound::streaming::StreamingSoundHandle;
use kira::sound::PlaybackState;
use kira::Tween;

#[cfg(not(target_arch = "wasm32"))]
use crate::ogg_decoder::OggStreamError;

/// The kira handle of a playing sound, static or streamed.
pub(crate) enum SoundHandle {
    Static(StaticSoundHandle),
    #[cfg(not(target_arch = "wasm32"))]
    Stream(StreamingSoundHandle<OggStreamError>),
}

impl SoundHandle {
    pub(crate) fn state(&self) -> PlaybackState {
        match self {
            Self::Static(handle) => handle.state(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.state(),
        }
    }

    pub(crate) fn stop(&mut self, tween: Tween) {
        match self {
            Self::Static(handle) => handle.stop(tween),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.stop(tween),
        }
    }
}
