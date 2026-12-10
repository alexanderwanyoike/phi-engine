use phi_asset::AssetPath;
use phi_core::Transform3D;

/// A scene of a glTF file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Model {
    pub(crate) nodes: Vec<ModelNode>,
    /// The labelled skins of this scene.
    pub skins: Vec<AssetPath>,
}

impl Model {
    /// Nodes in depth-first order. A parent always precedes its children.
    pub fn nodes(&self) -> &[ModelNode] {
        &self.nodes
    }
}

/// One node and its local transform.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelNode {
    pub name: String,
    pub transform: Transform3D,
    pub parent: Option<usize>,
    /// Index into the model's skins, not the source glTF skin index.
    pub skin: Option<usize>,
    pub primitives: Vec<ModelPrimitive>,
}

/// Paths to the labelled assets of one glTF primitive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPrimitive {
    pub mesh: AssetPath,
    pub material: Option<AssetPath>,
}
