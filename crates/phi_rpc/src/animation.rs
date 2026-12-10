use phi_core::World;
use phi_scene::{
    animator_state, apply_scene_command, propagate_transforms, PlayAnimationArgs, SceneCommand,
    SceneCommandResult,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct StateArgs {
    id: u64,
}

pub(crate) fn play(world: &mut World, params: Value) -> Result<Value, String> {
    let args: PlayAnimationArgs =
        serde_json::from_value(params).map_err(|error| error.to_string())?;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(source) = &args.from {
        use phi_core::Entity;
        use phi_scene::{AnimationError, Animator, SceneError};
        let entity = Entity::from_u64(args.id);
        if !world.is_alive(entity) {
            return Err(SceneError::EntityNotFound(args.id).to_string());
        }
        if world.get_component::<Animator>(entity).is_none() {
            return Err(AnimationError::NoAnimator(args.id).to_string());
        }
        crate::scene_assets::wait_for_animation_source(world, source)?;
    }
    let exact_pose = args.time.is_some();
    let SceneCommandResult::Animation(state) =
        apply_scene_command(world, SceneCommand::PlayAnimation(args))
            .map_err(|error| error.to_string())?
    else {
        unreachable!("PlayAnimation returns the animator state");
    };
    if exact_pose {
        phi_animation::write_poses(world).map_err(|error| error.to_string())?;
        propagate_transforms(world);
    }
    serde_json::to_value(state).map_err(|error| error.to_string())
}

pub(crate) fn state(world: &World, params: Value) -> Result<Value, String> {
    let args: StateArgs = serde_json::from_value(params).map_err(|error| error.to_string())?;
    serde_json::to_value(animator_state(world, args.id).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())
}
