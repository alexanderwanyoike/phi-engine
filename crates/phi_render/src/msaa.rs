use serde::{Deserialize, Serialize};

/// The sample counts supported by both WebGPU and WebGL2.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub enum Msaa {
    Off,
    #[default]
    X4,
}

impl Msaa {
    pub fn effective(self, msaa4_available: bool) -> Self {
        if msaa4_available {
            self
        } else {
            Self::Off
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("msaa must be 1 or 4, got {0}")]
pub struct InvalidMsaa(u32);

impl TryFrom<u32> for Msaa {
    type Error = InvalidMsaa;

    fn try_from(count: u32) -> Result<Self, Self::Error> {
        match count {
            1 => Ok(Self::Off),
            4 => Ok(Self::X4),
            count => Err(InvalidMsaa(count)),
        }
    }
}

impl From<Msaa> for u32 {
    fn from(value: Msaa) -> Self {
        match value {
            Msaa::Off => 1,
            Msaa::X4 => 4,
        }
    }
}
