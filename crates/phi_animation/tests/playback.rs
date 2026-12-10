#[path = "support/fixture.rs"]
mod support;

use phi_animation::write_poses;
use phi_asset::{AssetPath, AssetServer};
use phi_core::{PauseReason, Stage, Time, Vec3};
use phi_scene::{render_world_transform_3d, PhysicsInterpolationEnabled, PlayAnimationArgs};
use support::{
    assert_position, external_args, model_glb, Fixture, AMBIGUOUS, BAD, MODEL, MOVES, UNREADY,
};

#[test]
fn play_sets_speed_loop_and_time_and_zero_speed_holds_the_pose() {
    let mut fixture = Fixture::new();
    assert!(fixture.state().clip.is_none());
    let args = PlayAnimationArgs {
        speed: 0.0,
        looped: true,
        time: Some(0.25),
        ..fixture.args("Move")
    };
    let state = fixture.play(args).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Move"));
    assert_eq!(state.from.as_deref(), Some(MODEL));
    assert_eq!(state.time, 0.25);
    assert_eq!(state.length, 1.0);
    assert!(state.looped);
    assert!(!state.finished);
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(0.5, 1.0, 0.0));
    fixture.app.step_frames(30, 1.0 / 60.0);
    assert_eq!(fixture.state().time, 0.25);
    assert_position(fixture.pose().position, Vec3::new(0.5, 1.0, 0.0));
}

#[test]
fn repeated_play_of_the_same_clip_keeps_its_time_and_can_seek() {
    let mut fixture = Fixture::new();
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.step_frames(15, 1.0 / 60.0);
    let time = fixture.state().time;
    assert!((time - 0.25).abs() < 0.00001);
    let state = fixture
        .play(PlayAnimationArgs {
            speed: 2.0,
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    assert_eq!(state.time, time);
    assert_eq!(state.speed, 2.0);
    fixture.app.step_frames(15, 1.0 / 60.0);
    assert!((fixture.state().time - 0.75).abs() < 0.00001);
    let state = fixture
        .play(PlayAnimationArgs {
            time: Some(0.5),
            ..fixture.args("Move")
        })
        .unwrap();
    assert_eq!(state.time, 0.5);
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(1.0, 1.0, 0.0));
}

#[test]
fn loops_wrap_and_nonlooped_clips_hold_the_end() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.9),
            speed: 2.0,
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(6, 1.0 / 60.0);
    assert!((fixture.state().time - 0.1).abs() < 0.00001);
    assert!(!fixture.state().finished);
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.9),
            speed: 2.0,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(30, 1.0 / 60.0);
    assert_eq!(fixture.state().time, 1.0);
    assert!(fixture.state().finished);
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));
}

#[test]
fn a_clip_that_does_not_move_a_bone_returns_it_to_rest() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.8),
            ..fixture.args("Move")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(1.6, 1.0, 0.0));
    fixture.play(fixture.args("Still")).unwrap();
    fixture.app.tick(1.0 / 60.0);
    assert_eq!(fixture.pose().position, Vec3::Y);
}

#[test]
fn the_render_pose_lags_by_the_remaining_fraction_of_a_fixed_step() {
    let mut fixture = Fixture::new();
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.tick(1.0 / 60.0);
    fixture.app.tick(1.0 / 120.0);
    let simulated = fixture.pose().position;
    let shown = render_world_transform_3d(&fixture.app.world, fixture.tip)
        .unwrap()
        .0
        .translation
        .into();
    assert_position(simulated, Vec3::new(2.0 / 60.0, 1.0, 0.0));
    assert_position(shown, Vec3::new(1.0 / 60.0, 1.0, 0.0));
    fixture
        .app
        .world
        .insert_resource(PhysicsInterpolationEnabled(false));
    assert_position(
        render_world_transform_3d(&fixture.app.world, fixture.tip)
            .unwrap()
            .0
            .translation
            .into(),
        simulated,
    );
}

fn recorded_steps(frame_time: f32) -> Vec<[u32; 4]> {
    use std::{cell::RefCell, rc::Rc};
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    let records = Rc::new(RefCell::new(Vec::new()));
    let output = records.clone();
    let root = fixture.root;
    let tip = fixture.tip;
    fixture
        .app
        .add_system(Stage::FixedPostUpdate, move |world| {
            let time = phi_scene::animator_state(world, root.to_u64())
                .unwrap()
                .time;
            let p = world
                .get_component::<phi_core::Transform3D>(tip)
                .unwrap()
                .position;
            output
                .borrow_mut()
                .push([time.to_bits(), p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]);
        });
    for _ in 0..600 {
        fixture.app.tick(frame_time);
        if records.borrow().len() >= 90 {
            break;
        }
    }
    let records = records.borrow();
    assert!(records.len() >= 90);
    records[..90].to_vec()
}

#[test]
fn simulation_pose_bits_are_independent_of_render_frame_rate() {
    let fast = recorded_steps(1.0 / 144.0);
    assert_eq!(fast, recorded_steps(1.0 / 60.0));
    assert_eq!(fast, recorded_steps(1.0 / 30.0));
}

#[test]
fn pause_and_loading_hold_preserve_the_clock_and_shown_pose() {
    let mut fixture = Fixture::new();
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.tick(1.0 / 60.0);
    fixture.app.tick(1.0 / 120.0);
    let before = fixture.state();
    let shown = render_world_transform_3d(&fixture.app.world, fixture.tip).unwrap();
    fixture.app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Game);
    fixture.app.step_frames(20, 1.0 / 60.0);
    assert_eq!(fixture.state(), before);
    assert_eq!(
        render_world_transform_3d(&fixture.app.world, fixture.tip).unwrap(),
        shown
    );
    let time = fixture.app.world.get_resource_mut::<Time>().unwrap();
    time.resume();
    time.set_loading(true);
    fixture.app.step_frames(20, 1.0 / 60.0);
    assert_eq!(fixture.state(), before);
    assert_eq!(
        render_world_transform_3d(&fixture.app.world, fixture.tip).unwrap(),
        shown
    );
    fixture
        .app
        .world
        .get_resource_mut::<Time>()
        .unwrap()
        .set_loading(false);
    fixture.app.tick(1.0 / 60.0);
    assert!(fixture.state().time > before.time);
}

#[test]
fn an_external_clip_binds_by_path_and_warns_only_on_first_play() {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};
    struct Log(Arc<Mutex<Vec<u8>>>);
    impl Write for Log {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(data)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut fixture = Fixture::new();
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        fixture
            .play(PlayAnimationArgs {
                time: Some(0.5),
                ..external_args(&fixture, MOVES)
            })
            .unwrap();
        fixture.play(external_args(&fixture, MOVES)).unwrap();
        fixture.play(fixture.args("Still")).unwrap();
        fixture
            .play(PlayAnimationArgs {
                time: Some(0.5),
                ..external_args(&fixture, MOVES)
            })
            .unwrap();
    });
    assert_eq!(fixture.state().from.as_deref(), Some(MOVES));
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(0.0, 2.0, 0.0));
    let log = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    assert_eq!(log.matches("unmatched").count(), 1, "{log}");
    assert!(log.contains("Missing"), "{log}");
}

#[test]
fn invalid_plays_do_not_replace_the_existing_clock() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.4),
            ..fixture.args("Move")
        })
        .unwrap();
    let before = fixture.state();
    for (args, message) in [
        (external_args(&fixture, BAD), "no track"),
        (external_args(&fixture, UNREADY), "preload"),
        (fixture.args("Unknown"), "no clip"),
        (
            PlayAnimationArgs {
                speed: -1.0,
                ..fixture.args("Move")
            },
            "speed",
        ),
        (
            PlayAnimationArgs {
                speed: f32::NAN,
                ..fixture.args("Move")
            },
            "speed",
        ),
        (
            PlayAnimationArgs {
                time: Some(2.0),
                ..fixture.args("Move")
            },
            "time",
        ),
    ] {
        let error = fixture.play(args).unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
        assert_eq!(fixture.state(), before);
    }
    let root = support::spawn(&mut fixture.app.world, AMBIGUOUS);
    let args = PlayAnimationArgs {
        id: root.to_u64(),
        ..external_args(&fixture, MOVES)
    };
    let error = fixture.play(args).unwrap_err().to_string();
    assert!(
        error.contains("ambiguous") && error.contains("Armature/Root/Tip"),
        "{error}"
    );
}

#[test]
fn a_reloaded_clip_keeps_its_time_limited_to_the_new_length() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.8),
            speed: 0.0,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.reader.insert(MODEL, model_glb(0.5)).unwrap();
    let path = AssetPath::new(MODEL).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    fixture.app.tick(1.0 / 60.0);
    let state = fixture.state();
    assert_eq!(state.length, 0.5);
    assert_eq!(state.time, 0.5);
    assert!(state.finished);
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));
}

#[test]
fn changing_the_loop_flag_discards_the_previous_wrap_interpolation() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.99),
            looped: true,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.tick(1.0 / 60.0);
    fixture.app.tick(1.0 / 120.0);
    assert!(fixture.state().time < 0.02);
    let simulated = fixture.pose().position;
    // The old sample still lies before the wrap.
    let shown = render_world_transform_3d(&fixture.app.world, fixture.tip)
        .unwrap()
        .0
        .translation;
    assert!(shown.x > 1.9);
    fixture.play(fixture.args("Move")).unwrap();
    fixture.app.tick(0.0);
    assert_position(
        render_world_transform_3d(&fixture.app.world, fixture.tip)
            .unwrap()
            .0
            .translation
            .into(),
        simulated,
    );
}

#[test]
fn playing_a_renamed_clip_after_reload_starts_the_new_name() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.6),
            ..fixture.args("Move")
        })
        .unwrap();
    fixture
        .reader
        .insert(MODEL, support::model_glb_named(1.0, "Walk"))
        .unwrap();
    let path = AssetPath::new(MODEL).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    let state = fixture.play(fixture.args("Walk")).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Walk"));
    assert_eq!(state.time, 0.0);
    write_poses(&mut fixture.app.world).unwrap();
    assert_eq!(fixture.pose().position, Vec3::Y);
}

#[test]
fn replay_validates_the_binding_after_the_clip_tracks_reload() {
    let mut fixture = Fixture::new();
    fixture.play(external_args(&fixture, MOVES)).unwrap();
    fixture.app.tick(1.0 / 60.0);
    let before = fixture.state();
    fixture
        .reader
        .insert(MOVES, support::external_glb(true))
        .unwrap();
    let path = AssetPath::new(MOVES).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    let error = fixture
        .play(external_args(&fixture, MOVES))
        .unwrap_err()
        .to_string();
    assert!(error.contains("no track"), "{error}");
    assert_eq!(fixture.state(), before);
}

#[path = "crossfade/cases.rs"]
mod crossfade;

#[test]
fn a_mount_tracks_the_simulation_and_render_poses_of_the_bone() {
    use phi_core::Name;
    use phi_scene::{load_scene_into_world, world_transform_3d, GlobalTransform3D, SceneDocument};
    use serde_json::json;

    let mut fixture = Fixture::new();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 17,
        "entities": [
            {"model": MODEL, "name": "Model"},
            {
                "name": "Mount",
                "bone_attachment": {"model": "Model", "bone": "Tip"},
                "transform3d": {"position": [0.25, 0.5, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
            }
        ]
    })).unwrap();
    let entities = load_scene_into_world(&mut fixture.app.world, &scene).unwrap();
    let named = |name: &str| {
        *entities
            .iter()
            .find(|&&entity| {
                fixture
                    .app
                    .world
                    .get_component::<Name>(entity)
                    .is_some_and(|n| n.0 == name)
            })
            .unwrap()
    };
    fixture.root = named("Model");
    fixture.tip = named("Tip");
    let mount = named("Mount");
    let offset = Vec3::new(0.25, 0.5, 0.0);

    fixture.play(fixture.args("Move")).unwrap();
    let mut saw_interpolation = false;
    for _ in 0..20 {
        fixture.app.tick(1.0 / 120.0);
        let world = &fixture.app.world;
        let simulation = world_transform_3d(world, fixture.tip).unwrap().0;
        let shown = render_world_transform_3d(world, fixture.tip).unwrap().0;
        assert_position(
            world_transform_3d(world, mount)
                .unwrap()
                .0
                .translation
                .into(),
            simulation.transform_point3(offset),
        );
        assert_position(
            render_world_transform_3d(world, mount)
                .unwrap()
                .0
                .translation
                .into(),
            shown.transform_point3(offset),
        );
        assert_position(
            world
                .get_component::<GlobalTransform3D>(mount)
                .unwrap()
                .0
                .translation
                .into(),
            shown.transform_point3(offset),
        );
        saw_interpolation |= simulation.translation != shown.translation;
    }
    assert!(saw_interpolation);

    fixture
        .play(PlayAnimationArgs {
            speed: 0.0,
            time: Some(0.5),
            ..fixture.args("Turn")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
    let world = &fixture.app.world;
    let bone = world_transform_3d(world, fixture.tip).unwrap().0;
    let mounted = render_world_transform_3d(world, mount).unwrap().0;
    assert_position(mounted.translation.into(), bone.transform_point3(offset));
    assert!((bone.matrix3.x_axis.length() - 3.0).abs() < 0.00001);
}

#[test]
fn play_of_the_same_finished_clip_starts_it_again() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.9),
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.app.step_frames(12, 1.0 / 60.0);
    assert!(fixture.state().finished);
    let state = fixture.play(fixture.args("Move")).unwrap();
    assert_eq!(state.time, 0.0);
    assert!(!state.finished);
    fixture.app.tick(1.0 / 60.0);
    assert!((fixture.state().time - 1.0 / 60.0).abs() < 1e-6);
    assert_position(fixture.pose().position, Vec3::new(2.0 / 60.0, 1.0, 0.0));
}
