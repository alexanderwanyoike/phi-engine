use serde::{Deserialize, Serialize};

use crate::{Environment, SkyFile, SkyLightFile};

/// The environment after `SetEnvironment`, in the form of the `environment` of `engine.state`.
/// The flat lighting values keep readers of the older result working, and a missing sky light
/// file is null.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentUpdate {
    #[serde(
        flatten,
        serialize_with = "crate::environment::serialize_live_lighting"
    )]
    pub lighting: Environment,
    pub sky: SkyFile,
    pub sky_light_file: Option<SkyLightFile>,
}
