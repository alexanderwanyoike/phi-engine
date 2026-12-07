use std::path::Path;

use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use thiserror::Error;

use crate::components::{
    Camera2D, Camera3D, DirectionalLight, Mesh3D, PointLight, PostProcessSettings,
    ScriptAttachment, ScriptComponents, Sprite2D,
};
use crate::physics::{validate_collision_layers, validate_physics_shapes};
use crate::scene_upgrade::{upgrade_scene, SCENE_VERSION};
use crate::{
    ancestors, despawn_tree, Body, CharacterBody, Collider2D, Collider3D, CollisionLayerNames,
    Environment, ScenePhysicsError,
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
    #[error("invalid scene physics in {path}: {source}")]
    Physics {
        path: std::path::PathBuf,
        #[source]
        source: ScenePhysicsError,
    },
}

/// Sent after a scene replaces the entities and scene resources in the world.
#[derive(Debug, Clone, Copy)]
pub struct SceneLoaded;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collider2d: Option<Collider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collider3d: Option<Collider3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character_body: Option<CharacterBody>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<ScriptAttachment>,
}

/// Full text-first scene document (`.scene.json`) — loadable at startup and exportable live.
/// With `remote = "Self"`, serde makes the derived code as inherent functions, so that the
/// trait impls below can read each scene through the upgrade first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct SceneDocument {
    pub version: u32,
    #[serde(default)]
    pub camera2d: Camera2D,
    #[serde(default)]
    pub camera3d: Camera3D,
    #[serde(default)]
    pub directional_light: DirectionalLight,
    #[serde(default)]
    pub environment: Environment,
    #[serde(default)]
    pub post_process: PostProcessSettings,
    #[serde(default)]
    pub entities: Vec<EntitySnapshot>,
}

impl Serialize for SceneDocument {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for SceneDocument {
    /// Each way in (a scene file, the web start and RPC) goes through here, so each one gets
    /// the upgrade of an older scene. A `Value` has no lines, so an error gives the path of the
    /// value in the scene in place of the line.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut scene = Value::deserialize(deserializer)?;
        upgrade_scene(&mut scene).map_err(D::Error::custom)?;
        let mut track = serde_path_to_error::Track::new();
        let document = Self::deserialize(serde_path_to_error::Deserializer::new(scene, &mut track))
            .map_err(|error| {
                D::Error::custom(serde_path_to_error::Error::new(track.path(), error))
            })?;
        validate_physics_shapes(&document.entities).map_err(D::Error::custom)?;
        Ok(document)
    }
}

impl SceneDocument {
    /// Checks the physics fields with the given layers. With `None`, only `default` is known.
    ///
    /// # Errors
    ///
    /// Gives the JSON path of the first invalid physics field.
    pub fn validate_physics(
        &self,
        layers: Option<&CollisionLayerNames>,
    ) -> Result<(), ScenePhysicsError> {
        validate_physics_shapes(&self.entities)?;
        validate_collision_layers(&self.entities, layers)
    }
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
            body: world.get_component::<Body>(entity).copied(),
            collider2d: world.get_component::<Collider2D>(entity).cloned(),
            collider3d: world.get_component::<Collider3D>(entity).cloned(),
            character_body: world.get_component::<CharacterBody>(entity).copied(),
            scripts,
        });
    }
    list
}

pub fn export_scene(world: &World) -> SceneDocument {
    SceneDocument {
        version: SCENE_VERSION,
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
        environment: world
            .get_resource::<Environment>()
            .copied()
            .unwrap_or_default(),
        post_process: world
            .get_resource::<PostProcessSettings>()
            .copied()
            .unwrap_or_default(),
        entities: snapshot_entities(world),
    }
}

/// Replaces the scene in `world` and sends a [`SceneLoaded`] event.
///
/// # Errors
///
/// An invalid physics field gives its JSON path. The world stays as it was.
pub fn load_scene_into_world(
    world: &mut World,
    doc: &SceneDocument,
) -> Result<Vec<Entity>, ScenePhysicsError> {
    doc.validate_physics(world.get_resource::<CollisionLayerNames>())?;
    let roots: Vec<Entity> = world
        .entities()
        .into_iter()
        .filter(|&entity| ancestors(world, entity).next().is_none())
        .collect();
    for root in roots {
        despawn_tree(world, root);
    }
    // A child that other code took out of `Children` is not in the tree of its root.
    for left in world.entities() {
        world.despawn(left);
    }

    world.insert_resource(doc.camera2d);
    world.insert_resource(doc.camera3d);
    world.insert_resource(doc.directional_light);
    world.insert_resource(doc.environment);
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
        if let Some(body) = def.body {
            world.insert_component(entity, body);
        }
        if let Some(collider) = &def.collider2d {
            world.insert_component(entity, collider.clone());
        }
        if let Some(collider) = &def.collider3d {
            world.insert_component(entity, collider.clone());
        }
        if let Some(character) = def.character_body {
            world.insert_component(entity, character);
        }
        if !def.scripts.is_empty() {
            world.insert_component(entity, ScriptComponents(def.scripts.clone()));
        }
        spawned.push(entity);
    }
    world.send_event(SceneLoaded);
    Ok(spawned)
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
    load_scene_into_world(world, &doc).map_err(|source| SceneLoadError::Physics {
        path: path.to_path_buf(),
        source,
    })
}
