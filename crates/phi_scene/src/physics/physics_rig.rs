use super::PhysicsRigFile;
use crate::MarkerSource;

/// The rig of a model placement, on the model root. `scene.export` writes it back to the model
/// node.
#[derive(Debug, Clone, PartialEq)]
pub struct PhysicsRig {
    pub file: PhysicsRigFile,
    /// The file and the JSON path of the placement, as the markers keep them.
    pub source: Option<MarkerSource>,
}
