use serde::{Deserialize, Serialize};

/// The name of an audio bus of `[audio.buses]`, such as `music`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BusName(String);

impl BusName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
