/// Each playback gets a new ID from `SoundIds`.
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

/// One ID source for sound commands from different callers.
#[derive(Debug, Default)]
pub struct SoundIds {
    last: u64,
}

impl SoundIds {
    /// Gives a new ID, or None when there are no free IDs.
    pub fn allocate(&mut self) -> Option<SoundId> {
        self.last = self.last.checked_add(1)?;
        Some(SoundId::new(self.last))
    }
}
