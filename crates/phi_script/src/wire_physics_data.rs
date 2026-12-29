use std::borrow::Cow;

use phi_core::{Entity, World};
use phi_scene::{joint_fields, Body, CharacterBody, Collider2D, Collider3D, EntityNode, JointFile};
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub(crate) struct WirePhysicsData<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<&'a Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider2d: Option<&'a Collider2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider3d: Option<&'a Collider3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character_body: Option<&'a CharacterBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joint: Option<Cow<'a, JointFile>>,
}

impl<'a> WirePhysicsData<'a> {
    pub fn from_world(world: &'a World, entity: Entity) -> Self {
        Self {
            body: world.get_component::<Body>(entity),
            collider2d: world.get_component::<Collider2D>(entity),
            collider3d: world.get_component::<Collider3D>(entity),
            character_body: world.get_component::<CharacterBody>(entity),
            joint: joint_fields(world, entity).map(Cow::Owned),
        }
    }
}

impl<'a> From<&'a EntityNode> for WirePhysicsData<'a> {
    fn from(node: &'a EntityNode) -> Self {
        Self {
            body: node.body.as_ref(),
            collider2d: node.collider2d.as_ref(),
            collider3d: node.collider3d.as_ref(),
            character_body: node.character_body.as_ref(),
            joint: node.joint.as_ref().map(Cow::Borrowed),
        }
    }
}
