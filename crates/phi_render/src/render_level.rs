use serde::{Deserialize, Serialize};

/// The rendering level that a game uses.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderLevel {
    Full,
    Standard,
    Basic,
}

/// The platform rules for the GPU level choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Desktop,
    Browser,
    LinuxBrowser,
}

/// The levels that the platform can use, and the player's maximum level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probe {
    pub platform: Platform,
    pub full: bool,
    pub standard: bool,
    pub full_opt_in: bool,
    pub forced: Option<RenderLevel>,
}

/// Picks the highest available level that the player's settings permit.
pub fn choose_level(probe: &Probe) -> RenderLevel {
    let full_allowed = probe.platform != Platform::LinuxBrowser || probe.full_opt_in;
    if probe.full
        && full_allowed
        && !matches!(
            probe.forced,
            Some(RenderLevel::Standard | RenderLevel::Basic)
        )
    {
        RenderLevel::Full
    } else if probe.standard && probe.forced != Some(RenderLevel::Basic) {
        RenderLevel::Standard
    } else {
        RenderLevel::Basic
    }
}
