use std::collections::BTreeSet;

/// The paths that already have a warning, so that each warning about a sound file comes once
/// for each path, also for a sound in a loop or in a busy game.
#[derive(Debug, Default)]
pub(crate) struct SoundWarnings {
    late: BTreeSet<String>,
    failed: BTreeSet<String>,
}

impl SoundWarnings {
    /// True the first time that a play of the path comes before its file is ready.
    pub(crate) fn first_late(&mut self, path: &str) -> bool {
        self.late.insert(path.to_owned())
    }

    /// True the first time that a play of the path ends at a load error.
    pub(crate) fn first_failed(&mut self, path: &str) -> bool {
        self.failed.insert(path.to_owned())
    }
}
