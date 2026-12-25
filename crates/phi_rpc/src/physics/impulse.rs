//! The tool that pushes a body.

use phi_core::{Entity, Vec2, Vec3, World};
use phi_scene::{
    apply_scene_command, physics_dimension, PhysicsDimension, SceneCommand, SceneError,
};
use serde::Deserialize;
use serde_json::Value;

use super::{arguments, APPLY_IMPULSE};
use crate::RpcErrorObject;

#[derive(Deserialize)]
struct ImpulseArgs {
    id: u64,
    impulse: Vec<f32>,
}

impl ImpulseArgs {
    fn numbers<const N: usize>(&self) -> Result<[f32; N], RpcErrorObject> {
        <[f32; N]>::try_from(self.impulse.as_slice()).map_err(|_| {
            RpcErrorObject::invalid_params(format!(
                "{APPLY_IMPULSE} needs impulse with {N} numbers, because entity {} is in {N}D \
                 physics. It got {}.",
                self.id,
                self.impulse.len()
            ))
        })
    }
}

pub(crate) fn apply_impulse(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: ImpulseArgs = arguments(APPLY_IMPULSE, params)?;
    let id = args.id;
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(RpcErrorObject::server_error(SceneError::EntityNotFound(id)));
    }
    let command = match physics_dimension(world, entity) {
        Some(PhysicsDimension::Two) => SceneCommand::ApplyImpulse2D {
            id,
            impulse: Vec2::from_array(args.numbers()?),
            at: None,
        },
        Some(PhysicsDimension::Three) => SceneCommand::ApplyImpulse {
            id,
            impulse: Vec3::from_array(args.numbers()?),
            at: None,
        },
        None => {
            return Err(RpcErrorObject::server_error(format!(
                "entity {id} is in no physics world. {APPLY_IMPULSE} needs a dynamic body."
            )))
        }
    };
    let result = apply_scene_command(world, command).map_err(|error| match error {
        SceneError::ImpulseValue(_) => RpcErrorObject::invalid_params(error),
        _ => RpcErrorObject::server_error(error),
    })?;
    serde_json::to_value(result).map_err(RpcErrorObject::server_error)
}
