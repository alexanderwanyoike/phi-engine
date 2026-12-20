use phi_asset::AssetPath;
use phi_core::Transform3D;

use crate::BonePathId;

/// A scene of a glTF file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Model {
    pub(crate) nodes: Vec<ModelNode>,
    /// The labelled skins of this scene.
    pub skins: Vec<AssetPath>,
    /// Clip names and labelled assets in file order.
    pub clips: Vec<(String, AssetPath)>,
}

impl Model {
    /// Nodes in depth-first order. A parent always precedes its children.
    pub fn nodes(&self) -> &[ModelNode] {
        &self.nodes
    }

    /// A placement of the model gets an `Animator` if the model has skins or clips.
    pub fn has_animator(&self) -> bool {
        !self.skins.is_empty() || !self.clips.is_empty()
    }

    /// The names that a layer can use as bones: each non-empty node name one time, in node order.
    pub fn bone_names(&self) -> Vec<String> {
        let mut seen = std::collections::BTreeSet::new();
        self.nodes
            .iter()
            .filter(|node| !node.name.is_empty() && seen.insert(node.name.as_str()))
            .map(|node| node.name.clone())
            .collect()
    }
}

/// One node and its local transform.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelNode {
    pub name: String,
    /// From the root node of the glTF scene, not the Phi model root.
    pub bone_path: BonePathId,
    /// Slash-separated names for diagnostics. The ID retains name boundaries.
    pub name_path: String,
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
