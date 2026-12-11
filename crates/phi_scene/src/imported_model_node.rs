use phi_core::Entity;

/// A node or primitive that came from a model file, not the scene file.
pub(crate) struct ImportedModelNode {
    pub model_root: Entity,
    pub bone_name: Option<String>,
    pub first_name_match: bool,
}
