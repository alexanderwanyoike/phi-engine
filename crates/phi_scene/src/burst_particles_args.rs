use serde::{Deserialize, Serialize};

/// Spawns `count` particles of one emitter at the next step, also when it does not emit.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BurstParticlesArgs {
    pub id: u64,
    pub emitter: String,
    pub count: u32,
}
