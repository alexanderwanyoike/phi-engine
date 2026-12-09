use serde::{Deserialize, Serialize};

/// The tone mapping curve of a scene.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tonemap {
    #[default]
    Aces = 0,
    PbrNeutral = 1,
    TonyMcMapface = 2,
}
