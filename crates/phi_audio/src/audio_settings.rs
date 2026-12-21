use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{BusName, BusSettings};

/// The `[audio]` table of `phi.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioSettings {
    #[serde(default)]
    pub buses: BTreeMap<BusName, BusSettings>,
}
