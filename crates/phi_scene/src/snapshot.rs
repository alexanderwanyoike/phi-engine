use phi_core::{Name, Tag, Transform2D, Transform3D, World};
use serde::{Deserialize, Serialize};

use crate::components::{
    Camera2D, Camera3D, DirectionalLight, Mesh3D, PointLight, PostProcessSettings, Sprite2D,
};

/// Serializable snapshot of a single entity (for RPC/MCP inspection and `.scene.json` export).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub id: u64,
    pub name: Option<String>,
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<Transform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<Sprite2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<Mesh3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_light: Option<PointLight>,
}

/// Full text-first scene document (human- and agent-diffable JSON).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneDocument {
    pub version: u32,
    pub camera2d: Camera2D,
    pub camera3d: Camera3D,
    pub directional_light: DirectionalLight,
    pub post_process: PostProcessSettings,
    pub entities: Vec<EntitySnapshot>,
}

pub fn snapshot_entities(world: &World) -> Vec<EntitySnapshot> {
    let mut list = Vec::new();
    for entity in world.entities() {
        list.push(EntitySnapshot {
            id: entity.to_u64(),
            name: world.get_component::<Name>(entity).map(|n| n.0.clone()),
            tag: world.get_component::<Tag>(entity).map(|t| t.0.clone()),
            transform2d: world.get_component::<Transform2D>(entity).copied(),
            sprite2d: world.get_component::<Sprite2D>(entity).copied(),
            transform3d: world.get_component::<Transform3D>(entity).copied(),
            mesh3d: world.get_component::<Mesh3D>(entity).copied(),
            point_light: world.get_component::<PointLight>(entity).copied(),
        });
    }
    list
}

pub fn export_scene(world: &World) -> SceneDocument {
    SceneDocument {
        version: 1,
        camera2d: world.get_resource::<Camera2D>().copied().unwrap_or_default(),
        camera3d: world.get_resource::<Camera3D>().copied().unwrap_or_default(),
        directional_light: world
            .get_resource::<DirectionalLight>()
            .copied()
            .unwrap_or_default(),
        post_process: world
            .get_resource::<PostProcessSettings>()
            .copied()
            .unwrap_or_default(),
        entities: snapshot_entities(world),
    }
}
