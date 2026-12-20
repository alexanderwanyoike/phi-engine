use phi_core::{Entity, World};
use phi_scene::{
    animator_markers, animator_state, apply_scene_command, passed_markers, propagate_transforms,
    AnimationError, AnimatorState, ModelPath, PassedMarker, PlayAnimationArgs, SceneCommand,
    SceneCommandResult, SceneError, SetAnimationLayerArgs, SetAnimationMarkersArgs,
    StopAnimationArgs,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::RpcErrorObject;

#[derive(Deserialize)]
struct StateArgs {
    id: u64,
}

#[derive(Serialize)]
struct StateResponse {
    #[serde(flatten)]
    state: AnimatorState,
    /// As with `layers`, an empty list stays out of the state.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    passed_markers: Vec<PassedMarker>,
}

pub(crate) fn play(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: PlayAnimationArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    wait_for_clip_file(world, args.id, args.from.as_ref())?;
    let exact_pose = args.time.map(|_| Entity::from_u64(args.id));
    animator_command(world, SceneCommand::PlayAnimation(args), exact_pose)
}

/// A clip of another file waits for that file, as a scene load does.
#[cfg(not(target_arch = "wasm32"))]
fn wait_for_clip_file(
    world: &mut World,
    id: u64,
    from: Option<&ModelPath>,
) -> Result<(), RpcErrorObject> {
    let Some(source) = from else {
        return Ok(());
    };
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(RpcErrorObject::server_error(SceneError::EntityNotFound(id)));
    }
    if world.get_component::<phi_scene::Animator>(entity).is_none() {
        return Err(RpcErrorObject::server_error(AnimationError::NoAnimator(id)));
    }
    crate::scene_assets::wait_for_animation_source(world, source)
        .map_err(RpcErrorObject::server_error)
}

/// A browser cannot block for a load, so the command gives its error for a file that is not ready.
#[cfg(target_arch = "wasm32")]
fn wait_for_clip_file(_: &mut World, _: u64, _: Option<&ModelPath>) -> Result<(), RpcErrorObject> {
    Ok(())
}

pub(crate) fn set_layer(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: SetAnimationLayerArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    animator_command(world, SceneCommand::SetAnimationLayer(args), None)
}

pub(crate) fn stop(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: StopAnimationArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    let exact_pose = (args.crossfade == 0.0).then(|| Entity::from_u64(args.id));
    animator_command(world, SceneCommand::StopAnimation(args), exact_pose)
}

/// With `exact_pose`, the command sets a pose that a capture must show without a game step.
fn animator_command(
    world: &mut World,
    command: SceneCommand,
    exact_pose: Option<Entity>,
) -> Result<Value, RpcErrorObject> {
    let SceneCommandResult::Animation(state) =
        apply_scene_command(world, command).map_err(command_error)?
    else {
        unreachable!("an animator command returns the animator state");
    };
    if let Some(animator) = exact_pose {
        let result = phi_animation::write_pose_for(world, animator);
        propagate_transforms(world);
        result.map_err(RpcErrorObject::server_error)?;
    }
    serde_json::to_value(state).map_err(RpcErrorObject::server_error)
}

pub(crate) fn state(world: &World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: StateArgs = serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    let state = StateResponse {
        state: animator_state(world, args.id).map_err(command_error)?,
        passed_markers: passed_markers(world, args.id).map_err(command_error)?,
    };
    serde_json::to_value(state).map_err(RpcErrorObject::server_error)
}

pub(crate) fn markers(world: &World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: StateArgs = serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    serde_json::to_value(animator_markers(world, args.id).map_err(command_error)?)
        .map_err(RpcErrorObject::server_error)
}

pub(crate) fn set_markers(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: SetAnimationMarkersArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    wait_for_clip_file(world, args.id, args.from.as_ref())?;
    let SceneCommandResult::Markers(markers) =
        apply_scene_command(world, SceneCommand::SetAnimationMarkers(args))
            .map_err(command_error)?
    else {
        unreachable!("a marker command returns the markers");
    };
    serde_json::to_value(markers).map_err(RpcErrorObject::server_error)
}

fn command_error(error: SceneError) -> RpcErrorObject {
    if matches!(
        &error,
        SceneError::Markers(_)
            | SceneError::Animation(
                AnimationError::InvalidSpeed(_)
                    | AnimationError::InvalidCrossfade(_)
                    | AnimationError::InvalidTime { .. }
                    | AnimationError::NoLayerName
                    | AnimationError::NoLayerBones(_)
                    | AnimationError::UnknownBone { .. }
                    | AnimationError::InvalidLayerWeight { .. }
                    | AnimationError::UnknownLayer { .. }
                    | AnimationError::NoLayerTrack { .. }
                    | AnimationError::InvalidStopCrossfade { .. }
            )
    ) {
        RpcErrorObject::invalid_params(error)
    } else {
        RpcErrorObject::server_error(error)
    }
}
