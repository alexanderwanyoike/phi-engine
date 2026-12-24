use std::sync::Arc;

use kira::command::{CommandWriter, ValueChangeCommand};
use kira::sound::PlaybackState;
use kira::{Decibels, Tween, Value};

use super::shared::Shared;
use crate::ogg_decoder::OggStreamError;

/// Controls a pulled Ogg from the game, as a kira handle does.
pub(crate) struct PulledOggHandle {
    pub(super) volume: CommandWriter<ValueChangeCommand<Decibels>>,
    pub(super) stop: CommandWriter<Tween>,
    pub(super) shared: Arc<Shared>,
}

impl PulledOggHandle {
    pub(crate) fn state(&self) -> PlaybackState {
        self.shared.state()
    }

    pub(crate) fn set_volume(&mut self, volume: Decibels, tween: Tween) {
        self.volume.write(ValueChangeCommand {
            target: Value::Fixed(volume),
            tween,
        });
    }

    pub(crate) fn stop(&mut self, tween: Tween) {
        self.stop.write(tween);
    }

    pub(crate) fn pop_error(&mut self) -> Option<OggStreamError> {
        self.shared.take_error()
    }

    /// The file frames that the sound passed, over all passes of a loop.
    #[cfg(any(test, feature = "test_hooks"))]
    pub(crate) fn frames(&self) -> u64 {
        self.shared.frames()
    }
}
