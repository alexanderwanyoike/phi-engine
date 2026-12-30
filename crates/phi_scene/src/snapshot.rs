use phi_core::{Entity, Transform2D, Transform3D, World};
use serde::Serialize;

use crate::components::{PointLightFile, ScriptAttachment};
use crate::hierarchy::{live_children, live_parent};
use crate::{
    animator_state, world_transform_2d, world_transform_3d, Animator, AnimatorState, Body,
    CharacterBody, Collider2D, Collider3D, EntityNode, GlobalTransform2D, GlobalTransform3D,
    JointFile, MeshFile, ParticlesFile, PrefabInstance, SceneError, SpotLightFile, SpriteFile,
};

/// One entity of the RPC listing. Scene files use `EntityNode`.
#[derive(Debug, Clone, Serialize)]
pub struct EntitySnapshot {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    pub parent: Option<u64>,
    /// In child order.
    pub children: Vec<u64>,
    /// The file of the prefab, on the root of an instance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefab: Option<String>,
    /// Only the entity with `Hidden` shows it. The entities below it are also not in the picture.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<Transform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<SpriteFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3D>,
    /// The world transforms come from the tree now, not from the last `propagate_transforms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world_transform2d: Option<Transform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world_transform3d: Option<Transform3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<MeshFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_light: Option<PointLightFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot_light: Option<SpotLightFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider2d: Option<Collider2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider3d: Option<Collider3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character_body: Option<CharacterBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joint: Option<JointFile>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<ScriptAttachment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animator: Option<AnimatorState>,
    /// In the form of the scene file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub particles: Option<ParticlesFile>,
}

pub fn snapshot_entities(world: &World) -> Result<Vec<EntitySnapshot>, SceneError> {
    world
        .entities()
        .into_iter()
        .map(|entity| {
            let node = EntityNode::from_entity(world, entity)?;
            Ok(EntitySnapshot {
                id: entity.to_u64(),
                name: node.name,
                tag: node.tag,
                parent: live_parent(world, entity).map(Entity::to_u64),
                children: live_children(world, entity).map(Entity::to_u64).collect(),
                prefab: world
                    .get_component::<PrefabInstance>(entity)
                    .map(|instance| instance.path.clone()),
                hidden: node.hidden,
                transform2d: node.transform2d,
                sprite2d: node.sprite2d,
                transform3d: node.transform3d,
                world_transform2d: world_transform_2d(world, entity)
                    .and_then(GlobalTransform2D::to_transform),
                world_transform3d: world_transform_3d(world, entity)
                    .and_then(GlobalTransform3D::to_transform),
                mesh3d: node.mesh3d,
                point_light: node.point_light,
                spot_light: node.spot_light,
                body: node.body,
                collider2d: node.collider2d,
                collider3d: node.collider3d,
                character_body: node.character_body,
                joint: node.joint,
                scripts: node.scripts,
                animator: world
                    .get_component::<Animator>(entity)
                    .map(|_| animator_state(world, entity.to_u64()))
                    .transpose()?,
                particles: node.particles,
            })
        })
        .collect()
}

/// A flat representation of the entity tree. IDs refer to the entities in this list.
#[derive(Debug, Clone, Serialize)]
pub struct TreeSnapshot {
    pub count: usize,
    pub roots: Vec<u64>,
    pub entities: Vec<EntitySnapshot>,
}

pub fn snapshot_tree(world: &World) -> Result<TreeSnapshot, SceneError> {
    let entities = snapshot_entities(world)?;
    let roots = entities
        .iter()
        .filter(|entity| entity.parent.is_none())
        .map(|entity| entity.id)
        .collect();
    Ok(TreeSnapshot {
        count: entities.len(),
        roots,
        entities,
    })
}
