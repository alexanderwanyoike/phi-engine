use crate::{ModelPath, PrefabRigPart};

/// The rig of a model node in the expanded nodes of a prefab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefabRig {
    pub model: ModelPath,
    /// In the order of the rig file.
    pub parts: Vec<PrefabRigPart>,
}
