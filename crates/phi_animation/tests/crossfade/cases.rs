use phi_animation::write_poses;
use phi_core::{PauseReason, Quat, Time, Vec3};
use phi_scene::{
    render_world_transform_3d, Animator, PhysicsInterpolationEnabled, PlayAnimationArgs,
};

use super::support::{assert_position, Fixture};

fn hold_move(fixture: &mut Fixture) {
    fixture
        .play(PlayAnimationArgs {
            time: Some(1.0),
            speed: 0.0,
            ..fixture.args("Move")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
}

fn animator(fixture: &Fixture) -> &Animator {
    fixture
        .app
        .world
        .get_component::<Animator>(fixture.root)
        .unwrap()
}

fn shown_position(fixture: &Fixture) -> Vec3 {
    render_world_transform_3d(&fixture.app.world, fixture.tip)
        .unwrap()
        .0
        .translation
        .into()
}

#[test]
fn two_clip_weights_follow_the_hand_values_over_a_point_two_second_fade() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            speed: 0.0,
            ..fixture.args("Still")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));
    for step in 1..=12 {
        fixture.app.tick(1.0 / 60.0);
        let old_weight = 1.0 - step as f32 / 12.0;
        assert_position(
            fixture.pose().position,
            Vec3::new(2.0 * old_weight, 1.0, 0.0),
        );
    }
    assert_position(fixture.pose().position, Vec3::Y);
    assert!(animator(&fixture).base.fading().is_empty());
}

#[test]
fn the_outgoing_clip_keeps_its_own_speed_and_clock() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.25),
            speed: 2.0,
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            time: Some(0.1),
            speed: 0.0,
            ..fixture.args("Still")
        })
        .unwrap();
    fixture.app.step_frames(3, 1.0 / 60.0);
    let fade = &animator(&fixture).base.fading()[0];
    let playing = fade.playing.as_ref().unwrap();
    assert_eq!(playing.speed, 2.0);
    assert!(playing.looped);
    assert!((playing.time - 0.35).abs() < 0.00001);
    assert!((fade.weight() - 0.75).abs() < 0.00001);
    assert_eq!(fixture.state().time, 0.1);
    assert_position(fixture.pose().position, Vec3::new(0.525, 1.0, 0.0));
}

#[test]
fn repeated_play_keeps_the_main_clock_and_outgoing_layers() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            ..fixture.args("Still")
        })
        .unwrap();
    fixture.app.step_frames(3, 1.0 / 60.0);
    let time = fixture.state().time;
    let fading = animator(&fixture).base.fading().to_vec();
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.1,
            speed: 2.0,
            looped: true,
            ..fixture.args("Still")
        })
        .unwrap();
    assert_eq!(fixture.state().time, time);
    assert_eq!(fixture.state().speed, 2.0);
    assert!(fixture.state().looped);
    assert_eq!(animator(&fixture).base.fading(), fading);
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.4),
            speed: 0.0,
            ..fixture.args("Still")
        })
        .unwrap();
    assert_eq!(fixture.state().time, 0.4);
    assert_eq!(animator(&fixture).base.fading(), fading);
}

#[test]
fn translations_scales_and_quaternion_hemispheres_blend_by_weight() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            speed: 0.0,
            ..fixture.args("Turn")
        })
        .unwrap();
    fixture.app.step_frames(6, 1.0 / 60.0);
    let pose = fixture.pose();
    assert_position(pose.position, Vec3::new(1.0, 1.0, 0.0));
    assert_position(pose.scale, Vec3::splat(2.0));
    let expected = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
    assert!(
        pose.rotation.dot(expected).abs() > 0.99999,
        "{:?}",
        pose.rotation
    );
}

#[test]
fn interrupted_crossfades_assign_the_newest_outgoing_layer_first() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            speed: 0.0,
            ..fixture.args("Turn")
        })
        .unwrap();
    fixture.app.step_frames(6, 1.0 / 60.0);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            speed: 0.0,
            ..fixture.args("Still")
        })
        .unwrap();
    let fading = animator(&fixture).base.fading();
    assert_eq!(fading.len(), 2);
    assert_eq!(fading[0].playing.as_ref().unwrap().name, "Move");
    assert_eq!(fading[1].playing.as_ref().unwrap().name, "Turn");
    assert!((fading[0].weight() - 0.5).abs() < 0.00001);
    assert!((fading[1].weight() - 0.5).abs() < 0.00001);
    write_poses(&mut fixture.app.world).unwrap();
    // Turn receives 1/2, Move receives 1/4 and Still receives 1/4.
    assert_position(fixture.pose().position, Vec3::new(0.5, 1.0, 0.0));
    assert_position(fixture.pose().scale, Vec3::splat(2.0));
    fixture.app.step_frames(3, 1.0 / 60.0);
    // Turn receives 1/4, Move receives 3/16 and Still receives 9/16.
    assert_position(fixture.pose().position, Vec3::new(0.375, 1.0, 0.0));
    assert_position(fixture.pose().scale, Vec3::splat(1.5));
    fixture.app.step_frames(3, 1.0 / 60.0);
    assert!(animator(&fixture).base.fading().is_empty());
}

#[test]
fn the_render_weight_lags_even_during_the_last_fixed_step_of_a_fade() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            speed: 0.0,
            ..fixture.args("Still")
        })
        .unwrap();
    fixture.app.step_frames(6, 1.0 / 60.0);
    fixture.app.tick(1.0 / 120.0);
    assert_position(fixture.pose().position, Vec3::new(1.0, 1.0, 0.0));
    assert_position(shown_position(&fixture), Vec3::new(13.0 / 12.0, 1.0, 0.0));
    fixture.app.step_frames(6, 1.0 / 60.0);
    assert!(animator(&fixture).base.fading().is_empty());
    assert_position(fixture.pose().position, Vec3::Y);
    assert_position(shown_position(&fixture), Vec3::new(1.0 / 12.0, 1.0, 0.0));
    fixture
        .app
        .world
        .insert_resource(PhysicsInterpolationEnabled(false));
    assert_position(shown_position(&fixture), Vec3::Y);
    fixture
        .app
        .world
        .insert_resource(PhysicsInterpolationEnabled(true));
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(shown_position(&fixture), Vec3::Y);
}

#[test]
fn playing_a_fading_clip_again_removes_the_old_layer_and_zero_clears_all_layers() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            ..fixture.args("Turn")
        })
        .unwrap();
    fixture.app.step_frames(3, 1.0 / 60.0);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            ..fixture.args("Move")
        })
        .unwrap();
    assert_eq!(fixture.state().time, 0.0);
    assert_eq!(animator(&fixture).base.fading().len(), 1);
    assert_eq!(
        animator(&fixture).base.fading()[0]
            .playing
            .as_ref()
            .unwrap()
            .name,
        "Turn"
    );
    fixture.play(fixture.args("Still")).unwrap();
    assert!(animator(&fixture).base.fading().is_empty());
    assert!(animator(&fixture).base.render_fading().is_empty());
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::Y);
}

#[test]
fn a_pause_holds_the_weights_and_the_shown_pose() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            ..fixture.args("Still")
        })
        .unwrap();
    fixture.app.step_frames(3, 1.0 / 60.0);
    fixture.app.tick(1.0 / 120.0);
    let fading = animator(&fixture).base.fading().to_vec();
    let state = fixture.state();
    let shown = shown_position(&fixture);
    fixture.app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Game);
    fixture.app.step_frames(30, 1.0 / 60.0);
    assert_eq!(animator(&fixture).base.fading(), fading);
    assert_eq!(fixture.state(), state);
    assert_eq!(shown_position(&fixture), shown);
}

#[test]
fn invalid_crossfade_durations_do_not_change_the_playing_clip() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    let before = fixture.state();
    for duration in [-0.1, f32::NAN, f32::INFINITY] {
        let error = fixture
            .play(PlayAnimationArgs {
                crossfade: duration,
                ..fixture.args("Still")
            })
            .unwrap_err()
            .to_string();
        assert!(error.contains("crossfade"), "{error}");
        assert_eq!(fixture.state(), before);
        assert!(animator(&fixture).base.fading().is_empty());
    }
}

#[test]
fn a_crossfade_of_exactly_one_fixed_step_expires_at_that_step() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    let step = 1.0 / 60.0;
    fixture
        .play(PlayAnimationArgs {
            crossfade: step,
            speed: 0.0,
            ..fixture.args("Still")
        })
        .unwrap();
    fixture.app.tick(step);
    assert!(
        animator(&fixture).base.fading().is_empty(),
        "outgoing layer must expire"
    );
    assert_position(fixture.pose().position, Vec3::Y);
    assert_position(shown_position(&fixture), Vec3::new(2.0, 1.0, 0.0));
}

#[test]
fn starting_a_fade_between_fixed_steps_preserves_the_outgoing_clock_lag() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.tick(1.0 / 60.0);
    fixture.app.tick(1.0 / 120.0);
    let before = shown_position(&fixture);
    assert_position(before, Vec3::new(1.0 / 60.0, 1.0, 0.0));
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            ..fixture.args("Still")
        })
        .unwrap();
    fixture.app.tick(0.0);
    assert_position(shown_position(&fixture), before);
}

#[test]
fn replaying_an_ended_clip_fades_from_its_end_pose() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    assert!(fixture.state().finished);

    let state = fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            speed: 0.0,
            ..fixture.args("Move")
        })
        .unwrap();
    assert_eq!(state.time, 0.0);
    let fades = animator(&fixture).base.fading();
    assert_eq!(fades.len(), 1);
    assert_eq!(fades[0].playing.as_ref().unwrap().time, 1.0);
    assert_eq!(fades[0].weight(), 1.0);

    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));
    fixture.app.step_frames(6, 1.0 / 60.0);
    assert_position(fixture.pose().position, Vec3::new(1.0, 1.0, 0.0));
    fixture.app.step_frames(6, 1.0 / 60.0);
    assert_position(fixture.pose().position, Vec3::Y);
    assert!(animator(&fixture).base.fading().is_empty());
}

#[test]
fn replaying_again_before_the_end_pose_fade_finishes_keeps_the_end_pose() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.5,
            speed: 20.0,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(6, 1.0 / 60.0);
    assert!(fixture.state().finished);
    assert!(animator(&fixture).base.fading()[0].weight() > 0.0);
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));

    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.5,
            speed: 0.0,
            ..fixture.args("Move")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));
    assert_eq!(animator(&fixture).base.fading().len(), 1);
    assert_eq!(animator(&fixture).base.fading()[0].weight(), 1.0);
    fixture.app.step_frames(15, 1.0 / 60.0);
    assert_position(fixture.pose().position, Vec3::new(1.0, 1.0, 0.0));
    fixture.app.step_frames(15, 1.0 / 60.0);
    assert_position(fixture.pose().position, Vec3::Y);
}

#[test]
fn a_zero_crossfade_replay_removes_the_previous_end_pose_fade() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.5,
            speed: 20.0,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(6, 1.0 / 60.0);
    assert!(fixture.state().finished);
    assert!(!animator(&fixture).base.fading().is_empty());
    fixture
        .play(PlayAnimationArgs {
            speed: 0.0,
            ..fixture.args("Move")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::Y);
    assert!(animator(&fixture).base.fading().is_empty());
    assert!(animator(&fixture).base.render_fading().is_empty());
}
