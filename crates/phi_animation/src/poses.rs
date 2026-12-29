use std::collections::BTreeMap;

use phi_core::{Entity, Transform3D, World};
use phi_scene::{
    AnimationClip, AnimationTarget, Animator, BoneTrack, ClipPose, Playback, PlayingClip,
    RenderPose3D,
};

use crate::{
    clock::render_time, pose_blend::PoseBlend, pose_error::warn_once, sample_rotation, sample_vec3,
    PoseError, SamplingError,
};

fn sample(
    track: Option<&BoneTrack>,
    rest: Transform3D,
    time: f32,
) -> Result<Transform3D, SamplingError> {
    let Some(track) = track else {
        return Ok(rest);
    };
    Ok(Transform3D {
        position: track
            .translation
            .as_ref()
            .map_or(Ok(rest.position), |keys| sample_vec3(keys, time))?,
        rotation: track
            .rotation
            .as_ref()
            .map_or(Ok(rest.rotation), |keys| sample_rotation(keys, time))?,
        scale: track
            .scale
            .as_ref()
            .map_or(Ok(rest.scale), |keys| sample_vec3(keys, time))?,
    })
}

fn sample_playing(
    playing: &PlayingClip,
    clip: &AnimationClip,
    target: &AnimationTarget,
    below: Transform3D,
    fraction: Option<f32>,
) -> Result<Transform3D, SamplingError> {
    let time = fraction.map_or(playing.time.min(clip.length), |fraction| {
        render_time(playing, clip.length, fraction)
    });
    sample(clip.tracks.get(&target.path), below, time)
}

type Failure<'a> = (&'a PlayingClip, SamplingError);

/// Mixes the clips of one playback over `below`, the pose of the bone under this playback.
/// The outgoing clips take their greedy weights and the main clip the remainder, as in Bevy
/// `AnimationTransitions`. `weight` scales them all, and `below` gets the rest, as in Godot
/// `AnimationNodeBlend2`. A missing track samples as `below`. `None` if no clip is ready or
/// the playback is empty. `below` once after a layer ends (see `Playback::has_ended`).
fn sample_playback<'a>(
    playback: &'a Playback,
    target: &AnimationTarget,
    below: Transform3D,
    weight: f32,
    fraction: Option<f32>,
    lookup: impl Fn(&PlayingClip) -> Option<&'a AnimationClip>,
) -> Result<Option<Transform3D>, Failure<'a>> {
    let main = match &playback.main {
        Some(main) => match lookup(main) {
            Some(clip) => Some((main, clip)),
            None => return Ok(None),
        },
        None => None,
    };
    let fades = playback.fades(fraction);
    if main.is_none() && fades.is_empty() {
        return Ok(playback.has_ended().then_some(below));
    }
    // A sum of equal poses can change their last bits, so a bone that no clip moves keeps `below`.
    let moves = |clip: &AnimationClip| clip.tracks.contains_key(&target.path);
    let Some(culprit) = main
        .filter(|&(_, clip)| moves(clip))
        .map(|(main, _)| main)
        .or_else(|| {
            fades
                .iter()
                .rev()
                .filter_map(|fade| fade.playing.as_ref())
                .find(|&playing| lookup(playing).is_some_and(moves))
        })
    else {
        return Ok(Some(below));
    };
    let mut blend = PoseBlend::default();
    let remaining = playback.try_fade_shares(&lookup, fraction, |clip, share| {
        let fade_weight = share * weight;
        if fade_weight <= 0.0 {
            return Ok(());
        }
        let pose = match clip {
            Some((playing, clip)) => sample_playing(playing, clip, target, below, fraction)
                .map_err(|source| (playing, source))?,
            None => below,
        };
        blend.add(pose, fade_weight);
        Ok(())
    })?;
    let main_pose = |main: &'a PlayingClip, clip| {
        sample_playing(main, clip, target, below, fraction).map_err(|source| (main, source))
    };
    match main {
        Some((main, clip)) if remaining == 1.0 && weight == 1.0 => {
            return main_pose(main, clip).map(Some);
        }
        Some((main, clip)) if remaining > 0.0 => {
            blend.add(main_pose(main, clip)?, remaining * weight);
        }
        // After a stop, nothing is the main clip of the layer.
        None if remaining > 0.0 => blend.add(below, remaining * weight),
        _ => {}
    }
    if weight < 1.0 {
        blend.add(below, 1.0 - weight);
    }
    blend.finish().map(Some).map_err(|source| (culprit, source))
}

/// The base pose, then each layer whose bones include this target, from the bottom to the top.
/// With no base clip, a bone of a layer starts from its rest pose. `None` keeps the transform.
fn sample_animator<'a>(
    animator: &'a Animator,
    target: &AnimationTarget,
    fraction: Option<f32>,
    lookup: impl Fn(&PlayingClip) -> Option<&'a AnimationClip> + Copy,
) -> Result<Option<Transform3D>, Failure<'a>> {
    let mut pose = sample_playback(&animator.base, target, target.rest, 1.0, fraction, lookup)?;
    for layer in animator.layers() {
        if !layer.mask().contains(target.path) {
            continue;
        }
        let weight = fraction.map_or(layer.weight(), |fraction| layer.render_weight(fraction));
        if weight == 0.0 {
            // With no base clip, the bone must not keep the last pose of the layer.
            if pose.is_none() && (layer.playback.is_active() || layer.playback.has_ended()) {
                pose = Some(target.rest);
            }
            continue;
        }
        let below = pose.unwrap_or(target.rest);
        if let Some(layer_pose) =
            sample_playback(&layer.playback, target, below, weight, fraction, lookup)?
        {
            pose = Some(layer_pose);
        }
    }
    Ok(pose)
}

#[derive(Default)]
struct PoseBatch {
    poses: Vec<(Entity, Entity, Transform3D)>,
    failures: BTreeMap<u64, PoseError>,
}

fn collect(world: &World, fraction: Option<f32>) -> PoseBatch {
    let assets = AnimationClip::assets(world);
    let mut batch = PoseBatch::default();
    for (entity, target) in world.query::<AnimationTarget>() {
        if batch.failures.contains_key(&target.animator.to_u64()) {
            continue;
        }
        let Some(animator) = world.get_component::<Animator>(target.animator) else {
            continue;
        };
        match sample_animator(animator, target, fraction, |playing| {
            assets.get(playing.clip).map(AsRef::as_ref)
        }) {
            Ok(Some(pose)) => batch.poses.push((target.animator, entity, pose)),
            Ok(None) => {}
            Err((playing, source)) => {
                batch.failures.insert(
                    target.animator.to_u64(),
                    PoseError {
                        animator: target.animator,
                        entity,
                        file: playing.file.clone(),
                        clip: playing.name.clone(),
                        source,
                    },
                );
            }
        }
    }
    batch
}

pub(crate) fn clear_render_poses(world: &mut World) {
    let entities: Vec<_> = world
        .query::<RenderPose3D>()
        .into_iter()
        .map(|(entity, _)| entity)
        .collect();
    for entity in entities {
        world.remove_component::<RenderPose3D>(entity);
    }
}

fn apply_poses(world: &mut World, fraction: Option<f32>) -> BTreeMap<u64, PoseError> {
    let batch = collect(world, fraction);
    clear_render_poses(world);
    for (animator, entity, pose) in batch.poses {
        if batch.failures.contains_key(&animator.to_u64()) {
            continue;
        }
        // Physics owns the transform and the smooth pose of a bone with a clip pose.
        let has_clip_pose = world.get_component::<ClipPose>(entity).is_some();
        match (fraction, has_clip_pose) {
            (Some(_), true) => {}
            (Some(_), false) => {
                world.insert_component(entity, RenderPose3D(pose));
            }
            (None, true) => {
                world.insert_component(entity, ClipPose(pose));
            }
            (None, false) => {
                world.insert_component(entity, pose);
            }
        }
    }
    batch.failures
}

fn report_failures(world: &mut World, failures: &BTreeMap<u64, PoseError>) {
    for failure in failures.values() {
        warn_once(world, failure);
    }
}

/// Writes the exact simulation pose of every active animation.
/// Also removes the interpolated poses so an immediate capture uses the exact pose.
///
/// # Errors
/// Returns an error if a track cannot be sampled. Only the failed animator keeps its old pose.
pub fn write_poses(world: &mut World) -> Result<(), PoseError> {
    let failures = apply_poses(world, None);
    report_failures(world, &failures);
    failures.into_values().next().map_or(Ok(()), Err)
}

/// Writes the exact simulation poses for capture after an explicit animation seek.
///
/// # Errors
/// Returns an error if the requested animator cannot be sampled.
pub fn write_pose_for(world: &mut World, animator: Entity) -> Result<(), PoseError> {
    let mut failures = apply_poses(world, None);
    report_failures(world, &failures);
    failures.remove(&animator.to_u64()).map_or(Ok(()), Err)
}

pub(crate) fn update_poses(world: &mut World, fraction: Option<f32>) {
    let failures = apply_poses(world, fraction);
    report_failures(world, &failures);
}
