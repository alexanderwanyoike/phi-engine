//! The free bones of the test model follow the particles of its cloth.

mod support;

use glam::Affine3A;
use phi_core::{App, Quat, Stage, Time, Transform3D, Vec3, World};
use phi_physics::PhysicsSettings;
use phi_scene::{
    render_local_transform_3d, world_transform_3d, ClothBody, ClothPin, InterpolatedPose3D,
    RenderPose3D,
};
use serde_json::json;

use support::cloth_app::{app, app_of, body, free_bones, named, DT};

const WALK_STEPS: u32 = 45;

/// The steps for the tails of the turned model to fall and hang.
const HANG_STEPS: u32 = 300;

/// The world transform and the particle of each free bone after the tails hang, with the model at
/// the scale `scale` and turned 90 degrees around X. The tails start out level, so the bones must
/// turn to hang. The gravity has the same scale, so that the tails swing at the same rate. The walk
/// keeps the cloth awake, because the sleep speed of Rapier does not change with the scale.
fn hang_at(scale: [f32; 3]) -> Vec<(Affine3A, Vec3)> {
    let mut node = body();
    let turn = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2).to_array();
    node["transform3d"] = json!({ "position": [0, 0, 0], "rotation": turn, "scale": scale });
    let mut app = app_of(node, "walk", |_| {}, |_| {});
    app.world
        .get_resource_mut::<PhysicsSettings>()
        .unwrap()
        .gravity *= scale[1];
    app.step_frames(HANG_STEPS, DT);
    free_bones(&app.world)
        .into_iter()
        .map(|(bone, particle)| (world_transform_3d(&app.world, bone).unwrap().0, particle))
        .collect()
}

#[test]
fn a_mirrored_and_a_scaled_model_hang_in_the_same_shape_with_correct_rotations() {
    let plain = hang_at([1.0; 3]);
    for scale in [[-1.0, 1.0, 1.0], [0.01; 3], [2.0; 3]] {
        let size = scale[1];
        let mirror = Affine3A::from_scale(Vec3::from(scale));
        for ((bone, particle), (plain_bone, _)) in hang_at(scale).iter().zip(&plain) {
            let place = Vec3::from(bone.translation);
            assert!(
                place.distance(*particle) < 1.0e-4 * size,
                "{scale:?}: the bone at {place} and its particle at {particle}"
            );
            let expected = mirror * *plain_bone;
            assert!(
                place.distance(Vec3::from(expected.translation)) < 1.0e-4 * size,
                "{scale:?}: {place} and {}",
                expected.translation
            );
            for axis in 0..3 {
                let (axis, expected) = (bone.matrix3.col(axis), expected.matrix3.col(axis));
                assert!(
                    (axis - expected).length() < 1.0e-3 * size,
                    "{scale:?}: {axis} and {expected}"
                );
            }
        }
    }
}

/// The local poses of the bone `TailA_13_1` after the bones pass of each fixed step.
#[derive(Default)]
struct Poses(Vec<Transform3D>);

#[test]
fn at_a_fraction_of_a_half_a_free_bone_is_halfway_and_a_pinned_bone_is_at_its_clip() {
    let mut app = app("walk", |app: &mut App| {
        let record = |world: &mut World| {
            let bone = named(world, "TailA_13_1");
            let pose = world.get_component::<Transform3D>(bone).copied();
            world.resource_or_default::<Poses>().0.extend(pose);
        };
        app.add_system(Stage::FixedPostUpdate, record);
    });
    // The middle of a sway, where the neck moves fastest.
    app.step_frames(30, DT);
    // The frame of half a step runs no fixed step.
    app.world.get_resource_mut::<Time>().unwrap().accumulator = 0.0;
    app.step_frames(1, DT * 0.5);
    let fraction = app.world.get_resource::<Time>().unwrap().fixed_fraction();
    assert!((fraction - 0.5).abs() < 1.0e-3, "{fraction}");

    let bone = named(&app.world, "TailA_13_1");
    let [.., before, after] = app.world.get_resource::<Poses>().unwrap().0[..] else {
        panic!("the probe ran in each step");
    };
    assert!(
        before.position.distance(after.position) > 1.0e-5,
        "the bone moves"
    );
    let history = app.world.get_component::<InterpolatedPose3D>(bone).unwrap();
    assert_eq!(
        (history.previous_position, history.current_position),
        (before.position, after.position)
    );
    let drawn = render_local_transform_3d(&app.world, bone).unwrap();
    let halfway = before.position.lerp(after.position, fraction);
    assert!(drawn.position.distance(halfway) < 1.0e-6, "{drawn:?}");

    let pinned = named(&app.world, "TailA_1_1");
    let clip = app.world.get_component::<RenderPose3D>(pinned).unwrap().0;
    assert_eq!(render_local_transform_3d(&app.world, pinned), Some(clip));
}

#[test]
fn a_piece_that_the_physics_stops_gives_no_bone_that_is_not_finite() {
    let mut app = app("walk", |app: &mut App| {
        let mut step = 0;
        let poison = move |world: &mut World| {
            step += 1;
            if step == WALK_STEPS {
                let body = world.get_component_mut::<ClothBody>(named(world, "Body"));
                body.unwrap().pieces[0].pins[0] = ClothPin::Target(Vec3::NAN);
            }
        };
        app.add_system(Stage::FixedUpdate, poison);
    });
    app.step_frames(WALK_STEPS + 5, DT);
    // Only the first piece stops, and its free bones come first.
    let locals = |world: &World| -> Vec<Transform3D> {
        let bones = free_bones(world);
        let half = bones.len() / 2;
        bones[..half]
            .iter()
            .map(|&(bone, _)| *world.get_component::<Transform3D>(bone).unwrap())
            .collect()
    };
    let stopped = locals(&app.world);
    app.step_frames(30, DT);
    // The bones keep the last good pose of the cloth.
    assert_eq!(locals(&app.world), stopped);
    for (bone, _) in free_bones(&app.world) {
        let local = app.world.get_component::<Transform3D>(bone).unwrap();
        assert!(local.position.is_finite() && local.rotation.is_finite());
        let history = app.world.get_component::<InterpolatedPose3D>(bone).unwrap();
        assert!(history.current_position.is_finite() && history.current_rotation.is_finite());
    }
}
