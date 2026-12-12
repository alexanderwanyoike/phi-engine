use std::collections::HashMap;

use phi_core::{Entity, World};
use phi_scene::{apply_scene_command, ModelPath, PlayAnimationArgs, SceneCommand};
use serde::Deserialize;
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
}

pub(crate) fn apply(
    world: &mut World,
    ids: &HashMap<i64, Entity>,
    raw: Value,
) -> Result<(), CommandError> {
    let args: WirePlay = serde_json::from_value(raw).map_err(CommandError::AnimationPayload)?;
    let entity = ids
        .get(&args.id)
        .copied()
        .filter(|&entity| world.is_alive(entity))
        .ok_or(CommandError::UnknownAnimationEntity(args.id))?;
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
            layer: None,
        }),
    )?;
    Ok(())
}
