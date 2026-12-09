use phi_core::{Transform2D, Transform3D, World};
use serde::Serialize;

use crate::components::{PointLight, ScriptAttachment};
use crate::{
    Body, CharacterBody, Collider2D, Collider3D, EntityNode, MeshFile, SceneError, SpotLight,
    SpriteFile,
};

/// One entity of the RPC listing. Scene files use `EntityNode`.
#[derive(Debug, Clone, Serialize)]
pub struct EntitySnapshot {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<Transform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<SpriteFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<MeshFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_light: Option<PointLight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot_light: Option<SpotLight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider2d: Option<Collider2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider3d: Option<Collider3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character_body: Option<CharacterBody>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<ScriptAttachment>,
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
                transform2d: node.transform2d,
                sprite2d: node.sprite2d,
                transform3d: node.transform3d,
                mesh3d: node.mesh3d,
                point_light: node.point_light,
                spot_light: node.spot_light,
                body: node.body,
                collider2d: node.collider2d,
                collider3d: node.collider3d,
                character_body: node.character_body,
                scripts: node.scripts,
            })
        })
        .collect()
}
