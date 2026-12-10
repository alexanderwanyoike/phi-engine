use std::collections::{BTreeMap, HashMap, HashSet};

use phi_core::{Entity, Quat, Vec2, Vec3, World};
use phi_scene::{
    descendants, spawn_prefab, ExpandedPrefabNode, ModelPath, PrefabInstanceNode, PrefabLibrary,
    Transform2DOverride, Transform3DOverride,
};
use serde::{Deserialize, Serialize};

use crate::bridge::{
    script_parent, WireMesh3D, WirePointLight, WireScriptAttachment, WireSpotLight, WireSprite2D,
};
use crate::command_error::CommandError;
use crate::transform_sync::TransformSync;
use crate::wire_animation::WireAnimatorData;
use crate::wire_physics_data::WirePhysicsData;
use crate::wire_transforms::{WireTransform2D, WireTransform3D};

pub(crate) type WirePrefabs<'a> = BTreeMap<&'a str, Vec<WirePrefabNode<'a>>>;

#[derive(Debug, Serialize)]
pub(crate) struct WirePrefabNode<'a> {
    parent_index: Option<usize>,
    name: Option<&'a str>,
    tag: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<&'a ModelPath>,
    #[serde(skip_serializing_if = "Option::is_none")]
    animator: Option<WireAnimatorData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    transform2d: Option<WireTransform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    transform3d: Option<WireTransform3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sprite2d: Option<WireSprite2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mesh3d: Option<WireMesh3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    point_light: Option<WirePointLight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spot_light: Option<WireSpotLight>,
    #[serde(flatten)]
    physics: WirePhysicsData<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    scripts: Vec<WireScriptAttachment<'a>>,
}

impl<'a> From<&'a ExpandedPrefabNode> for WirePrefabNode<'a> {
    fn from(node: &'a ExpandedPrefabNode) -> Self {
        let entity = &node.entity;
        Self {
            parent_index: node.parent_index,
            name: entity.name.as_deref(),
            tag: entity.tag.as_deref(),
            model: node.model.as_ref(),
            animator: node
                .animator
                .as_ref()
                .map(|state| WireAnimatorData::idle(state, &node.animator_targets)),
            transform2d: entity.transform2d.as_ref().map(Into::into),
            transform3d: entity.transform3d.as_ref().map(Into::into),
            sprite2d: entity.sprite2d.clone().map(WireSprite2D::from_file),
            mesh3d: entity.mesh3d.as_ref().map(WireMesh3D::from_file),
            point_light: entity.point_light.as_ref().map(Into::into),
            spot_light: entity
                .spot_light
                .as_ref()
                .map(|light| light.normalized().map_color(|color| color.to_array())),
            physics: WirePhysicsData::from(entity),
            scripts: entity
                .scripts
                .iter()
                .map(|script| WireScriptAttachment {
                    component: &script.component,
                    props: &script.props,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpawnPrefabCommand {
    path: String,
    local_ids: Vec<i64>,
    parent: Option<i64>,
    name: Option<String>,
    tag: Option<String>,
    transform2d: Option<WireTransform2D>,
    transform3d: Option<WireTransform3D>,
}

impl SpawnPrefabCommand {
    pub(crate) fn apply(
        self,
        world: &mut World,
        js_to_world: &mut HashMap<i64, Entity>,
        world_to_js: &mut HashMap<Entity, i64>,
        script_spawned: &mut Vec<Entity>,
        transforms: &mut TransformSync,
    ) -> Result<(), CommandError> {
        let library = world
            .get_resource::<PrefabLibrary>()
            .cloned()
            .unwrap_or_default();
        let nodes = library.get(&self.path)?.expanded_nodes(world)?;
        if self.local_ids.len() != nodes.len() {
            return Err(CommandError::PrefabIdCount {
                path: self.path,
                expected: nodes.len(),
                actual: self.local_ids.len(),
            });
        }
        let mut unique = HashSet::new();
        for &id in &self.local_ids {
            if id >= 0 || js_to_world.contains_key(&id) || !unique.insert(id) {
                return Err(CommandError::PrefabLocalId(id));
            }
        }
        let parent = script_parent(world, js_to_world, self.parent)?;
        let instance = PrefabInstanceNode {
            prefab: self.path,
            name: self.name,
            tag: self.tag,
            transform2d: self.transform2d.map(|value| Transform2DOverride {
                position: Some(Vec2::new(value.x, value.y)),
                rotation: Some(value.rotation),
                scale: Some(Vec2::new(value.scale_x, value.scale_y)),
                z: Some(value.z),
            }),
            transform3d: self.transform3d.map(|value| Transform3DOverride {
                position: Some(Vec3::new(value.x, value.y, value.z)),
                rotation: Some(Quat::from_array(value.rotation)),
                scale: Some(Vec3::new(value.scale_x, value.scale_y, value.scale_z)),
            }),
            props: Default::default(),
        };
        let root = spawn_prefab(world, &library, &instance, parent)?;
        let entities = std::iter::once(root).chain(descendants(world, root));
        for (index, entity) in entities.enumerate() {
            let local_id = self.local_ids[index];
            let parent_id = nodes[index]
                .parent_index
                .map(|index| self.local_ids[index])
                .or(self.parent);
            js_to_world.insert(local_id, entity);
            world_to_js.insert(entity, local_id);
            script_spawned.push(entity);
            transforms.reparented(world, entity, local_id, parent_id, false);
        }
        Ok(())
    }
}
