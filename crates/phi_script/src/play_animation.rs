use std::collections::HashMap;

use phi_core::{Entity, World};
use phi_scene::{apply_scene_command, ModelPath, PlayAnimationArgs, SceneCommand};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;

use crate::command_error::CommandError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WirePlay {
    id: i64,
    clip: String,
    from: Option<String>,
    crossfade: f32,
    speed: f32,
    #[serde(rename = "loop")]
    looped: bool,
    time: Option<f32>,
    layer: Option<String>,
}

pub(crate) fn read<T: DeserializeOwned>(raw: Value, op: &'static str) -> Result<T, CommandError> {
    serde_json::from_value(raw).map_err(|source| CommandError::AnimationPayload { op, source })
}

pub(crate) fn animator_entity(
    world: &World,
    ids: &HashMap<i64, Entity>,
    id: i64,
) -> Result<Entity, CommandError> {
    ids.get(&id)
        .copied()
        .filter(|&entity| world.is_alive(entity))
        .ok_or(CommandError::UnknownAnimationEntity(id))
}

pub(crate) fn apply(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    let args: WirePlay = read(raw, "play_animation")?;
    let entity = animator_entity(world, ids, args.id)?;
    let from = args
        .from
        .as_deref()
        .map(ModelPath::new)
        .transpose()
        .map_err(CommandError::AnimationSource)?;
    apply_scene_command(
        world,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id: entity.to_u64(),
            clip: args.clip,
            from,
            crossfade: args.crossfade,
            speed: args.speed,
            looped: args.looped,
            time: args.time,
            layer: args.layer,
        }),
    )?;
    Ok(())
}
