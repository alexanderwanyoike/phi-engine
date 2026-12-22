use std::fmt;

use serde::{Deserialize, Serialize};

/// A video mode of a monitor. The size is in physical pixels and the refresh rate in hertz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
}

impl fmt::Display for DisplayMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} x {} at {} Hz",
            self.width, self.height, self.refresh_rate
        )
    }
}
