use std::collections::BTreeMap;
use std::sync::Arc;

use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::{Entity, World};

use crate::{
    AnimationClip, AnimationError, AnimationLayerState, AnimationTarget, Animator, AnimatorState,
    Model, ModelPath, PlayAnimationArgs, Playback, PlayingClip, SceneCommandResult, SceneError,
};

pub(crate) fn animator(world: &World, id: u64) -> Result<(Entity, &Animator), SceneError> {
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(id));
    }
    let animator = world
        .get_component::<Animator>(entity)
        .ok_or(AnimationError::NoAnimator(id))?;
    Ok((entity, animator))
}

/// The clip, time and length of one playback, as the state reports them.
struct ClipState {
    clip: Option<String>,
    from: Option<String>,
    time: f32,
    length: f32,
    speed: f32,
    looped: bool,
    finished: bool,
}

fn clip_state(world: &World, playback: &Playback) -> Result<ClipState, SceneError> {
    let Some(main) = &playback.main else {
        return Ok(ClipState {
            clip: None,
            from: None,
            time: 0.0,
            length: 0.0,
            speed: 1.0,
            looped: false,
            finished: false,
        });
    };
    let length = AnimationClip::assets(world)
        .get(main.clip)
        .ok_or_else(|| AnimationError::ClipNotReady(main.name.clone()))?
        .length;
    let time = main.time.min(length);
    Ok(ClipState {
        clip: Some(main.name.clone()),
        from: Some(main.file.to_string()),
        time,
        length,
        speed: main.speed,
        looped: main.looped,
        finished: !main.looped && time >= length,
    })
}

/// Reads the animator's simulation clock, not the interpolated render pose.
///
/// # Errors
/// Returns an error if the entity has no animator or one of its active clips is unavailable.
pub fn animator_state(world: &World, id: u64) -> Result<AnimatorState, SceneError> {
    let (_, animator) = animator(world, id)?;
    state_of(world, animator)
}

/// A command reads the state of its new animator before it changes the world, so a clip that
/// is not ready gives an error and changes nothing.
pub(crate) fn state_of(world: &World, animator: &Animator) -> Result<AnimatorState, SceneError> {
    let layers = animator
        .layers()
        .iter()
        .map(|layer| {
            let clip = clip_state(world, &layer.playback)?;
            Ok(AnimationLayerState {
                name: layer.name().to_owned(),
                bones: layer.bones().to_vec(),
                weight: layer.weight(),
                clip: clip.clip,
                from: clip.from,
                time: clip.time,
                length: clip.length,
                speed: clip.speed,
                looped: clip.looped,
                finished: clip.finished,
            })
        })
        .collect::<Result<_, SceneError>>()?;
    let base = clip_state(world, &animator.base)?;
    Ok(AnimatorState {
        model: animator.model.to_string(),
        clip: base.clip,
        from: base.from,
        time: base.time,
        length: base.length,
        speed: base.speed,
        looped: base.looped,
        finished: base.finished,
        layers,
    })
}

fn resolve_clip(
    world: &mut World,
    file: &ModelPath,
    name: &str,
) -> Result<(Handle<AnimationClip>, Arc<AnimationClip>, u32), SceneError> {
    let server = world
        .get_resource_mut::<AssetServer>()
        .ok_or_else(|| AnimationError::SourceNotReady(file.to_string()))?;
    let load_state = server.state(file.asset_path()).cloned();
    let Some(load_state) = load_state else {
        return Err(AnimationError::SourceNotReady(file.to_string()).into());
    };
    let handle = server.load::<Model>(&file.to_string())?;
    // The asset store keeps the last good data during a reload and after a failed reload.
    let models = server.assets::<Model>();
    let model = models
        .get(handle)
        .ok_or_else(|| source_unavailable(file, &load_state))?;
    let (_, path) = model
        .clips
        .iter()
        .find(|(clip, _)| clip == name)
        .ok_or_else(|| {
            if load_state != LoadState::Ready {
                return source_unavailable(file, &load_state);
            }
            if model.clips.is_empty() {
                return AnimationError::NoClips {
                    clip: name.to_owned(),
                    file: file.to_string(),
                };
            }
            AnimationError::UnknownClip {
                clip: name.to_owned(),
                file: file.to_string(),
                available: model
                    .clips
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            }
        })?;
    let handle = server.load::<AnimationClip>(&path.to_string())?;
    let clips = server.assets::<AnimationClip>();
    let clip = clips
        .get(handle)
        .cloned()
        .ok_or_else(|| AnimationError::ClipNotReady(path.to_string()))?;
    let version = clips
        .version(handle)
        .ok_or_else(|| AnimationError::ClipNotReady(path.to_string()))?;
    Ok((handle, clip, version))
}

fn source_unavailable(file: &ModelPath, state: &LoadState) -> AnimationError {
    match state {
        LoadState::Loading => AnimationError::SourceLoading(file.to_string()),
        LoadState::Failed(error) => AnimationError::SourceLoadFailed {
            file: file.to_string(),
            source: Box::new(error.clone()),
        },
        LoadState::Ready => AnimationError::SourceNotReady(file.to_string()),
    }
}

struct Binding<'a> {
    missing: Vec<&'a str>,
    matching: Vec<Entity>,
}

fn validate_binding<'a>(
    world: &World,
    entity: Entity,
    model: &ModelPath,
    file: &ModelPath,
    clip: &'a AnimationClip,
) -> Result<Binding<'a>, AnimationError> {
    let mut counts = BTreeMap::new();
    let mut matching = Vec::new();
    for (target_entity, target) in world.query::<AnimationTarget>() {
        if target.animator == entity {
            *counts.entry(target.path).or_insert(0usize) += 1;
            if clip.tracks.contains_key(&target.path) {
                matching.push(target_entity);
            }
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
    matching.sort_unstable_by_key(|entity| entity.to_u64());
    Ok(Binding { missing, matching })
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
    let index = args
        .layer
        .as_deref()
        .map(|name| layer_index(&next, name))
        .transpose()?;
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
    if let Some(index) = index {
        let layer = &next.layers[index];
        if !clip.tracks.keys().any(|&path| layer.mask().contains(path)) {
            return Err(AnimationError::NoLayerTrack {
                clip: args.clip,
                layer: layer.name.clone(),
            }
            .into());
        }
    }
    let Animator {
        model,
        base,
        layers,
        warned_partial_bindings,
    } = &mut next;
    let playback = match index {
        None => base,
        Some(index) => &mut layers[index].playback,
    };
    let repeated = playback
        .main
        .as_ref()
        .is_some_and(|main| main.clip == handle && main.name == args.clip);
    let bound_targets = match playback.main.as_mut() {
        Some(main)
            if repeated
                && main.bound_version == version
                && main.bound_targets.iter().any(|&target| {
                    world
                        .get_component::<AnimationTarget>(target)
                        .is_some_and(|target| {
                            target.animator == entity && clip.tracks.contains_key(&target.path)
                        })
                }) =>
        {
            std::mem::take(&mut main.bound_targets)
        }
        _ => {
            let binding = validate_binding(world, entity, model, &file, &clip)?;
            if !binding.missing.is_empty()
                && warned_partial_bindings.insert((handle, args.clip.clone()))
            {
                let count = binding.missing.len();
                let paths = &binding.missing[..count.min(3)];
                tracing::warn!(clip = %clip.name, %model, %file, count, ?paths, "animation has unmatched tracks");
            }
            binding.matching
        }
    };
    let main = match playback.main.take() {
        Some(mut main) if repeated => {
            // Godot 4.7 AnimationPlayer restarts the same clip at its end (MIT).
            let default_time = if !main.looped && main.time >= clip.length {
                0.0
            } else {
                main.time
            };
            let time = args.time.unwrap_or(default_time).min(clip.length);
            if args.time.is_some()
                || args.speed == 0.0
                || time != main.time
                || main.looped != args.looped
            {
                main.last_step = 0.0;
            }
            main.time = time;
            main.bound_version = version;
            main.bound_targets = bound_targets;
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
                bound_targets,
            };
            playback.begin_transition(old, Some(&main), args.crossfade);
            main
        }
    };
    playback.main = Some(main);
    let state = state_of(world, &next)?;
    world.insert_component(entity, next);
    Ok(SceneCommandResult::Animation(state))
}

pub(crate) fn layer_index(animator: &Animator, name: &str) -> Result<usize, AnimationError> {
    animator
        .layers
        .iter()
        .position(|layer| layer.name == name)
        .ok_or_else(|| {
            let names: Vec<_> = animator.layers.iter().map(|layer| layer.name()).collect();
            AnimationError::UnknownLayer {
                layer: name.to_owned(),
                available: if names.is_empty() {
                    "It has no layers.".to_owned()
                } else {
                    format!("It has {}.", names.join(", "))
                },
            }
        })
}
