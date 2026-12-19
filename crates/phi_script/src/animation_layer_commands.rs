use std::collections::HashMap;

use phi_core::{Entity, World};
use phi_scene::{apply_scene_command, SceneCommand, SetAnimationLayerArgs, StopAnimationArgs};
use serde::Deserialize;
use serde_json::Value;

use crate::command_error::CommandError;
use crate::command_payload::read;
use crate::play_animation::animator_entity;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireSetLayer {
    id: i64,
    layer: String,
    bones: Option<Vec<String>>,
    weight: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireStop {
    id: i64,
    layer: String,
    crossfade: f32,
}

pub(crate) fn set_layer(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    let args: WireSetLayer = read(raw, "set_animation_layer")?;
    let entity = animator_entity(world, ids, args.id)?;
    apply_scene_command(
        world,
        SceneCommand::SetAnimationLayer(SetAnimationLayerArgs {
            id: entity.to_u64(),
            layer: args.layer,
            bones: args.bones,
            weight: args.weight,
        }),
    )?;
    Ok(())
}

pub(crate) fn stop(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    let args: WireStop = read(raw, "stop_animation")?;
    let entity = animator_entity(world, ids, args.id)?;
    apply_scene_command(
        world,
        SceneCommand::StopAnimation(StopAnimationArgs {
            id: entity.to_u64(),
            layer: args.layer,
            crossfade: args.crossfade,
        }),
    )?;
    Ok(())
}
