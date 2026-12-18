use phi_core::World;
use phi_scene::{
    apply_scene_command, BurstParticlesArgs, ParticlesError, SceneCommand, SceneError,
    SetParticleEmitterArgs, SetParticlesArgs,
};
use serde::Deserialize;
use serde_json::Value;

use crate::RpcErrorObject;

#[derive(Deserialize)]
struct IdArgs {
    id: u64,
}

pub(crate) fn set(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: SetParticlesArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(effect) = &args.effect {
        wait_for_effect(world, effect).map_err(RpcErrorObject::server_error)?;
    }
    command(world, SceneCommand::SetParticles(args))
}

pub(crate) fn clear(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: IdArgs = serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    command(world, SceneCommand::ClearParticles { id: args.id })
}

pub(crate) fn burst(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: BurstParticlesArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    command(world, SceneCommand::BurstParticles(args))
}

pub(crate) fn set_emitter(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: SetParticleEmitterArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    command(world, SceneCommand::SetParticleEmitter(Box::new(args)))
}

/// Waits for the effect file, so that the next step plays it. An effect that never loaded
/// gives its load error.
#[cfg(not(target_arch = "wasm32"))]
fn wait_for_effect(world: &mut World, effect: &phi_scene::EffectPath) -> Result<(), String> {
    use phi_asset::{AssetServer, LoadState};
    let state = crate::scene_assets::wait_for_asset(world, effect.asset_path())?;
    let Some(server) = world.get_resource_mut::<AssetServer>() else {
        return Ok(());
    };
    let handle = server
        .load::<phi_scene::ParticleEffect>(&effect.asset_path().to_string())
        .map_err(|error| error.to_string())?;
    match (server.get(handle), state) {
        (Some(_), _) => Ok(()),
        (None, Some(LoadState::Failed(error))) => Err(error.to_string()),
        (None, _) => Err(format!("{} did not load", effect.asset_path())),
    }
}

fn command(world: &mut World, command: SceneCommand) -> Result<Value, RpcErrorObject> {
    let result = apply_scene_command(world, command).map_err(command_error)?;
    serde_json::to_value(result).map_err(RpcErrorObject::server_error)
}

fn command_error(error: SceneError) -> RpcErrorObject {
    if matches!(
        &error,
        SceneError::Particles(ParticlesError::UnknownEmitter { .. } | ParticlesError::BadPatch(_))
    ) {
        RpcErrorObject::invalid_params(error)
    } else {
        RpcErrorObject::server_error(error)
    }
}
