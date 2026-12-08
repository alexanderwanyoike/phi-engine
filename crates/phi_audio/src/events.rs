use phi_asset::Handle;

use crate::Sound;

/// Assign a new ID to each playback. A stop for that ID in the same frame cancels it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SoundId(u64);

impl SoundId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlaySound {
    pub id: SoundId,
    pub sound: Handle<Sound>,
    pub volume: f32,
    pub looped: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct StopSound {
    pub id: SoundId,
}
