#[cfg(any(test, feature = "test_hooks"))]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

use kira::sound::PlaybackState;

use crate::ogg_decoder::OggStreamError;

const PLAYING: u8 = 0;
const STOPPING: u8 = 1;
const STOPPED: u8 = 2;

/// What the sound in the mixer and its handle in the game both read.
#[derive(Debug, Default)]
pub(super) struct Shared {
    state: AtomicU8,
    /// The file frames that the sound passed, over all passes of a loop.
    #[cfg(any(test, feature = "test_hooks"))]
    frames: AtomicU64,
    /// The decode error that stopped the sound. It is rare, so a lock is good enough.
    error: Mutex<Option<OggStreamError>>,
}

impl Shared {
    pub(super) fn state(&self) -> PlaybackState {
        match self.state.load(Ordering::SeqCst) {
            PLAYING => PlaybackState::Playing,
            STOPPING => PlaybackState::Stopping,
            _ => PlaybackState::Stopped,
        }
    }

    pub(super) fn set_state(&self, state: PlaybackState) {
        let value = match state {
            PlaybackState::Stopping => STOPPING,
            PlaybackState::Stopped => STOPPED,
            _ => PLAYING,
        };
        self.state.store(value, Ordering::SeqCst);
    }

    #[cfg(any(test, feature = "test_hooks"))]
    pub(super) fn frames(&self) -> u64 {
        self.frames.load(Ordering::SeqCst)
    }

    /// Counts only in the tests and in the test-hooks build.
    pub(super) fn add_frame(&self) {
        #[cfg(any(test, feature = "test_hooks"))]
        self.frames.fetch_add(1, Ordering::SeqCst);
    }

    pub(super) fn stop_at(&self, error: OggStreamError) {
        *self
            .error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(error);
        self.set_state(PlaybackState::Stopped);
    }

    pub(super) fn take_error(&self) -> Option<OggStreamError> {
        self.error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
    }
}
