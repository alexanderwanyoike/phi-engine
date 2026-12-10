use phi_core::Entity;
use thiserror::Error;

use crate::SamplingError;

#[derive(Debug, Error)]
#[error("cannot sample animation pose of {entity:?}: {source}")]
pub struct PoseError {
    pub entity: Entity,
    #[source]
    pub source: SamplingError,
}
