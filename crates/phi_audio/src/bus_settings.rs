use serde::Serialize;

use crate::Volume;

/// The start values of one bus of `[audio.buses]`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct BusSettings {
    pub volume: Volume,
}
