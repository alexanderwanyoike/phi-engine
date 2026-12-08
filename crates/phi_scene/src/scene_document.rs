use phi_core::{Entity, World};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::components::{Camera2D, Camera3D, DirectionalLight, PostProcessSettings};
use crate::physics::{validate_collision_layers, validate_physics_fields};
use crate::scene_upgrade::{upgrade_scene, SCENE_VERSION};
use crate::{
    ancestors, despawn_tree, propagate_transforms, set_parent, BodyImpulses3D, BodyPoses3D,
    CollisionLayerNames, EntityNode, Environment, KeepTransform, PhysicsEvents, ScenePhysicsError,
    SceneRevision,
};

/// Sent after a scene replaces the entities and scene resources in the world.
#[derive(Debug, Clone, Copy)]
pub struct SceneLoaded;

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
        let document = Self::deserialize(serde_path_to_error::Deserializer::new(scene, &mut track))
            .map_err(|error| {
                D::Error::custom(serde_path_to_error::Error::new(track.path(), error))
            })?;
        validate_physics_fields(&document.entities).map_err(D::Error::custom)?;
        Ok(document)
    }
}

impl SceneDocument {
    /// Checks the physics fields with the given layers.
    ///
    /// # Errors
    ///
    /// Gives the JSON path of the first invalid physics field.
    pub fn validate_physics(&self, layers: &CollisionLayerNames) -> Result<(), ScenePhysicsError> {
        validate_physics_fields(&self.entities)?;
        validate_collision_layers(&self.entities, layers)
    }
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
        entities: roots(world)
            .into_iter()
            .map(|root| EntityNode::from_tree(world, root))
            .collect(),
    }
}

/// Replaces the scene and sets the world transforms before it sends [`SceneLoaded`].
/// Gives the new entities depth-first, each parent before its children.
///
/// # Errors
///
/// An invalid physics field gives its JSON path. The world stays as it was.
pub fn load_scene_into_world(
    world: &mut World,
    doc: &SceneDocument,
) -> Result<Vec<Entity>, ScenePhysicsError> {
    world.get_resource::<CollisionLayerNames>().map_or_else(
        || doc.validate_physics(&CollisionLayerNames::default()),
        |layers| doc.validate_physics(layers),
    )?;
    for root in roots(world) {
        despawn_tree(world, root);
    }
    // A child that other code took out of `Children` is not in the tree of its root.
    for left in world.entities() {
        world.despawn(left);
    }

    world.remove_resource::<BodyImpulses3D>();
    world.remove_resource::<BodyPoses3D>();
    world.remove_resource::<PhysicsEvents>();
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
        node.insert_components(world, entity);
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
    world.resource_or_default::<SceneRevision>().record_load();
    world.send_event(SceneLoaded);
    Ok(spawned)
}

/// The entities without a live parent, in world order.
fn roots(world: &World) -> Vec<Entity> {
    world
        .entities()
        .into_iter()
        .filter(|&entity| ancestors(world, entity).next().is_none())
        .collect()
}
