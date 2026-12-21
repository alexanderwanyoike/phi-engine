use kira::sound::static_sound::StaticSoundHandle;
#[cfg(not(target_arch = "wasm32"))]
use kira::sound::streaming::StreamingSoundHandle;
use kira::sound::PlaybackState;
use kira::{Decibels, Tween};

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

    pub(crate) fn set_volume(&mut self, volume: Decibels, tween: Tween) {
        match self {
            Self::Static(handle) => handle.set_volume(volume, tween),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.set_volume(volume, tween),
        }
    }

    /// The decode error that stops a streamed sound. A static sound has no decode at play.
    pub(crate) fn take_error(&mut self) -> Option<OggStreamError> {
        match self {
            Self::Static(_) => None,
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.pop_error(),
        }
    }
}
