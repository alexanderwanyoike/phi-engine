//! The tools that add, change and remove the physics components of an entity.

use phi_core::{Entity, World};
use phi_scene::{
    apply_scene_command, Body, CharacterBody, Collider2D, Collider3D, SceneCommand, SceneError,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::query_args::Dimension;
use super::{arguments, with_changes, SET_BODY, SET_CHARACTER_BODY, SET_COLLIDER};
use crate::RpcErrorObject;

#[derive(Deserialize)]
struct BodyArgs {
    id: u64,
    body: Value,
}

#[derive(Deserialize)]
struct CharacterArgs {
    id: u64,
    character_body: Value,
}

#[derive(Deserialize)]
struct ColliderArgs {
    id: u64,
    dimension: Dimension,
    collider: Value,
}

pub(crate) fn set_body(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let BodyArgs { id, body } = arguments(SET_BODY, params)?;
    let body = changed::<Body>(world, id, SET_BODY, "body", body)?;
    apply(world, SceneCommand::SetBody { id, body })
}

pub(crate) fn set_character_body(
    world: &mut World,
    params: Value,
) -> Result<Value, RpcErrorObject> {
    let CharacterArgs { id, character_body } = arguments(SET_CHARACTER_BODY, params)?;
    let character_body = changed::<CharacterBody>(
        world,
        id,
        SET_CHARACTER_BODY,
        "character_body",
        character_body,
    )?;
    apply(world, SceneCommand::SetCharacterBody { id, character_body })
}

pub(crate) fn set_collider(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let ColliderArgs {
        id,
        dimension,
        collider,
    } = arguments(SET_COLLIDER, params)?;
    let command = match dimension {
        Dimension::Two => SceneCommand::SetCollider2D {
            id,
            collider: changed::<Collider2D>(world, id, SET_COLLIDER, "collider", collider)?,
        },
        Dimension::Three => SceneCommand::SetCollider3D {
            id,
            collider: changed::<Collider3D>(world, id, SET_COLLIDER, "collider", collider)?,
        },
    };
    apply(world, command)
}

/// The component of the entity, or the default of the scene file, with the given fields. `null`
/// gives no component.
fn changed<T: Clone + Default + Serialize + DeserializeOwned + 'static>(
    world: &World,
    id: u64,
    method: &'static str,
    field: &str,
    changes: Value,
) -> Result<Option<T>, RpcErrorObject> {
    let Some(changes) = object_or_null(method, field, changes)? else {
        return Ok(None);
    };
    let present = world.get_component::<T>(Entity::from_u64(id)).cloned();
    with_changes(method, &present.unwrap_or_default(), &changes).map(Some)
}

pub(super) fn object_or_null(
    method: &'static str,
    field: &str,
    value: Value,
) -> Result<Option<Map<String, Value>>, RpcErrorObject> {
    match value {
        Value::Null => Ok(None),
        Value::Object(fields) => Ok(Some(fields)),
        _ => Err(RpcErrorObject::invalid_params(format!(
            "{method}: {field} must be an object or null"
        ))),
    }
}

pub(super) fn apply(world: &mut World, command: SceneCommand) -> Result<Value, RpcErrorObject> {
    let result = apply_scene_command(world, command).map_err(|error| match error {
        SceneError::Physics(_) => RpcErrorObject::invalid_params(error),
        _ => RpcErrorObject::server_error(error),
    })?;
    serde_json::to_value(result).map_err(RpcErrorObject::server_error)
}

#[cfg(test)]
mod tests;
