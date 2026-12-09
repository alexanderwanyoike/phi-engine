use phi_core::{Entity, World};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::components::{Camera2D, Camera3D, DirectionalLight, PostProcessSettings};
use crate::prepared_meshes::PreparedMeshes;
use crate::scene_upgrade::{upgrade_scene, SCENE_VERSION};
use crate::{
    ancestors, despawn_tree, propagate_transforms, set_parent, EntityNode, Environment,
    KeepTransform, SceneError,
};

/// A full scene document, as in a `.scn` file. Phi loads it at the start, and RPC can export it
/// while the game runs.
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
    /// The roots, each with its children nested.
    #[serde(default)]
    pub entities: Vec<EntityNode>,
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
        Self::deserialize(serde_path_to_error::Deserializer::new(scene, &mut track))
            .map_err(|error| D::Error::custom(serde_path_to_error::Error::new(track.path(), error)))
    }
}

/// Writes the live scene, including mesh asset paths.
/// # Errors
/// Returns an error if a mesh handle does not name a primitive.
pub fn export_scene(world: &World) -> Result<SceneDocument, SceneError> {
    Ok(SceneDocument {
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
        entities: roots(world)
            .into_iter()
            .map(|root| EntityNode::from_tree(world, root))
            .collect::<Result<_, _>>()?,
    })
}

/// Clears the existing entities, and puts the cameras, the sun, the environment, the
/// post-process settings and the trees of entities of a `SceneDocument` into `world`. Gives the
/// new entities depth-first, each parent before its children. The entities get their world
/// transforms, so a capture before the first frame has them.
pub fn load_scene_into_world(
    world: &mut World,
    doc: &SceneDocument,
) -> Result<Vec<Entity>, SceneError> {
    doc.prepare(world)?.load(world)
}

impl SceneDocument {
    /// Resolves mesh paths before the world changes.
    ///
    /// # Errors
    /// Returns an error for a mesh path that the asset store cannot resolve.
    pub fn prepare(&self, world: &mut World) -> Result<PreparedScene<'_>, SceneError> {
        Ok(PreparedScene {
            doc: self,
            meshes: PreparedMeshes::new(world, &self.entities)?,
        })
    }
}

/// A scene with resolved asset handles.
pub struct PreparedScene<'a> {
    doc: &'a SceneDocument,
    meshes: PreparedMeshes,
}

impl PreparedScene<'_> {
    /// Replaces the entities and gives the new entities in depth-first order.
    ///
    /// # Errors
    /// Returns an error if a prepared handle does not belong to this world.
    pub fn load(self, world: &mut World) -> Result<Vec<Entity>, SceneError> {
        self.meshes.check_target(world)?;
        Ok(load_prepared_scene(world, self.doc, &self.meshes))
    }
}

fn load_prepared_scene(
    world: &mut World,
    doc: &SceneDocument,
    meshes: &PreparedMeshes,
) -> Vec<Entity> {
    for root in roots(world) {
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

    let mut spawned = Vec::new();
    let mut pending: Vec<(&EntityNode, Option<Entity>)> =
        doc.entities.iter().rev().map(|node| (node, None)).collect();
    while let Some((node, parent)) = pending.pop() {
        let entity = world.spawn();
        node.insert_components(world, entity, meshes);
        if parent.is_some() {
            set_parent(world, entity, parent, KeepTransform::Local)
                .expect("a new entity under a parent that this load made cannot fail");
        }
        spawned.push(entity);
        pending.extend(
            node.children
                .iter()
                .rev()
                .map(|child| (child, Some(entity))),
        );
    }
    propagate_transforms(world);
    spawned
}

/// The entities without a live parent, in world order.
fn roots(world: &World) -> Vec<Entity> {
    world
        .entities()
        .into_iter()
        .filter(|&entity| ancestors(world, entity).next().is_none())
        .collect()
}
