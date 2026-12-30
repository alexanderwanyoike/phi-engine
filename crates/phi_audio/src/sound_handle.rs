use kira::sound::static_sound::StaticSoundHandle;
#[cfg(not(target_arch = "wasm32"))]
use kira::sound::streaming::StreamingSoundHandle;
use kira::sound::PlaybackState;
use kira::{Decibels, Tween};

use crate::ogg_decoder::OggStreamError;
#[cfg(target_arch = "wasm32")]
use crate::pulled_ogg::PulledOggHandle;

/// The handle of a playing sound: kira static or streamed, or a pulled Ogg in the browser.
pub(crate) enum SoundHandle {
    Static(StaticSoundHandle),
    #[cfg(not(target_arch = "wasm32"))]
    Stream(StreamingSoundHandle<OggStreamError>),
    #[cfg(target_arch = "wasm32")]
    Pulled(PulledOggHandle),
}

impl SoundHandle {
    pub(crate) fn state(&self) -> PlaybackState {
        match self {
            Self::Static(handle) => handle.state(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.state(),
            #[cfg(target_arch = "wasm32")]
            Self::Pulled(handle) => handle.state(),
        }
    }

    pub(crate) fn stop(&mut self, tween: Tween) {
        match self {
            Self::Static(handle) => handle.stop(tween),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.stop(tween),
            #[cfg(target_arch = "wasm32")]
            Self::Pulled(handle) => handle.stop(tween),
        }
    }

    pub(crate) fn set_volume(&mut self, volume: Decibels, tween: Tween) {
        match self {
            Self::Static(handle) => handle.set_volume(volume, tween),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.set_volume(volume, tween),
            #[cfg(target_arch = "wasm32")]
            Self::Pulled(handle) => handle.set_volume(volume, tween),
        }
    }

    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    pub(crate) fn pulled_frames(&self) -> Option<u64> {
        match self {
            Self::Pulled(handle) => Some(handle.frames()),
            _ => None,
        }
    }

    /// The decode error that stops a streamed sound. A static sound has no decode at play.
    pub(crate) fn take_error(&mut self) -> Option<OggStreamError> {
        match self {
            Self::Static(_) => None,
            #[cfg(not(target_arch = "wasm32"))]
            Self::Stream(handle) => handle.pop_error(),
            #[cfg(target_arch = "wasm32")]
            Self::Pulled(handle) => handle.pop_error(),
        }
    }
}
