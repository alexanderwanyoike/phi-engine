use phi_core::{Name, Tag, Transform2D, Transform3D, World};
use serde::{Deserialize, Serialize};

use crate::components::{Mesh3D, PointLight, ScriptAttachment, ScriptComponents, Sprite2D};

/// Serializable entity definition used both for `.scn` files and RPC/MCP inspection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    #[serde(default)]
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<Transform2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<Sprite2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<Mesh3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point_light: Option<PointLight>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<ScriptAttachment>,
}

pub fn snapshot_entities(world: &World) -> Vec<EntitySnapshot> {
    let mut list = Vec::new();
    for entity in world.entities() {
        let scripts = world
            .get_component::<ScriptComponents>(entity)
            .map(|s| s.0.clone())
            .unwrap_or_default();
        list.push(EntitySnapshot {
            id: entity.to_u64(),
            name: world.get_component::<Name>(entity).map(|n| n.0.clone()),
            tag: world.get_component::<Tag>(entity).map(|t| t.0.clone()),
            transform2d: world.get_component::<Transform2D>(entity).copied(),
            sprite2d: world.get_component::<Sprite2D>(entity).copied(),
            transform3d: world.get_component::<Transform3D>(entity).copied(),
            mesh3d: world.get_component::<Mesh3D>(entity).copied(),
            point_light: world.get_component::<PointLight>(entity).copied(),
            scripts,
        });
    }
    list
}
