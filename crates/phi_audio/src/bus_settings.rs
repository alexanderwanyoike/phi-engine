use serde::{Deserialize, Serialize};

use crate::Volume;

/// The start values of one bus in `[audio.buses]`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BusSettings {
    #[serde(default)]
    pub volume: Volume,
}
