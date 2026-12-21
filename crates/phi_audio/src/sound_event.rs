use phi_asset::Handle;

use crate::{Sound, SoundId};

/// A change of a sound in the mixer that the output and the stats follow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SoundEvent {
    Started {
        id: SoundId,
        sound: Handle<Sound>,
    },
    Ended {
        id: SoundId,
        sound: Handle<Sound>,
        reason: EndReason,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EndReason {
    /// A one-shot reached the duration of its file, or the browser dropped a one-shot before
    /// the first press. kira plays the rest of the sound, so its tail is not cut.
    Finished,
    /// A stop, the end of a stop fade, or a new play with the same ID.
    Stopped,
    /// The file did not load.
    Failed,
}
