use std::fmt;

use crate::slot_id::SlotId;

/// One place that the writer writes. Each place has at most one write in progress.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum FileKey {
    Save(SlotId),
    Settings,
}

impl fmt::Display for FileKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(id) => id.fmt(f),
            Self::Settings => f.write_str("settings.toml"),
        }
    }
}
