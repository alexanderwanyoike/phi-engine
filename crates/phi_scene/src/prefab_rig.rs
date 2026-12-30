use crate::{ModelPath, PrefabRigPart};

/// The rig of a model node in the expanded nodes of a prefab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefabRig {
    pub model: ModelPath,
    /// In the order of the rig file.
    pub parts: Vec<PrefabRigPart>,
    /// The names of the pieces of cloth, in the order of the rig file. `None` while the cloth
    /// plugin is off.
    pub cloth: Option<Vec<String>>,
}
