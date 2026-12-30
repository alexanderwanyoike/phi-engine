//! The cloth of a character goes with it in a teleport, with its shape and no speed.

mod support;

use phi_core::{App, Quat, Stage, Transform3D, Vec3, World};
use phi_ragdoll::RagdollPlugin;
use phi_scene::{apply_scene_command, world_transform_3d, ClothBody, SceneCommand};
use serde_json::{json, Value};

use support::cloth_app::{app_of, body, bone_places, free_bones, named, particles, DT};

const TORSO_RADIUS: f32 = 0.13;
const TORSO_HALF_HEIGHT: f32 = 0.2;
/// The deepest that a particle centre can go into the torso, about half of the particle radius.
const MAX_DEPTH: f32 = 0.006;
const HERO_AT: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// The model below a character `Hero`, with the torso as a part if `parts`.
fn hero(parts: bool) -> Value {
    let mut node = body();
    node["transform3d"] =
        json!({ "position": [0, -1, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] });
    if parts {
        let rig = &mut node["physics_rig"];
        rig["layers"] = json!(["parts"]);
        rig["mask"] = json!(["world", "cloth"]);
        let height = 2.0 * (TORSO_HALF_HEIGHT + TORSO_RADIUS);
        let shape = json!({ "capsule": { "radius": TORSO_RADIUS, "height": height } });
        rig["parts"] = json!([{ "bone": "Torso", "shape": shape, "mass": 8 }]);
        for piece in rig["cloth"].as_array_mut().unwrap() {
            piece["layers"] = json!(["cloth"]);
            piece["mask"] = json!(["parts", "cloth"]);
        }
    }
    json!({
        "name": "Hero",
        "transform3d": { "position": HERO_AT.to_array(), "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "character_body": {},
        "collider3d": { "shape": { "capsule": { "radius": 0.3, "height": 2 } }, "layers": ["world"] },
        "children": [node]
    })
}

fn hero_app(parts: bool, after: impl FnOnce(&mut App)) -> App {
    app_of(
        hero(parts),
        "idle",
        |app| {
            app.add_plugin(RagdollPlugin);
        },
        after,
    )
}

/// Moves `Hero` by `by` and turns it by `turn` around Y, as a teleport.
fn teleport(world: &mut World, by: Vec3, turn: f32) {
    let hero = named(world, "Hero");
    let mut transform = *world.get_component::<Transform3D>(hero).unwrap();
    transform.position += by;
    transform.rotation = Quat::from_rotation_y(turn) * transform.rotation;
    world.insert_component(hero, transform);
    let command = json!({ "type": "reset_physics_interpolation", "id": hero.to_u64() });
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

fn walk(world: &mut World, by: Vec3) {
    let hero = named(world, "Hero");
    let mut transform = *world.get_component::<Transform3D>(hero).unwrap();
    transform.position += by;
    world.insert_component(hero, transform);
}

fn largest_move(first: &[Vec<Vec3>], second: &[Vec<Vec3>]) -> f32 {
    first
        .iter()
        .flatten()
        .zip(second.iter().flatten())
        .map(|(a, b)| a.distance(*b))
        .fold(0.0, f32::max)
}

/// The largest distance of a bone of the cloth from its anchor.
fn farthest_bone(world: &World) -> f32 {
    let model = named(world, "Body");
    let anchor = world.get_component::<ClothBody>(model).unwrap().pieces[0].anchor;
    let anchor = Vec3::from(world_transform_3d(world, anchor).unwrap().0.translation);
    bone_places(world, model)
        .iter()
        .flatten()
        .map(|place| place.distance(anchor))
        .fold(0.0, f32::max)
}

fn assert_moves_with_no_speed(mut app: App, case: &str) {
    app.step_frames(60, DT);
    let rest = farthest_bone(&app.world);
    teleport(&mut app.world, Vec3::new(100.0, 0.0, 0.0), 0.0);
    app.step_frames(1, DT);
    let after = particles(&app.world);
    app.step_frames(1, DT);
    let speed = largest_move(&after, &particles(&app.world)) / DT;
    assert!(speed < 1.0, "{case}: a particle moves at {speed}");
    let farthest = farthest_bone(&app.world);
    assert!(
        farthest < rest * 1.25,
        "{case}: a bone is {farthest} from the anchor"
    );
}

#[test]
fn a_move_of_100_m_of_a_character_with_parts_or_with_none_gives_the_cloth_no_speed() {
    assert_moves_with_no_speed(hero_app(true, |_| {}), "with parts");
    assert_moves_with_no_speed(hero_app(false, |_| {}), "with no parts");
}

/// The step in which a system after the physics step, as `onTriggerEnter`, moves the character.
#[derive(Default)]
struct Steps(u32);

const TRIGGER_STEP: u32 = 60;

#[test]
fn a_teleport_after_the_physics_step_as_in_on_trigger_enter_gives_the_cloth_no_speed() {
    let mut app = hero_app(true, |app| {
        app.add_system(Stage::FixedPostUpdate, |world: &mut World| {
            let steps = world.resource_or_default::<Steps>().0 + 1;
            world.insert_resource(Steps(steps));
            if steps == TRIGGER_STEP {
                teleport(world, Vec3::new(100.0, 0.0, 0.0), 0.0);
            }
        });
    });
    app.step_frames(TRIGGER_STEP, DT);
    let rest = farthest_bone(&app.world);
    app.step_frames(1, DT);
    let after = particles(&app.world);
    app.step_frames(1, DT);
    let speed = largest_move(&after, &particles(&app.world)) / DT;
    assert!(speed < 1.0, "a particle moves at {speed}");
    let farthest = farthest_bone(&app.world);
    assert!(
        farthest < rest * 1.25,
        "a bone is {farthest} from the anchor"
    );
}

/// The local pose of each free bone.
fn local_poses(world: &World) -> Vec<Vec3> {
    free_bones(world)
        .into_iter()
        .map(|(bone, _)| world.get_component::<Transform3D>(bone).unwrap().position)
        .collect()
}

/// The deepest particle centre in the torso capsule, below 0 outside.
fn depth_in_torso(world: &World) -> f32 {
    let torso = world_transform_3d(world, named(world, "Torso")).unwrap().0;
    particles(world)
        .iter()
        .flatten()
        .map(|&place| {
            let local = torso.inverse().transform_point3(place);
            let along = local.y.clamp(-TORSO_HALF_HEIGHT, TORSO_HALF_HEIGHT);
            TORSO_RADIUS - local.distance(Vec3::Y * along)
        })
        .fold(f32::MIN, f32::max)
}

#[test]
fn tails_that_lie_on_the_torso_keep_their_shape_and_their_local_poses_in_a_teleport_and_a_turn() {
    let mut app = hero_app(true, |_| {});
    app.step_frames(60, DT);
    // The tails hang at -Z, so a walk to -Z presses them on the torso.
    for _ in 0..30 {
        walk(&mut app.world, Vec3::new(0.0, 0.0, -1.5 * DT));
        app.step_frames(1, DT);
    }
    let walking = local_poses(&app.world);
    walk(&mut app.world, Vec3::new(0.0, 0.0, -1.5 * DT));
    app.step_frames(1, DT);
    let step_change = largest_move(&[walking], &[local_poses(&app.world)]);
    let before = local_poses(&app.world);
    teleport(
        &mut app.world,
        Vec3::new(50.0, 0.0, 0.0),
        std::f32::consts::PI,
    );
    app.step_frames(1, DT);
    let jump = largest_move(&[before], &[local_poses(&app.world)]);
    assert!(
        jump < 2.0 * step_change + 1.0e-3,
        "the local poses change by {jump} in the teleport and by {step_change} in a step"
    );
    for _ in 0..30 {
        app.step_frames(1, DT);
        let depth = depth_in_torso(&app.world);
        assert!(depth < MAX_DEPTH, "a particle is {depth} in the torso");
    }
}

#[test]
fn cloth_that_sleeps_is_at_the_new_place_in_the_step_of_the_teleport() {
    let mut app = hero_app(false, |_| {});
    app.step_frames(240, DT);
    let still = particles(&app.world);
    app.step_frames(1, DT);
    assert_eq!(particles(&app.world), still, "the cloth sleeps");
    let model = named(&app.world, "Body");
    let local = |world: &World| -> Vec<Vec3> {
        let anchor = world.get_component::<ClothBody>(model).unwrap().pieces[0].anchor;
        let anchor = world_transform_3d(world, anchor).unwrap().0.inverse();
        particles(world)
            .iter()
            .flatten()
            .map(|&place| anchor.transform_point3(place))
            .collect()
    };
    let before = local(&app.world);
    teleport(
        &mut app.world,
        Vec3::new(50.0, 0.0, 0.0),
        std::f32::consts::PI,
    );
    app.step_frames(1, DT);
    let gap = largest_move(&[before], &[local(&app.world)]);
    assert!(
        gap < 1.0e-3,
        "the cloth is {gap} from its place on the model"
    );
}

fn ragdoll(world: &mut World, command: Value) {
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(world, command).unwrap();
}

fn assert_no_speed_after(mut app: App, case: &str) {
    app.step_frames(1, DT);
    let after = particles(&app.world);
    app.step_frames(1, DT);
    let speed = largest_move(&after, &particles(&app.world)) / DT;
    assert!(speed < 1.0, "{case}: a particle moves at {speed}");
}

#[test]
fn a_ragdoll_that_starts_or_stops_in_the_phase_of_a_teleport_takes_its_cloth_along() {
    let mut app = hero_app(true, |_| {});
    let id = named(&app.world, "Body").to_u64();
    app.step_frames(60, DT);
    ragdoll(&mut app.world, json!({ "type": "start_ragdoll", "id": id }));
    teleport(&mut app.world, Vec3::new(100.0, 0.0, 0.0), 0.0);
    assert_no_speed_after(app, "a start");

    let mut app = hero_app(true, |_| {});
    let id = named(&app.world, "Body").to_u64();
    app.step_frames(60, DT);
    ragdoll(&mut app.world, json!({ "type": "start_ragdoll", "id": id }));
    // The torso falls with no floor, so a longer ragdoll gives the cloth the speed of the fall.
    app.step_frames(2, DT);
    // A blend starts at the place of the torso before the teleport, so this stop has none.
    ragdoll(
        &mut app.world,
        json!({ "type": "stop_ragdoll", "id": id, "blend": 0.0 }),
    );
    teleport(&mut app.world, Vec3::new(100.0, 0.0, 0.0), 0.0);
    assert_no_speed_after(app, "a stop");
}
