use phi_asset::AssetPath;
use phi_core::{Entity, Name, Tag, Transform3D, World};
use serde::{Deserialize, Serialize};

use crate::{
    AnimatorFile, AnimatorMarkers, ModelPath, PhysicsRig, PhysicsRigFile, SceneError,
    Transform3DOverride, ViewLayer, ViewLayerError, ViewLayerNames,
};

/// A model placement in a scene or prefab file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelInstanceNode {
    pub model: ModelPath,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3DOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_layer: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animator: Option<AnimatorFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physics_rig: Option<PhysicsRigFile>,
}

impl ModelInstanceNode {
    /// The model and each clip file of its animator.
    pub fn asset_paths(&self) -> impl Iterator<Item = AssetPath> + '_ {
        std::iter::once(&self.model)
            .chain(self.animator.iter().flat_map(|file| file.clip_files.keys()))
            .map(|path| path.asset_path().clone())
    }

    pub(crate) fn resolve_view_layer(
        &self,
        layers: &ViewLayerNames,
        path: &str,
    ) -> Result<Option<ViewLayer>, ViewLayerError> {
        self.view_layer
            .as_deref()
            .map(|name| {
                layers.layer(name).map_err(|source| {
                    let entity = self.name.as_deref().unwrap_or(path);
                    source.at(format!("model {entity:?} at {path}.view_layer"))
                })
            })
            .transpose()
    }

    pub(crate) fn check_transform(&self) -> Result<(), SceneError> {
        if self
            .transform3d
            .is_some_and(|patch| !patch.has_valid_rotation())
        {
            return Err(SceneError::InvalidModelRotation(self.model.to_string()));
        }
        Ok(())
    }
}

/// Identifies the root of a model instance. The file supplies the nodes below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInstance {
    pub path: ModelPath,
    pub view_layer: Option<ViewLayer>,
}

impl ModelInstance {
    pub(crate) fn to_node(
        &self,
        world: &World,
        root: Entity,
    ) -> Result<ModelInstanceNode, ViewLayerError> {
        Ok(ModelInstanceNode {
            model: self.path.clone(),
            name: world.get_component::<Name>(root).map(|name| name.0.clone()),
            tag: world.get_component::<Tag>(root).map(|tag| tag.0.clone()),
            transform3d: world.get_component::<Transform3D>(root).map(|transform| {
                Transform3DOverride {
                    position: Some(transform.position),
                    rotation: Some(transform.rotation),
                    scale: Some(transform.scale),
                }
            }),
            view_layer: self
                .view_layer
                .map(|layer| {
                    crate::view_layer_names(world)
                        .name(layer)
                        .map(str::to_owned)
                })
                .transpose()?,
            hidden: world.get_component::<crate::Hidden>(root).is_some(),
            animator: world
                .get_component::<AnimatorMarkers>(root)
                .and_then(|markers| markers.to_file(&self.path)),
            physics_rig: world
                .get_component::<PhysicsRig>(root)
                .map(|rig| rig.file.clone()),
        })
    }
}
