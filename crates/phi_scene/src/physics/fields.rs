use phi_core::{Entity, World};
use serde::{Deserialize, Serialize};

use crate::{
    Body, CharacterBody, Collider2D, Collider3D, CollisionLayerNames, EntityNode, ScenePhysicsError,
};

use super::{validate_collision_layers, validate_physics_fields};

/// The physics components that a command adds or changes. Missing fields keep their old value.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PhysicsFields {
    pub body: Option<Body>,
    pub collider2d: Option<Box<Collider2D>>,
    pub collider3d: Option<Box<Collider3D>>,
    pub character_body: Option<CharacterBody>,
}

impl PhysicsFields {
    pub fn is_empty(&self) -> bool {
        self.body.is_none()
            && self.collider2d.is_none()
            && self.collider3d.is_none()
            && self.character_body.is_none()
    }

    pub(crate) fn apply(self, world: &mut World, entity: Entity) -> Result<(), ScenePhysicsError> {
        let mut node = EntityNode::from_entity(world, entity);
        if let Some(body) = self.body {
            node.body = Some(body);
        }
        if let Some(collider) = &self.collider2d {
            node.collider2d = Some((**collider).clone());
        }
        if let Some(collider) = &self.collider3d {
            node.collider3d = Some((**collider).clone());
        }
        if let Some(character) = self.character_body {
            node.character_body = Some(character);
        }
        let node = crate::SceneNode::from(node);
        let nodes = std::slice::from_ref(&node);
        validate_physics_fields(nodes).map_err(|error| error.at_entity(entity.to_u64()))?;
        world
            .get_resource::<CollisionLayerNames>()
            .map_or_else(
                || validate_collision_layers(nodes, &CollisionLayerNames::default()),
                |layers| validate_collision_layers(nodes, layers),
            )
            .map_err(|error| error.at_entity(entity.to_u64()))?;
        if let Some(body) = self.body {
            world.insert_component(entity, body);
        }
        if let Some(collider) = self.collider2d {
            world.insert_component(entity, *collider);
        }
        if let Some(collider) = self.collider3d {
            world.insert_component(entity, *collider);
        }
        if let Some(character) = self.character_body {
            world.insert_component(entity, character);
        }
        Ok(())
    }
}
