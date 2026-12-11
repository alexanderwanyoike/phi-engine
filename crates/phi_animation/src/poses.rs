use std::collections::BTreeMap;

use phi_core::{Entity, Transform3D, World};
use phi_scene::{
    AnimationClip, AnimationTarget, Animator, BoneTrack, Playback, PlayingClip, RenderPose3D,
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
    fraction: Option<f32>,
) -> Result<Transform3D, SamplingError> {
    let time = fraction.map_or(playing.time.min(clip.length), |fraction| {
        render_time(playing, clip.length, fraction)
    });
    sample(clip.tracks.get(&target.path), target.rest, time)
}

fn sample_playback<'a>(
    playback: &'a Playback,
    main: &'a PlayingClip,
    clip: &AnimationClip,
    target: &AnimationTarget,
    fraction: Option<f32>,
    lookup: impl Fn(&PlayingClip) -> Option<&'a AnimationClip>,
) -> Result<Transform3D, (&'a PlayingClip, SamplingError)> {
    let fades = if fraction.is_some() {
        playback.render_fading()
    } else {
        playback.fading()
    };
    let mut remaining = 1.0;
    let mut blend = PoseBlend::default();
    for fade in fades.iter().rev() {
        let Some(clip) = lookup(&fade.playing) else {
            continue;
        };
        let weight = fade.take_weight(&mut remaining, fraction.unwrap_or(1.0));
        if weight > 0.0 {
            blend.add(
                sample_playing(&fade.playing, clip, target, fraction)
                    .map_err(|source| (&fade.playing, source))?,
                weight,
            );
        }
    }
    if remaining == 1.0 {
        return sample_playing(main, clip, target, fraction).map_err(|source| (main, source));
    }
    if remaining > 0.0 {
        blend.add(
            sample_playing(main, clip, target, fraction).map_err(|source| (main, source))?,
            remaining,
        );
    }
    blend.finish().map_err(|source| (main, source))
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
        let Some(main) = &animator.base.main else {
            continue;
        };
        let Some(clip) = assets.get(main.clip) else {
            continue;
        };
        match sample_playback(&animator.base, main, clip, target, fraction, |playing| {
            assets.get(playing.clip).map(AsRef::as_ref)
        }) {
            Ok(pose) => batch.poses.push((target.animator, entity, pose)),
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
        if !batch.failures.contains_key(&animator.to_u64()) {
            if fraction.is_some() {
                world.insert_component(entity, RenderPose3D(pose));
            } else {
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
