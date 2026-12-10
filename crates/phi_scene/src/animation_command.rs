use std::collections::BTreeMap;
use std::sync::Arc;

use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::{Entity, World};

use crate::{
    AnimationClip, AnimationError, AnimationTarget, Animator, AnimatorState, Model, ModelPath,
    PlayAnimationArgs, PlayingClip, SceneCommandResult, SceneError,
};

fn animator(world: &World, id: u64) -> Result<(Entity, &Animator), SceneError> {
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(id));
    }
    let animator = world
        .get_component::<Animator>(entity)
        .ok_or(AnimationError::NoAnimator(id))?;
    Ok((entity, animator))
}

fn state(animator: &Animator, length: f32) -> AnimatorState {
    let main = animator.main.as_ref();
    let time = main.map_or(0.0, |main| main.time.min(length));
    AnimatorState {
        model: animator.model.to_string(),
        clip: main.map(|main| main.name.clone()),
        from: main.map(|main| main.file.to_string()),
        time,
        length,
        speed: main.map_or(1.0, |main| main.speed),
        looped: main.is_some_and(|main| main.looped),
        finished: main.is_some_and(|main| !main.looped && time >= length),
    }
}

/// Reads the animator's simulation clock, not the interpolated render pose.
///
/// # Errors
/// Returns an error if the entity has no animator or its active clip is unavailable.
pub fn animator_state(world: &World, id: u64) -> Result<AnimatorState, SceneError> {
    let (_, animator) = animator(world, id)?;
    let length = match &animator.main {
        None => 0.0,
        Some(main) => {
            AnimationClip::assets(world)
                .get(main.clip)
                .ok_or_else(|| AnimationError::ClipNotReady(main.name.clone()))?
                .length
        }
    };
    Ok(state(animator, length))
}

fn resolve_clip(
    world: &mut World,
    file: &ModelPath,
    name: &str,
) -> Result<(Handle<AnimationClip>, Arc<AnimationClip>, u32), SceneError> {
    let server = world
        .get_resource_mut::<AssetServer>()
        .ok_or_else(|| AnimationError::SourceNotReady(file.to_string()))?;
    if server.state(file.asset_path()) != Some(&LoadState::Ready) {
        return Err(AnimationError::SourceNotReady(file.to_string()).into());
    }
    let handle = server.load::<Model>(&file.to_string())?;
    let models = server.assets::<Model>();
    let model = models
        .get(handle)
        .ok_or_else(|| AnimationError::SourceNotReady(file.to_string()))?;
    let (_, path) = model
        .clips
        .iter()
        .find(|(clip, _)| clip == name)
        .ok_or_else(|| AnimationError::UnknownClip {
            clip: name.to_owned(),
            file: file.to_string(),
            available: model
                .clips
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        })?;
    let handle = server.load::<AnimationClip>(&path.to_string())?;
    let clip = server
        .assets::<AnimationClip>()
        .get(handle)
        .cloned()
        .ok_or_else(|| AnimationError::ClipNotReady(path.to_string()))?;
    let version = server
        .ready_version(path)
        .ok_or_else(|| AnimationError::ClipNotReady(path.to_string()))?;
    Ok((handle, clip, version))
}

fn validate_binding<'a>(
    world: &World,
    entity: Entity,
    model: &ModelPath,
    file: &ModelPath,
    clip: &'a AnimationClip,
) -> Result<Vec<&'a str>, AnimationError> {
    let mut counts = BTreeMap::new();
    for (_, target) in world.query::<AnimationTarget>() {
        if target.animator == entity {
            *counts.entry(target.path).or_insert(0usize) += 1;
        }
    }
    let mut missing = Vec::new();
    for (id, track) in &clip.tracks {
        match counts.get(id).copied().unwrap_or_default() {
            0 => missing.push(track.path.as_str()),
            1 => (),
            _ => {
                return Err(AnimationError::AmbiguousPath {
                    clip: clip.name.clone(),
                    path: track.path.clone(),
                    model: model.to_string(),
                })
            }
        }
    }
    if missing.len() == clip.tracks.len() {
        return Err(AnimationError::NoMatchingTrack {
            clip: clip.name.clone(),
            file: file.to_string(),
            model: model.to_string(),
        });
    }
    Ok(missing)
}

pub(crate) fn play(
    world: &mut World,
    args: PlayAnimationArgs,
) -> Result<SceneCommandResult, SceneError> {
    let (entity, current) = animator(world, args.id)?;
    let mut next = current.clone();
    if !args.speed.is_finite() || args.speed < 0.0 {
        return Err(AnimationError::InvalidSpeed(args.speed).into());
    }
    if !args.crossfade.is_finite() || args.crossfade < 0.0 {
        return Err(AnimationError::InvalidCrossfade(args.crossfade).into());
    }
    let file = args.from.unwrap_or_else(|| next.model.clone());
    let (handle, clip, version) = resolve_clip(world, &file, &args.clip)?;
    if let Some(time) = args.time {
        if !time.is_finite() || !(0.0..=clip.length).contains(&time) {
            return Err(AnimationError::InvalidTime {
                clip: args.clip,
                length: clip.length,
                time,
            }
            .into());
        }
    }
    let repeated = next
        .main
        .as_ref()
        .is_some_and(|main| main.clip == handle && main.name == args.clip);
    if !repeated
        || next
            .main
            .as_ref()
            .is_some_and(|main| main.bound_version != version)
    {
        let missing = validate_binding(world, entity, &next.model, &file, &clip)?;
        if !missing.is_empty()
            && next
                .warned_partial_bindings
                .insert((handle, args.clip.clone()))
        {
            let count = missing.len();
            let paths = &missing[..count.min(3)];
            tracing::warn!(clip = %clip.name, model = %next.model, %file, count, ?paths, "animation has unmatched tracks");
        }
    }
    let main = match next.main.take() {
        Some(mut main) if repeated => {
            let time = args.time.unwrap_or(main.time).min(clip.length);
            if args.time.is_some()
                || args.speed == 0.0
                || time != main.time
                || main.looped != args.looped
            {
                main.last_step = 0.0;
            }
            main.time = time;
            main.bound_version = version;
            main.file = file;
            main.speed = args.speed;
            main.looped = args.looped;
            main
        }
        old => {
            let main = PlayingClip {
                clip: handle,
                name: args.clip,
                file,
                time: args.time.unwrap_or(0.0),
                speed: args.speed,
                looped: args.looped,
                last_step: 0.0,
                bound_version: version,
            };
            next.begin_transition(old, &main, args.crossfade);
            main
        }
    };
    next.main = Some(main);
    let result = state(&next, clip.length);
    world.insert_component(entity, next);
    Ok(SceneCommandResult::Animation(result))
}
