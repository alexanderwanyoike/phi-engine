use phi_core::{Entity, Transform3D, World};
use phi_scene::{AnimationClip, AnimationTarget, Animator, BoneTrack, RenderPose3D};

use crate::{clock::render_time, sample_rotation, sample_vec3, PoseError, SamplingError};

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

fn collect(world: &World, fraction: Option<f32>) -> Result<Vec<(Entity, Transform3D)>, PoseError> {
    let assets = AnimationClip::assets(world);
    let mut poses = Vec::new();
    for (entity, target) in world.query::<AnimationTarget>() {
        let Some(main) = world
            .get_component::<Animator>(target.animator)
            .and_then(|animator| animator.main.as_ref())
        else {
            continue;
        };
        let Some(clip) = assets.get(main.clip) else {
            continue;
        };
        let time = fraction.map_or(main.time.min(clip.length), |fraction| {
            render_time(main, clip.length, fraction)
        });
        let pose = sample(clip.tracks.get(&target.path), target.rest, time)
            .map_err(|source| PoseError { entity, source })?;
        poses.push((entity, pose));
    }
    Ok(poses)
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

/// Writes the exact simulation pose of every active animation.
/// Also removes the interpolated poses so an immediate capture uses the exact pose.
///
/// # Errors
/// Returns an error without changing any local pose if a track cannot be sampled.
pub fn write_poses(world: &mut World) -> Result<(), PoseError> {
    let poses = collect(world, None)?;
    clear_render_poses(world);
    for (entity, pose) in poses {
        world.insert_component(entity, pose);
    }
    Ok(())
}

pub(crate) fn write_render_poses(world: &mut World, fraction: f32) -> Result<(), PoseError> {
    let poses = collect(world, Some(fraction))?;
    clear_render_poses(world);
    for (entity, pose) in poses {
        world.insert_component(entity, RenderPose3D(pose));
    }
    Ok(())
}
