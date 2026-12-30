use serde::{Deserialize, Serialize};

/// The `[plugins]` table of `phi.toml`. Each key turns on a plugin that most games do not need
/// (ADR 0025, ADR 0026).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginsMeta {
    #[serde(default)]
    pub ragdoll: bool,
    #[serde(default)]
    pub cloth: bool,
}
