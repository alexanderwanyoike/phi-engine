use phi_core::{Entity, World};
use phi_scene::{
    animator_state, apply_scene_command, propagate_transforms, AnimationError, PlayAnimationArgs,
    SceneCommand, SceneCommandResult, SceneError,
};
use serde::Deserialize;
use serde_json::Value;

use crate::RpcErrorObject;

#[derive(Deserialize)]
struct StateArgs {
    id: u64,
}

pub(crate) fn play(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: PlayAnimationArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(source) = &args.from {
        use phi_scene::Animator;
        let entity = Entity::from_u64(args.id);
        if !world.is_alive(entity) {
            return Err(RpcErrorObject::server_error(SceneError::EntityNotFound(
                args.id,
            )));
        }
        if world.get_component::<Animator>(entity).is_none() {
            return Err(RpcErrorObject::server_error(AnimationError::NoAnimator(
                args.id,
            )));
        }
        crate::scene_assets::wait_for_animation_source(world, source)
            .map_err(RpcErrorObject::server_error)?;
    }
    let exact_pose = args.time.map(|_| Entity::from_u64(args.id));
    let SceneCommandResult::Animation(state) =
        apply_scene_command(world, SceneCommand::PlayAnimation(args)).map_err(command_error)?
    else {
        unreachable!("PlayAnimation returns the animator state");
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
    serde_json::to_value(animator_state(world, args.id).map_err(command_error)?)
        .map_err(RpcErrorObject::server_error)
}

fn command_error(error: SceneError) -> RpcErrorObject {
    if matches!(
        &error,
        SceneError::Animation(
            AnimationError::InvalidSpeed(_)
                | AnimationError::InvalidCrossfade(_)
                | AnimationError::InvalidTime { .. }
        )
    ) {
        RpcErrorObject::invalid_params(error)
    } else {
        RpcErrorObject::server_error(error)
    }
}
