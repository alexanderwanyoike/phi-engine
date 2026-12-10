use phi_core::{App, Plugin, Stage, Time, World};
use phi_scene::{AnimationClip, Animator, PhysicsInterpolationEnabled};

use crate::{
    clock::advance,
    poses::{clear_render_poses, write_render_poses},
    write_poses,
};

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn name(&self) -> &'static str {
        "AnimationPlugin"
    }

    fn build(&self, app: &mut App) {
        // Like Godot's physics-mode AnimationMixer, the authoritative clock uses fixed steps.
        app.add_system(Stage::FixedPostUpdate, advance_clips)
            .add_system(Stage::Update, pose_for_render);
    }
}

fn advance_clips(world: &mut World) {
    let Some(dt) = world.get_resource::<Time>().map(|time| time.fixed_dt) else {
        return;
    };
    let assets = AnimationClip::assets(world);
    let active: Vec<_> = world
        .query::<Animator>()
        .into_iter()
        .filter_map(|(entity, animator)| {
            let main = animator.main.as_ref()?;
            let clip = assets.get(main.clip)?;
            Some((entity, clip.length))
        })
        .collect();
    for (entity, length) in active {
        if let Some(main) = world
            .get_component_mut::<Animator>(entity)
            .and_then(|animator| animator.main.as_mut())
        {
            advance(main, length, dt);
        }
    }
    if let Err(error) = write_poses(world) {
        tracing::warn!(%error, "animation simulation pose failed");
    }
}

fn pose_for_render(world: &mut World) {
    if !world
        .get_resource::<PhysicsInterpolationEnabled>()
        .copied()
        .unwrap_or_default()
        .0
    {
        clear_render_poses(world);
        return;
    }
    let fraction = world
        .get_resource::<Time>()
        .map_or(0.0, Time::fixed_fraction);
    if let Err(error) = write_render_poses(world, fraction) {
        tracing::warn!(%error, "animation render pose failed");
    }
}
