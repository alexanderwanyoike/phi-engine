//! A character with a physics rig moves as one with no rig, and the parts of a rig that overlap in
//! the rest pose never touch.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Transform3D, Vec3};
use phi_engine::physics::PhysicsWorld3D;
use phi_engine::LoadedProject;
use phi_scene::{
    apply_scene_command, world_transform_3d, Body, BodyKind, CollisionExceptions, NewRig,
    PlayAnimationArgs, SceneCommand,
};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";
const DT: f32 = 1.0 / 60.0;

fn part(bone: &str, radius: f32, offset: [f32; 3]) -> Value {
    let mut part = json!({
        "bone": bone,
        "shape": { "sphere": { "radius": radius } },
        "offset": offset,
        "mass": 2.0
    });
    if bone != "Hips" {
        part["joint"] = json!({ "kind": "ball", "swing_degrees": 40 });
    }
    part
}

fn free_part(bone: &str, radius: f32) -> Value {
    let mut part = part(bone, radius, [0.0; 3]);
    part.as_object_mut().unwrap().remove("joint");
    part
}

fn rig_of(parts: Vec<Value>) -> Value {
    json!({ "layers": ["parts"], "mask": ["world"], "parts": parts })
}

/// Hips and Chest are in the capsule, Hand is out at the side, and the part on LeftUpLeg is a foot
/// below the capsule that the clip moves to the front.
fn character_rig() -> Value {
    rig_of(vec![
        part("Hips", 0.2, [0.0; 3]),
        part("Chest", 0.2, [0.0; 3]),
        part("Hand", 0.1, [0.0; 3]),
        part("LeftUpLeg", 0.15, [0.0, -0.6, 0.0]),
    ])
}

fn transform(position: [f32; 3]) -> Value {
    json!({ "position": position, "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

fn model(name: &str, position: [f32; 3], rig: Option<Value>) -> Value {
    let mut model = json!({ "name": name, "model": MODEL, "transform3d": transform(position) });
    if let Some(rig) = rig {
        model["physics_rig"] = rig;
    }
    model
}

/// A capsule from 1 below its entity to 1 above it, with the model of `name` from its foot.
fn character(name: &str, position: [f32; 3], speed: [f32; 2], rig: bool, mask: Value) -> Value {
    let rig = rig.then(character_rig);
    json!({
        "name": name,
        "transform3d": transform(position),
        "character_body": {},
        "collider3d": {
            "shape": { "capsule": { "radius": 0.3, "height": 2 } },
            "layers": ["world"],
            "mask": mask
        },
        "scripts": [{ "component": "Walker", "props": { "vx": speed[0], "vz": speed[1] } }],
        "children": [model(&format!("{name}Body"), [0.0, -1.0, 0.0], rig)]
    })
}

fn hero(position: [f32; 3], speed: [f32; 2], rig: bool) -> Value {
    character("Hero", position, speed, rig, Value::Null)
}

fn static_box(name: &str, center: [f32; 3], half_extents: [f32; 3]) -> Value {
    json!({
        "name": name,
        "transform3d": transform(center),
        "body": { "kind": "static" },
        "collider3d": { "shape": { "box": { "half_extents": half_extents } }, "layers": ["world"] }
    })
}

fn floor() -> Value {
    static_box("Floor", [0.0, -0.5, 0.0], [20.0, 0.5, 20.0])
}

/// Steps of 0.2 from z 1, each 0.5 deep. The fourth step goes on to z 6.
fn stairs() -> Vec<Value> {
    (0..4)
        .map(|step| {
            let half_height = 0.1 * (step + 1) as f32;
            let start = 1.0 + 0.5 * step as f32;
            let half_depth = if step == 3 { (6.0 - start) / 2.0 } else { 0.25 };
            let center = [0.0, half_height, start + half_depth];
            static_box(
                &format!("Step{step}"),
                center,
                [2.0, half_height, half_depth],
            )
        })
        .collect()
}

fn lift() -> Value {
    json!({
        "name": "Lift",
        "transform3d": transform([0.0; 3]),
        "body": { "kind": "kinematic" },
        "collider3d": { "shape": { "box": { "half_extents": [3, 0.5, 3] } }, "layers": ["world"] },
        "scripts": [{ "component": "TurningLift", "props": {} }]
    })
}

fn build(entities: Value, gravity: bool) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rig_character/scripts/index.ts");
    let scene = json!({ "version": 24, "entities": entities });
    let reader = MemoryReader::default();
    let (root, bytes) = rig::rig();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    let gravity = if gravity { "" } else { "gravity = [0, 0, 0]\n" };
    LoadedProject::from_sources(
        &format!(
            "[project]\nname = 'Rig character'\n[plugins]\nragdoll = true\n[physics]\n{gravity}\
             layers = ['world', 'parts']\n"
        ),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
}

fn named(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn step(app: &mut App) {
    app.step_frames(1, DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

fn play_walk(app: &mut App, model: &str, time: f32, looped: bool) {
    let id = named(app, model).to_u64();
    let args = json!({ "id": id, "clip": "Walk", "time": time, "loop": looped });
    let args: PlayAnimationArgs = serde_json::from_value(args).unwrap();
    apply_scene_command(&mut app.world, SceneCommand::PlayAnimation(args)).unwrap();
}

fn bits(transform: &Transform3D) -> Vec<u32> {
    let position = transform.position.to_array();
    let rotation = transform.rotation.to_array();
    position
        .iter()
        .chain(&rotation)
        .map(|value| value.to_bits())
        .collect()
}

/// The transform of the character Hero in each step, and the z of the foot part in the world.
fn course(scene: impl Fn(bool) -> Vec<Value>, rig: bool, steps: usize) -> Vec<(Vec<u32>, f32)> {
    let mut app = build(Value::from(scene(rig)), true);
    play_walk(&mut app, "HeroBody", 0.0, true);
    (0..steps)
        .map(|_| {
            step(&mut app);
            let hero = named(&app, "Hero");
            let local = app.world.get_component::<Transform3D>(hero).unwrap();
            let foot = named(&app, "LeftUpLeg");
            let foot = world_transform_3d(&app.world, foot)
                .unwrap()
                .0
                .translation
                .z;
            (bits(local), foot)
        })
        .collect()
}

/// Compares the bits of the two characters, and gives the last position of the character.
fn assert_same_course(scene: impl Fn(bool) -> Vec<Value>, steps: usize) -> Vec3 {
    let plain = course(&scene, false, steps);
    let rigged = course(&scene, true, steps);
    for (index, (plain, rigged)) in plain.iter().zip(&rigged).enumerate() {
        assert_eq!(plain.0, rigged.0, "step {index}");
    }
    let feet: Vec<f32> = rigged.iter().map(|(_, foot)| *foot).collect();
    let (first, last) = (plain[0].0.clone(), plain[steps - 1].0.clone());
    assert_ne!(first, last, "the character moves");
    // The loop of the clip moves the foot back by 1.
    assert!(
        feet.windows(2).any(|pair| pair[1] < pair[0] - 0.5),
        "the clip moves the foot"
    );
    let [x, y, z] = [0, 1, 2].map(|axis| f32::from_bits(last[axis]));
    Vec3::new(x, y, z)
}

#[test]
fn a_character_with_a_rig_walks_with_the_bits_of_one_with_no_rig() {
    let end = assert_same_course(
        |rig| vec![floor(), hero([0.0, 1.01, 0.0], [0.0, 2.0], rig)],
        90,
    );
    assert!(end.z > 2.5, "{end}");
}

#[test]
fn a_character_with_a_rig_climbs_stairs_with_the_bits_of_one_with_no_rig() {
    let scene = |rig| {
        let mut entities = vec![floor(), hero([0.0, 1.01, 0.0], [0.0, 1.5], rig)];
        entities.extend(stairs());
        entities
    };
    let end = assert_same_course(scene, 150);
    assert!(end.y > 1.7, "the character is on the top step: {end}");
}

#[test]
fn a_character_with_a_rig_rides_a_turning_lift_with_the_bits_of_one_with_no_rig() {
    let end = assert_same_course(
        |rig| vec![lift(), hero([2.0, 1.51, 0.0], [0.0, 0.0], rig)],
        120,
    );
    assert!(
        end.y > 2.7 && end.z < -0.8,
        "the lift turns and lifts the character: {end}"
    );
}

#[test]
fn a_character_with_a_rig_teleports_with_the_bits_of_one_with_no_rig() {
    let scene = |rig| {
        let mut hero = hero([0.0, 1.01, 0.0], [0.0, 2.0], rig);
        hero["scripts"][0]["props"]["teleportAt"] = json!(30);
        vec![floor(), hero]
    };
    let end = assert_same_course(scene, 75);
    assert!(end.x > 4.9, "the character teleports: {end}");
    let mut app = build(Value::from(scene(true)), true);
    play_walk(&mut app, "HeroBody", 0.0, true);
    for _ in 0..30 {
        step(&mut app);
    }
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let speed = physics.body(named(&app, "Hips")).unwrap().linvel().length();
    assert!(
        speed < 5.0,
        "the parts teleport with the character: {speed}"
    );
}

/// Hero walks to Other, which stands. The hand of Other is 1.2 at the side of its capsule.
fn walk_to_another_character(hero_mask: Value, part_mask: Value) -> f32 {
    let mut other = character("Other", [0.0, 1.01, 0.0], [0.0, 0.0], true, Value::Null);
    other["children"][0]["physics_rig"]["mask"] = part_mask;
    let hero = character("Hero", [4.0, 1.01, 0.0], [-2.0, 0.0], true, hero_mask);
    let mut app = build(json!([floor(), other, hero]), true);
    for _ in 0..120 {
        step(&mut app);
    }
    let hero = named(&app, "Hero");
    world_transform_3d(&app.world, hero)
        .unwrap()
        .0
        .translation
        .x
}

#[test]
fn another_character_sees_the_parts_of_a_rig_only_if_each_mask_has_the_layer_of_the_other() {
    let all = walk_to_another_character(Value::Null, json!(["world"]));
    assert!(
        (all - 1.6).abs() < 0.05,
        "the hand of Other stops Hero: {all}"
    );
    let world = walk_to_another_character(json!(["world"]), json!(["world"]));
    assert!(
        (world - 0.6).abs() < 0.05,
        "only the capsule of Other stops Hero: {world}"
    );
    let parts = walk_to_another_character(Value::Null, json!(["parts"]));
    assert!(
        (parts - 0.6).abs() < 0.05,
        "the parts of Other do not see Hero: {parts}"
    );
}

/// Hips, Chest and LeftArm overlap in pairs, and Hips and LeftUpLeg overlap at rest. At 0.9 s of
/// the clip, LeftUpLeg is in front and touches no part.
fn overlap_rig() -> Value {
    rig_of(vec![
        part("Hips", 0.3, [0.0; 3]),
        part("Chest", 0.3, [0.0; 3]),
        part("LeftArm", 0.45, [0.0; 3]),
        part("Hand", 0.1, [0.0; 3]),
        part("LeftUpLeg", 0.25, [0.0; 3]),
    ])
}

fn excepted_names(app: &App) -> BTreeSet<[String; 2]> {
    let name = |entity: Entity| app.world.get_component::<Name>(entity).unwrap().0.clone();
    let lists = app.world.query::<CollisionExceptions>();
    let pairs = lists.into_iter().flat_map(|(entity, exceptions)| {
        exceptions.0.iter().map(move |&other| {
            let mut pair = [name(entity), name(other)];
            pair.sort();
            pair
        })
    });
    pairs.collect()
}

#[test]
fn the_parts_that_overlap_in_the_rest_pose_of_the_model_never_touch_also_in_the_middle_of_a_clip() {
    let pair = |first: &str, second: &str| [first.to_owned(), second.to_owned()];
    let expected = BTreeSet::from([
        pair("Chest", "Hips"),
        pair("Chest", "LeftArm"),
        pair("Hips", "LeftArm"),
        pair("Hips", "LeftUpLeg"),
    ]);
    // A mirror and a scale of the model keep the pairs.
    for scale in [[1.0, 1.0, 1.0], [-1.0, 1.0, 1.0], [2.0, 2.0, 2.0]] {
        let mut body = model("Body", [0.0; 3], Some(overlap_rig()));
        body["transform3d"]["scale"] = json!(scale);
        let mut app = build(json!([body]), true);
        play_walk(&mut app, "Body", 0.9, false);
        step(&mut app);
        assert_eq!(excepted_names(&app), expected, "{scale:?}");
        assert!(
            app.world.query::<NewRig>().is_empty(),
            "the rig is no longer new"
        );
        step(&mut app);
        assert_eq!(excepted_names(&app), expected, "{scale:?}");
    }
}

/// Hips and LeftArm overlap by 0.18 and have no joint, and the mask of the rig has its own layer.
/// Both become dynamic with no gravity, so only a contact can move Hips.
fn hips_move(keep_exceptions: bool) -> f32 {
    let mut rig = rig_of(vec![free_part("Hips", 0.3), free_part("LeftArm", 0.6)]);
    rig["mask"] = json!(["world", "parts"]);
    let mut app = build(json!([model("Body", [0.0; 3], Some(rig))]), false);
    step(&mut app);
    if !keep_exceptions {
        let lists: Vec<Entity> = app
            .world
            .query::<CollisionExceptions>()
            .into_iter()
            .map(|(entity, _)| entity)
            .collect();
        for entity in lists {
            app.world.remove_component::<CollisionExceptions>(entity);
        }
    }
    for name in ["Hips", "LeftArm"] {
        let part = named(&app, name);
        app.world.get_component_mut::<Body>(part).unwrap().kind = BodyKind::Dynamic;
    }
    let hips = named(&app, "Hips");
    let start = world_transform_3d(&app.world, hips).unwrap().0.translation;
    for _ in 0..30 {
        step(&mut app);
    }
    let end = world_transform_3d(&app.world, hips).unwrap().0.translation;
    start.distance(end)
}

#[test]
fn two_parts_that_overlap_at_rest_do_not_push_each_other() {
    assert!(hips_move(true) < 1e-5);
    assert!(
        hips_move(false) > 0.01,
        "the test needs a contact with no exception"
    );
}

/// The time of one fixed step with 10 walking characters, with and without a rig of 7 parts on
/// each. Run it with
/// `cargo test --release -p phi_engine --test rig_character -- --ignored --nocapture`.
#[test]
#[ignore = "a timing in release, not a check"]
fn the_cost_of_ten_characters_with_rigs() {
    const STEPS: u32 = 600;
    let bones = [
        "Hips",
        "Spine",
        "Chest",
        "LeftArm",
        "LeftForeArm",
        "Hand",
        "LeftUpLeg",
    ];
    let rig = rig_of(bones.map(|bone| part(bone, 0.1, [0.0; 3])).to_vec());
    for rigged in [false, true] {
        let characters = (0..10).map(|index| {
            let position = [index as f32 * 3.0, 1.01, 0.0];
            let name = format!("Hero{index}");
            let mut character = character(&name, position, [0.0, 1.0], false, Value::Null);
            if rigged {
                character["children"][0]["physics_rig"] = rig.clone();
            }
            character
        });
        let mut entities: Vec<Value> = characters.collect();
        entities.push(floor());
        let mut app = build(Value::from(entities), true);
        for index in 0..10 {
            play_walk(&mut app, &format!("Hero{index}Body"), 0.0, true);
        }
        step(&mut app);
        let start = std::time::Instant::now();
        for _ in 0..STEPS {
            app.step_frames(1, DT);
        }
        let ms = start.elapsed().as_secs_f64() * 1000.0 / f64::from(STEPS);
        println!("rigs {rigged}: {ms:.3} ms for each fixed step");
    }
}
