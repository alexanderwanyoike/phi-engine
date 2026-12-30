use phi_core::{Entity, World};
use serde::{Deserialize, Serialize};

use crate::{
    Body, CharacterBody, Collider2D, Collider3D, CollisionLayerNames, EntityNode, Joint, JointFile,
    SceneError,
};

use super::{
    changes_joint, check_live_joined_bodies, insert_joint, refuse_part_change,
    validate_entity_layers, validate_joint_fields, validate_physics_entity, NodeParts,
};

/// The physics components that a command adds or changes. Missing fields keep their old value.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PhysicsFields {
    pub body: Option<Body>,
    pub collider2d: Option<Box<Collider2D>>,
    pub collider3d: Option<Box<Collider3D>>,
    pub character_body: Option<CharacterBody>,
    pub joint: Option<Box<JointFile>>,
}

impl PhysicsFields {
    pub fn is_empty(&self) -> bool {
        self.body.is_none()
            && self.collider2d.is_none()
            && self.collider3d.is_none()
            && self.character_body.is_none()
            && self.joint.is_none()
    }

    pub(crate) fn apply(self, world: &mut World, entity: Entity) -> Result<(), SceneError> {
        for (field, is_change) in [
            ("body", is_change(world, entity, self.body.as_ref())),
            (
                "collider2d",
                is_change(world, entity, self.collider2d.as_deref()),
            ),
            (
                "collider3d",
                is_change(world, entity, self.collider3d.as_deref()),
            ),
            (
                "character_body",
                is_change(world, entity, self.character_body.as_ref()),
            ),
            (
                "joint",
                self.joint
                    .as_ref()
                    .is_some_and(|joint| changes_joint(world, entity, joint)),
            ),
        ] {
            if is_change {
                refuse_part_change(world, entity, field)?;
            }
        }
        let mut node = EntityNode::from_entity(world, entity)?;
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
        if let Some(joint) = &self.joint {
            node.joint = Some((**joint).clone());
        }
        validate_physics_entity(&node, "entities[0]")
            .and_then(|()| validate_joint_fields(&NodeParts::new(&node), "entities[0]"))
            .map_err(|error| error.at_entity(entity.to_u64()))?;
        world
            .get_resource::<CollisionLayerNames>()
            .map_or_else(
                || validate_entity_layers(&node, "entities[0]", &CollisionLayerNames::default()),
                |layers| validate_entity_layers(&node, "entities[0]", layers),
            )
            .map_err(|error| error.at_entity(entity.to_u64()))?;
        if self.joint.is_some() && world.get_component::<Joint>(entity).is_none() {
            check_live_joined_bodies(world, entity, &node)?;
        }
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
        if let Some(joint) = self.joint {
            insert_joint(world, entity, &joint);
        }
        Ok(())
    }
}

fn is_change<T: PartialEq + 'static>(world: &World, entity: Entity, new: Option<&T>) -> bool {
    new.is_some_and(|new| Some(new) != world.get_component::<T>(entity))
}
