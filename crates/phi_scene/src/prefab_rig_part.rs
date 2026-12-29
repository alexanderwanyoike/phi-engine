/// A part of the rig of a model node in the expanded nodes of a prefab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefabRigPart {
    /// The index of the node of the part in the expanded nodes.
    pub node: usize,
    pub bone: String,
    /// The index of the nearest part above it in the parts of the rig.
    pub above: Option<usize>,
}
