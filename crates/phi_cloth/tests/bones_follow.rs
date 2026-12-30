//! The free bones of the test model follow the particles of its cloth.

mod support;

use glam::Affine3A;
use phi_core::{App, Stage, Time, Transform3D, Vec3, World};
use phi_scene::{
    render_local_transform_3d, world_transform_3d, ClothBody, ClothPin, InterpolatedPose3D,
    RenderPose3D,
};
use serde_json::json;

use support::cloth_app::{app, app_of, body, free_bones, named, DT};
use support::cloth_character::TAIL_COLUMNS;

const WALK_STEPS: u32 = 45;

/// The world transform and the particle of each free bone after the walk, with the model at the
/// scale `scale`.
fn walk_at(scale: [f32; 3]) -> Vec<(Affine3A, Vec3)> {
    let mut node = body();
    node["transform3d"] =
        json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": scale });
    let mut app = app_of(node, "walk", |_| {}, |_| {});
    app.step_frames(WALK_STEPS, DT);
    free_bones(&app.world)
        .into_iter()
        .map(|(bone, particle)| (world_transform_3d(&app.world, bone).unwrap().0, particle))
        .collect()
}

#[test]
fn a_mirrored_and_a_scaled_model_hang_in_the_same_shape_with_correct_rotations() {
    let plain = walk_at([1.0; 3]);
    for scale in [[-1.0, 1.0, 1.0], [0.01; 3], [2.0; 3]] {
        let size = scale[1];
        let mirror = Affine3A::from_scale(Vec3::from(scale));
        for ((bone, particle), (plain_bone, _)) in walk_at(scale).iter().zip(&plain) {
            let place = Vec3::from(bone.translation);
            assert!(
                place.distance(*particle) < 1.0e-4 * size,
                "{scale:?}: the bone at {place} and its particle at {particle}"
            );
            let expected = mirror * *plain_bone;
            assert!(
                place.distance(Vec3::from(expected.translation)) < 1.0e-3 * size,
                "{scale:?}: {place} and {}",
                expected.translation
            );
            for axis in 0..3 {
                let (axis, expected) = (bone.matrix3.col(axis), expected.matrix3.col(axis));
                assert!(
                    (axis - expected).length() < 1.0e-2 * size,
                    "{scale:?}: {axis} and {expected}"
                );
            }
        }
    }
}

#[test]
fn at_a_fraction_of_a_half_a_free_bone_is_halfway_and_a_pinned_bone_is_at_its_clip() {
    let mut app = app("walk", |_| {});
    app.step_frames(WALK_STEPS - 1, DT);
    let (bone, _) = free_bones(&app.world)[TAIL_COLUMNS * 10 + 1];
    let before = *app.world.get_component::<Transform3D>(bone).unwrap();
    app.step_frames(1, DT);
    let after = *app.world.get_component::<Transform3D>(bone).unwrap();
    assert!(
        before.position.distance(after.position) > 1.0e-5,
        "the bone moves"
    );
    app.step_frames(1, DT * 0.5);
    let fraction = app.world.get_resource::<Time>().unwrap().fixed_fraction();
    assert!((fraction - 0.5).abs() < 1.0e-3, "{fraction}");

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
    app.step_frames(WALK_STEPS + 30, DT);
    for (bone, particle) in free_bones(&app.world) {
        let local = app.world.get_component::<Transform3D>(bone).unwrap();
        assert!(local.position.is_finite() && local.rotation.is_finite());
        let history = app.world.get_component::<InterpolatedPose3D>(bone).unwrap();
        assert!(history.current_position.is_finite() && history.current_rotation.is_finite());
        // The bones keep the last good pose of the cloth.
        let place = Vec3::from(world_transform_3d(&app.world, bone).unwrap().0.translation);
        assert!(place.distance(particle) < 1.0e-4, "{place} {particle}");
    }
}
