use phi_core::{Entity, World};

use crate::scene_upgrade::SCENE_VERSION;
use crate::{
    descendants, AnimatorMarkers, MarkerFile, ModelInstanceNode, PrefabDocument, ProjectPath,
    SceneNode,
};

impl PrefabDocument {
    /// Gives this prefab file of `path` with the live markers of the model members of
    /// `instance`. The other fields stay as they are in the file.
    #[must_use]
    pub fn with_instance_markers(
        mut self,
        world: &World,
        path: &ProjectPath,
        instance: Entity,
    ) -> Self {
        let file = MarkerFile::Prefab(path.clone());
        let members = std::iter::once(instance).chain(descendants(world, instance));
        for entity in members {
            let Some(markers) = world.get_component::<AnimatorMarkers>(entity) else {
                continue;
            };
            let Some(source) = markers.source().filter(|source| source.file == file) else {
                continue;
            };
            if let Some(node) = model_at(self.root_mut(), "root", &source.node) {
                node.animator = markers.to_file(&node.model);
            }
        }
        // A file before the marker version cannot hold an `animator` field.
        self.version = SCENE_VERSION;
        self
    }
}

/// The model node at the JSON path `path`, in the tree of `node` at the JSON path `here`.
fn model_at<'a>(
    node: &'a mut SceneNode,
    here: &str,
    path: &str,
) -> Option<&'a mut ModelInstanceNode> {
    if !path.starts_with(here) {
        return None;
    }
    match node {
        SceneNode::Model(model) => (here == path).then_some(model),
        SceneNode::Entity(entity) => entity
            .children
            .iter_mut()
            .enumerate()
            .find_map(|(index, child)| model_at(child, &format!("{here}.children[{index}]"), path)),
        SceneNode::Prefab(_) => None,
    }
}
