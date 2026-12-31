use phi_core::World;
use phi_scene::{apply_scene_command, SceneCommand, WorldPosition};
use serde::Deserialize;
use serde_json::Value;

use crate::typed_params::typed_params;
use crate::RpcErrorObject;

#[derive(Deserialize)]
struct SetParentArgs {
    id: u64,
    parent: Option<u64>,
    #[serde(default = "default_keep_world")]
    keep_world: bool,
}

/// The default of `setParent()` of a script.
fn default_keep_world() -> bool {
    true
}

#[derive(Deserialize)]
struct SetWorldPositionArgs {
    id: u64,
    position: WorldPosition,
}

pub(crate) fn set_parent(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let SetParentArgs {
        id,
        parent,
        keep_world,
    } = typed_params(params)?;
    let command = SceneCommand::SetParent {
        id,
        parent,
        keep_world,
        teleport: !keep_world,
    };
    apply(world, command)
}

pub(crate) fn set_world_position(
    world: &mut World,
    params: Value,
) -> Result<Value, RpcErrorObject> {
    let SetWorldPositionArgs { id, position } = typed_params(params)?;
    apply(
        world,
        SceneCommand::SetWorldPosition {
            id,
            position,
            teleport: true,
        },
    )
}

fn apply(world: &mut World, command: SceneCommand) -> Result<Value, RpcErrorObject> {
    let result = apply_scene_command(world, command).map_err(RpcErrorObject::server_error)?;
    serde_json::to_value(result).map_err(RpcErrorObject::server_error)
}
