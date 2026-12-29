//! The tool that adds, changes and removes the joint of a body.

use phi_core::{Entity, World};
use phi_scene::{
    joint_fields, physics_dimension, JointFile, JointKindName, SceneCommand, SceneError,
};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::components::{apply, object_or_null};
use super::{arguments, with_changes, SET_JOINT};
use crate::RpcErrorObject;

#[derive(Deserialize)]
struct JointArgs {
    id: u64,
    joint: Value,
}

pub(crate) fn set_joint(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let JointArgs { id, joint } = arguments(SET_JOINT, params)?;
    let joint = object_or_null(SET_JOINT, "joint", joint)?
        .map(|changes| changed_joint(world, Entity::from_u64(id), changes))
        .transpose()?
        .map(Box::new);
    apply(world, SceneCommand::SetJoint { id, joint })
}

/// The joint of the entity with the given fields. A new joint has no default for its kind.
fn changed_joint(
    world: &World,
    entity: Entity,
    changes: Map<String, Value>,
) -> Result<JointFile, RpcErrorObject> {
    if !world.is_alive(entity) {
        let error = SceneError::EntityNotFound(entity.to_u64());
        return Err(RpcErrorObject::server_error(error));
    }
    let present = joint_fields(world, entity).zip(physics_dimension(world, entity));
    let Some((present, dimension)) = present else {
        return arguments(SET_JOINT, Value::Object(changes));
    };
    let present = match changes.get("kind") {
        Some(kind) => {
            let kind: JointKindName = arguments(SET_JOINT, kind.clone())?;
            present.with_kind(kind, dimension)
        }
        None => present,
    };
    with_changes(SET_JOINT, &present, &changes)
}
