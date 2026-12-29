use phi_core::World;
use phi_ragdoll::rig_report;
use phi_scene::{apply_scene_command, PhysicsRigFile, RagdollError, SceneCommand, SceneError};
use serde::Deserialize;
use serde_json::Value;

use crate::RpcErrorObject;

/// The blend of `PhysicsRig.stopRagdoll()` with no options.
const DEFAULT_BLEND: f32 = 0.2;

#[derive(Deserialize)]
struct StateArgs {
    id: u64,
}

#[derive(Deserialize)]
struct StartArgs {
    id: u64,
    #[serde(default)]
    strength: f32,
    #[serde(default)]
    from: Option<String>,
}

#[derive(Deserialize)]
struct StopArgs {
    id: u64,
    #[serde(default = "default_blend")]
    blend: f32,
}

#[derive(Deserialize)]
struct SetRigArgs {
    id: u64,
    rig: PhysicsRigFile,
}

fn default_blend() -> f32 {
    DEFAULT_BLEND
}

pub(crate) fn start(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let StartArgs { id, strength, from } = args(params)?;
    command(world, id, SceneCommand::StartRagdoll { id, from, strength })
}

pub(crate) fn stop(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let StopArgs { id, blend } = args(params)?;
    command(world, id, SceneCommand::StopRagdoll { id, blend })
}

pub(crate) fn set_rig(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let SetRigArgs { id, rig } = args(params)?;
    command(world, id, SceneCommand::SetPhysicsRig { id, rig })
}

pub(crate) fn state(world: &World, params: Value) -> Result<Value, RpcErrorObject> {
    let StateArgs { id } = args(params)?;
    report(world, id)
}

/// An error in the rig names the field, such as `rig.parts[0].mass`, as a scene load does.
fn args<T: for<'de> Deserialize<'de>>(params: Value) -> Result<T, RpcErrorObject> {
    serde_path_to_error::deserialize(params).map_err(|error| {
        RpcErrorObject::invalid_params(phi_json::error_at(error.path(), error.inner()))
    })
}

/// Each command gives the state after it, as `animation.play` does.
fn command(world: &mut World, id: u64, command: SceneCommand) -> Result<Value, RpcErrorObject> {
    apply_scene_command(world, command).map_err(command_error)?;
    report(world, id)
}

fn report(world: &World, id: u64) -> Result<Value, RpcErrorObject> {
    let report = rig_report(world, id).map_err(command_error)?;
    serde_json::to_value(report).map_err(RpcErrorObject::server_error)
}

/// A wrong option or rig is an error of the call. A model with no rig, or a game with no ragdoll
/// plugin, is an error of the game.
fn command_error(error: SceneError) -> RpcErrorObject {
    if matches!(
        &error,
        SceneError::Physics(_)
            | SceneError::Ragdoll(
                RagdollError::NoPartOn { .. }
                    | RagdollError::Strength(_)
                    | RagdollError::BlendTime(_)
            )
    ) {
        RpcErrorObject::invalid_params(error)
    } else {
        RpcErrorObject::server_error(error)
    }
}
