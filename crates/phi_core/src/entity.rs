use std::hash::{Hash, Hasher};

use serde::{Deserialize, Serialize};

/// Generational entity identifier.
///
/// Safe against use-after-despawn and trivially convertible to/from `u64`
/// for scripting (TypeScript), RPC, and MCP tooling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

impl Hash for Entity {
    // One u64 write, as in the `Entity` hash of Bevy, which `EntityHasher` needs.
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.to_u64());
    }
}
