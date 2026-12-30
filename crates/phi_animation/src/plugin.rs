use phi_core::{App, Plugin, Stage, Time, World};
use phi_scene::{AnimationClip, Animator, PhysicsInterpolationEnabled, PlayingClip};

use crate::{
    clock::advance_playback,
    marker_pass::marker_pass,
    poses::{clear_render_poses, update_poses},
};

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn name(&self) -> &'static str {
        "phi_animation"
    }

    fn build(&self, app: &mut App) {
        // Like Godot's physics-mode AnimationMixer, the authoritative clock uses fixed steps.
        // The loader adds this plugin after the scripts, so the clip pose comes after
        // onFixedUpdate and before the physics step of the same step (ADR 0025).
        app.add_system(Stage::FixedUpdate, advance_clips)
            .add_system(Stage::Update, pose_for_render);
    }
}

fn advance_clips(world: &mut World) {
    let Some(dt) = world.get_resource::<Time>().map(|time| time.fixed_dt) else {
        return;
    };
    let assets = AnimationClip::assets(world);
    // An animator with layers also steps when it plays nothing, so the layer weights and the
    // end of a fade out reach the poses.
    let active: Vec<_> = world
        .query::<Animator>()
        .into_iter()
        .filter(|(_, animator)| animator.is_playing() || !animator.layers().is_empty())
        .map(|(entity, _)| entity)
        .collect();
    let length = |playing: &PlayingClip| assets.get(playing.clip).map(|clip| clip.length);
    let mut spans = Vec::new();
    for &entity in &active {
        if let Some(animator) = world.get_component_mut::<Animator>(entity) {
            let parts = std::iter::once(None).chain((0..).map(Some));
            for (part, playback) in parts.zip(animator.playbacks_mut()) {
                if let Some(span) = advance_playback(playback, dt, length) {
                    spans.push((entity, part, span));
                }
            }
        }
    }
    marker_pass(world, spans, |playing| {
        Some((
            assets.get(playing.clip)?.clone(),
            assets.version(playing.clip)?,
        ))
    });
    update_poses(world, None);
    for entity in active {
        if let Some(animator) = world.get_component_mut::<Animator>(entity) {
            animator.end_fixed_step();
        }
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
    update_poses(world, Some(fraction));
}
