use serde::{Deserialize, Serialize};

/// Generational entity identifier.
///
/// Safe against use-after-despawn and trivially convertible to/from `u64`
/// for scripting (TypeScript), RPC, and MCP tooling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Entity {
    pub index: u32,
    pub generation: u32,
}

impl Entity {
    #[inline]
    pub fn to_u64(self) -> u64 {
        ((self.generation as u64) << 32) | (self.index as u64)
    }

    #[inline]
    pub fn from_u64(bits: u64) -> Self {
        Self {
            index: (bits & 0xFFFF_FFFF) as u32,
            generation: (bits >> 32) as u32,
        }
    }
}
