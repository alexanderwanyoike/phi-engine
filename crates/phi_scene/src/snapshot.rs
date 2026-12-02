use std::path::Path;

use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::components::{
    Camera2D, Camera3D, DirectionalLight, Mesh3D, PointLight, PostProcessSettings,
    ScriptAttachment, ScriptComponents, Sprite2D,
};

#[derive(Debug, Error)]
pub enum SceneLoadError {
    #[error("failed to read scene file {path}: {source}")]
    Io {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse scene JSON {path}: {source}")]
    Json {
        path: std::path::PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

/// Serializable entity definition used both for `.scene.json` files and RPC/MCP inspection.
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

/// Full text-first scene document (`.scene.json`) — loadable at startup and exportable live.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneDocument {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub camera2d: Camera2D,
    #[serde(default)]
    pub camera3d: Camera3D,
    #[serde(default)]
    pub directional_light: DirectionalLight,
    #[serde(default)]
    pub post_process: PostProcessSettings,
    #[serde(default)]
    pub entities: Vec<EntitySnapshot>,
}

fn default_version() -> u32 {
    1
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

pub fn export_scene(world: &World) -> SceneDocument {
    SceneDocument {
        version: 1,
        camera2d: world
            .get_resource::<Camera2D>()
            .copied()
            .unwrap_or_default(),
        camera3d: world
            .get_resource::<Camera3D>()
            .copied()
            .unwrap_or_default(),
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

/// Clears existing entities and instantiates every camera, light, post-process setting,
/// and entity from a declarative `SceneDocument` into `world`.
pub fn load_scene_into_world(world: &mut World, doc: &SceneDocument) -> Vec<Entity> {
    for existing in world.entities() {
        world.despawn(existing);
    }

    world.insert_resource(doc.camera2d);
    world.insert_resource(doc.camera3d);
    world.insert_resource(doc.directional_light);
    world.insert_resource(doc.post_process);

    let mut spawned = Vec::with_capacity(doc.entities.len());
    for def in &doc.entities {
        let entity = world.spawn();
        if let Some(name) = &def.name {
            world.insert_component(entity, Name(name.clone()));
        }
        if let Some(tag) = &def.tag {
            world.insert_component(entity, Tag(tag.clone()));
        }
        if let Some(tr2) = def.transform2d {
            world.insert_component(entity, tr2);
        }
        if let Some(sp2) = def.sprite2d {
            world.insert_component(entity, sp2);
        }
        if let Some(tr3) = def.transform3d {
            world.insert_component(entity, tr3);
        }
        if let Some(m3) = def.mesh3d {
            world.insert_component(entity, m3);
        }
        if let Some(pl) = def.point_light {
            world.insert_component(entity, pl);
        }
        if !def.scripts.is_empty() {
            world.insert_component(entity, ScriptComponents(def.scripts.clone()));
        }
        spawned.push(entity);
    }
    spawned
}

pub fn load_scene_from_file(world: &mut World, path: &Path) -> Result<Vec<Entity>, SceneLoadError> {
    let raw = std::fs::read_to_string(path).map_err(|source| SceneLoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let doc: SceneDocument = serde_json::from_str(&raw).map_err(|source| SceneLoadError::Json {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(load_scene_into_world(world, &doc))
}
