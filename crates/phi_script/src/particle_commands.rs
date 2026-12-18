use std::collections::HashMap;

use phi_core::{Entity, World};
use phi_scene::{
    apply_scene_command, BurstParticlesArgs, SceneCommand, SetParticleEmitterArgs, SetParticlesArgs,
};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use crate::command_error::CommandError;
use crate::command_payload::read;

#[derive(Deserialize)]
struct WireId {
    id: i64,
}

/// The scene command arguments in `raw`, with the world ID of the script entity. So a script
/// command has the fields, the checks and the messages of the RPC method.
fn scene_args<T: DeserializeOwned>(
    world: &World,
    ids: &HashMap<i64, Entity>,
    mut raw: Value,
    op: &'static str,
) -> Result<T, CommandError> {
    let WireId { id } = read(raw.clone(), op)?;
    let entity = ids
        .get(&id)
        .copied()
        .filter(|&entity| world.is_alive(entity))
        .ok_or(CommandError::UnknownParticlesEntity(id))?;
    raw["id"] = entity.to_u64().into();
    read(raw, op)
}

pub(crate) fn set(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    let args: SetParticlesArgs = scene_args(world, ids, raw, "set_particles")?;
    apply_scene_command(world, SceneCommand::SetParticles(args))?;
    Ok(())
}

pub(crate) fn clear(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ClearArgs {
        id: u64,
    }
    let ClearArgs { id } = scene_args(world, ids, raw, "clear_particles")?;
    apply_scene_command(world, SceneCommand::ClearParticles { id })?;
    Ok(())
}

pub(crate) fn set_emitter(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    let args: SetParticleEmitterArgs = scene_args(world, ids, raw, "set_particle_emitter")?;
    apply_scene_command(world, SceneCommand::SetParticleEmitter(Box::new(args)))?;
    Ok(())
}

pub(crate) fn burst(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    let args: BurstParticlesArgs = scene_args(world, ids, raw, "burst_particles")?;
    apply_scene_command(world, SceneCommand::BurstParticles(args))?;
    Ok(())
}
