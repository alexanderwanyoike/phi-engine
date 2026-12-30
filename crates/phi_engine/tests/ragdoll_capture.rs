//! A walking character falls as a limp ragdoll in the picture, with no jump at the start, and
//! blends back to its walk with no jump at the stop.

#[path = "../../phi_scene/tests/gltf_fixture/block_character.rs"]
mod block_character;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name};
use phi_engine::render::{with_frame, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;
use phi_scene::{apply_scene_command, world_transform_3d, SceneCommand};
use phi_script::{ScriptRuntime, ScriptSource};
use phi_ui::UiViewport;
use serde_json::{json, Value};

const MODEL: &str = "assets/models/block-character.glb";
const DT: f32 = 1.0 / 60.0;
const WIDTH: u32 = 480;
const HEIGHT: u32 = 360;
/// The steps of the walk before the start.
const WALK_STEPS: u32 = 40;

fn transform(position: [f32; 3], scale: f32) -> Value {
    json!({ "position": position, "rotation": [0, 0, 0, 1], "scale": [scale, scale, scale] })
}

fn part(bone: &str, half_extents: [f32; 3], offset: [f32; 3], mass: f32, joint: Value) -> Value {
    let mut part = json!({
        "bone": bone,
        "shape": { "box": { "half_extents": half_extents } },
        "offset": offset,
        "mass": mass
    });
    if !joint.is_null() {
        part["joint"] = joint;
    }
    part
}

/// A box on each block of the character. The legs are hinges and the others balls.
fn rig() -> Value {
    let ball = |swing: f32| json!({ "kind": "ball", "swing_degrees": swing });
    let knee = json!({ "kind": "hinge", "axis": [1, 0, 0], "limits_degrees": [-100, 30] });
    json!({
        "layers": ["parts"],
        "mask": ["world"],
        "parts": [
            part("Hips", [0.25, 0.1, 0.15], [0.0; 3], 8.0, Value::Null),
            part("Spine", [0.25, 0.3, 0.15], [0.0, 0.3, 0.0], 12.0, ball(30.0)),
            part("Head", [0.15, 0.15, 0.15], [0.0, 0.16, 0.0], 4.0, ball(40.0)),
            part("ArmLeft", [0.07, 0.35, 0.07], [0.0, -0.33, 0.0], 3.0, ball(90.0)),
            part("ArmRight", [0.07, 0.35, 0.07], [0.0, -0.33, 0.0], 3.0, ball(90.0)),
            part("LegLeft", [0.09, 0.45, 0.1], [0.0, -0.45, 0.0], 6.0, knee.clone()),
            part("LegRight", [0.09, 0.45, 0.1], [0.0, -0.45, 0.0], 6.0, knee),
        ]
    })
}

fn scene() -> Value {
    let floor_material = json!({
        "albedo": { "r": 0.3, "g": 0.32, "b": 0.36, "a": 1 },
        "metallic": 0,
        "roughness": 0.9,
        "emissive": { "r": 0, "g": 0, "b": 0, "a": 1 },
        "emissive_strength": 0
    });
    json!({
        "version": 24,
        "camera3d": {
            "position": [6, 1.4, 1.2],
            "target": [0, 0.7, 1.2],
            "up": [0, 1, 0],
            "fov_y_degrees": 35,
            "near": 0.1,
            "far": 100
        },
        "directional_light": {
            "direction": [-0.5, -1, -0.3],
            "color": { "r": 1, "g": 1, "b": 1, "a": 1 },
            "intensity": 2
        },
        "entities": [
            {
                "name": "Floor",
                "transform3d": transform([0.0, -0.5, 0.0], 1.0),
                "body": { "kind": "static" },
                "collider3d": {
                    "shape": { "box": { "half_extents": [20, 0.5, 20] } },
                    "layers": ["world"]
                }
            },
            {
                "name": "FloorPicture",
                "transform3d": transform([0.0; 3], 12.0),
                "mesh3d": { "shape": "plane", "material": floor_material, "visible": true }
            },
            {
                "name": "Hero",
                "transform3d": transform([0.0, 1.01, 0.0], 1.0),
                "character_body": {},
                "collider3d": {
                    "shape": { "capsule": { "radius": 0.3, "height": 2 } },
                    "layers": ["world"]
                },
                "scripts": [{ "component": "Walker", "props": { "vx": 0, "vz": 1.5 } }],
                "children": [{
                    "name": "Body",
                    "model": MODEL,
                    "transform3d": transform([0.0, -1.0, 0.0], 1.0),
                    "physics_rig": rig()
                }]
            }
        ]
    })
}

fn build() -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rig_character/scripts/index.ts");
    let reader = MemoryReader::default();
    reader
        .insert(MODEL, block_character::block_character())
        .unwrap();
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Ragdoll capture'\n[plugins]\nragdoll = true\n[physics]\n\
         layers = ['world', 'parts']\ninterpolation = false\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene().to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap();
    app.world
        .resource_or_default::<UiViewport>()
        .resize(WIDTH, HEIGHT, 1.0);
    app
}

fn named(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn command(app: &mut App, command: Value) {
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    apply_scene_command(&mut app.world, command).unwrap();
}

fn step(app: &mut App, steps: u32) {
    app.step_frames(steps, DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

fn render(app: &mut App) -> Vec<u8> {
    with_frame(&mut app.world, |frame, fonts| {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Full))
            .expect("headless renderer");
        renderer.render_to_rgba8(frame, fonts).expect("GPU picture")
    })
}

fn world_position(app: &App, name: &str) -> phi_core::Vec3 {
    let entity = named(app, name);
    world_transform_3d(&app.world, entity)
        .unwrap()
        .0
        .translation
        .into()
}

fn head_height(app: &App) -> f32 {
    world_position(app, "Head").y
}

fn differing_pixels(first: &[u8], second: &[u8]) -> usize {
    first
        .chunks_exact(4)
        .zip(second.chunks_exact(4))
        // More than the noise of the shading between two runs, and less than the step from the
        // figure to the floor.
        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 24))
        .count()
}

/// The pictures of the step before the start, the step after it and one second later, and the
/// height of the head before and after. A run with no start walks on. The project has no physics
/// interpolation, so each picture shows the pose of its step and not the one before.
struct Run {
    pictures: [Vec<u8>; 3],
    heights: [f32; 2],
}

fn run(start: bool) -> Run {
    let mut app = build();
    let id = named(&app, "Body").to_u64();
    command(
        &mut app,
        json!({ "type": "play_animation", "id": id, "clip": "Walk", "loop": true }),
    );
    step(&mut app, WALK_STEPS);
    let before = render(&mut app);
    let standing = head_height(&app);
    if start {
        command(&mut app, json!({ "type": "start_ragdoll", "id": id }));
    }
    step(&mut app, 1);
    let after = render(&mut app);
    step(&mut app, 60);
    let later = render(&mut app);
    Run {
        pictures: [before, after, later],
        heights: [standing, head_height(&app)],
    }
}

#[test]
fn a_walking_character_falls_as_a_limp_ragdoll_with_no_jump() {
    let (limp, plain) = (run(true), run(false));
    let [before, after, later] = &limp.pictures;
    if let Some(dir) = std::env::var_os("PHI_RAGDOLL_CAPTURE_DIR") {
        let mut row = image::RgbaImage::new(WIDTH * 3, HEIGHT);
        for (index, picture) in limp.pictures.iter().enumerate() {
            let picture = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
            image::imageops::replace(&mut row, &picture, i64::from(WIDTH) * index as i64, 0);
        }
        row.save(Path::new(&dir).join("ragdoll-start.png")).unwrap();
    }

    let moved = differing_pixels(before, after);
    let walked = differing_pixels(&plain.pictures[0], &plain.pictures[1]);
    let fell = differing_pixels(after, later);
    // A start with no jump changes about as many pixels as a step of the walk.
    assert!(
        moved <= walked + walked / 4,
        "{moved} pixels change at the start, and {walked} in a step of the walk"
    );
    assert!(fell > 4 * walked, "{fell} pixels change in the fall");
    let [standing, fallen] = limp.heights;
    assert!(
        fallen < standing - 0.8,
        "the head falls from {standing} to {fallen}"
    );
}

/// The steps of the fall before the stop, and of the blend back.
const FALL_STEPS: u32 = 60;
const BLEND_STEPS: u32 = 30;

#[test]
fn a_limp_ragdoll_blends_back_to_its_walk_with_no_jump() {
    let mut app = build();
    let id = named(&app, "Body").to_u64();
    command(
        &mut app,
        json!({ "type": "play_animation", "id": id, "clip": "Walk", "loop": true }),
    );
    step(&mut app, WALK_STEPS);
    let walking = render(&mut app);
    step(&mut app, 1);
    let walked = differing_pixels(&walking, &render(&mut app));
    let standing = head_height(&app);
    command(&mut app, json!({ "type": "start_ragdoll", "id": id }));
    step(&mut app, FALL_STEPS);
    let lying = render(&mut app);
    let fallen = head_height(&app);
    // A game moves the character to the hips, and then stops the ragdoll.
    let (hips, hero) = (world_position(&app, "Hips"), named(&app, "Hero").to_u64());
    let feet = world_position(&app, "Hero").y;
    command(
        &mut app,
        json!({ "type": "set_world_position", "id": hero, "position": [hips.x, feet, hips.z] }),
    );
    command(
        &mut app,
        json!({ "type": "stop_ragdoll", "id": id, "blend": BLEND_STEPS as f32 * DT }),
    );
    step(&mut app, 1);
    let stopped = render(&mut app);
    step(&mut app, BLEND_STEPS / 2);
    let blending = render(&mut app);
    step(&mut app, BLEND_STEPS);
    let up = render(&mut app);
    if let Some(dir) = std::env::var_os("PHI_RAGDOLL_CAPTURE_DIR") {
        let pictures = [&lying, &stopped, &blending, &up];
        let mut row = image::RgbaImage::new(WIDTH * 4, HEIGHT);
        for (index, picture) in pictures.into_iter().enumerate() {
            let picture = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
            image::imageops::replace(&mut row, &picture, i64::from(WIDTH) * index as i64, 0);
        }
        row.save(Path::new(&dir).join("ragdoll-blend.png")).unwrap();
    }

    let moved = differing_pixels(&lying, &stopped);
    let rose = differing_pixels(&lying, &up);
    // The first of 30 blend steps changes no more pixels than two steps of the walk.
    assert!(
        moved <= 2 * walked,
        "{moved} pixels change at the stop, and {walked} in a step of the walk"
    );
    assert!(rose > 4 * walked, "{rose} pixels change in the blend");
    let up_height = head_height(&app);
    assert!(
        fallen < standing - 0.8,
        "the head falls from {standing} to {fallen}"
    );
    assert!(
        (up_height - standing).abs() < 0.05,
        "the head gets back to {up_height} and not to {standing}"
    );
}

/// The pictures of the step before the start, 20 steps after it and one second after it, and the
/// world positions of the leg blocks and the head then.
struct FromRun {
    pictures: [Vec<u8>; 3],
    legs: [phi_core::Vec3; 2],
    head: phi_core::Vec3,
}

fn run_from(start: bool) -> FromRun {
    let mut app = build();
    let id = named(&app, "Body").to_u64();
    command(
        &mut app,
        json!({ "type": "play_animation", "id": id, "clip": "Walk", "loop": true }),
    );
    step(&mut app, WALK_STEPS);
    let before = render(&mut app);
    if start {
        command(
            &mut app,
            json!({ "type": "start_ragdoll", "id": id, "from": "Spine" }),
        );
    }
    step(&mut app, 20);
    let falling = render(&mut app);
    step(&mut app, 40);
    let later = render(&mut app);
    FromRun {
        pictures: [before, falling, later],
        legs: [
            world_position(&app, "LegLeft"),
            world_position(&app, "LegRight"),
        ],
        head: world_position(&app, "Head"),
    }
}

#[test]
fn a_start_from_the_spine_lets_the_upper_body_fall_while_the_legs_walk() {
    let (limp, plain) = (run_from(true), run_from(false));
    if let Some(dir) = std::env::var_os("PHI_RAGDOLL_CAPTURE_DIR") {
        let mut row = image::RgbaImage::new(WIDTH * 3, HEIGHT);
        for (index, picture) in limp.pictures.iter().enumerate() {
            let picture = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
            image::imageops::replace(&mut row, &picture, i64::from(WIDTH) * index as i64, 0);
        }
        row.save(Path::new(&dir).join("ragdoll-from.png")).unwrap();
    }
    assert_eq!(limp.legs, plain.legs, "the legs walk on the clip");
    // The upper body slumps over the hips that walk on.
    let apart = limp.head.distance(plain.head);
    assert!(apart > 0.2, "the head stays {apart} m from its clip");
}

/// The pictures at the hit, 4 steps after it and one second after it, and the world positions of
/// the left hand and the head then.
struct HitRun {
    pictures: [Vec<u8>; 3],
    hands: [phi_core::Vec3; 3],
    heads: [phi_core::Vec3; 3],
}

fn run_hit(hit: bool) -> HitRun {
    let mut app = build();
    let id = named(&app, "Body").to_u64();
    command(
        &mut app,
        json!({ "type": "play_animation", "id": id, "clip": "Walk", "loop": true }),
    );
    step(&mut app, WALK_STEPS);
    command(
        &mut app,
        json!({ "type": "start_ragdoll", "id": id, "strength": 0.5 }),
    );
    step(&mut app, 20);
    let hand = |app: &App| {
        let arm = world_transform_3d(&app.world, named(app, "ArmLeft")).unwrap();
        arm.0.transform_point3(phi_core::Vec3::new(0.0, -0.66, 0.0))
    };
    let mut pictures = Vec::new();
    let (mut hands, mut heads) = (Vec::new(), Vec::new());
    for steps in [0, 4, 60] {
        if steps == 4 && hit {
            let arm = named(&app, "ArmLeft").to_u64();
            command(
                &mut app,
                json!({ "type": "apply_impulse", "id": arm, "impulse": [0, 0, 30] }),
            );
        }
        step(&mut app, steps);
        pictures.push(render(&mut app));
        hands.push(hand(&app));
        heads.push(world_position(&app, "Head"));
    }
    HitRun {
        pictures: pictures.try_into().unwrap(),
        hands: hands.try_into().unwrap(),
        heads: heads.try_into().unwrap(),
    }
}

#[test]
fn a_hit_on_a_powered_arm_turns_it_while_the_model_walks_on() {
    let (hit, plain) = (run_hit(true), run_hit(false));
    if let Some(dir) = std::env::var_os("PHI_RAGDOLL_CAPTURE_DIR") {
        let mut row = image::RgbaImage::new(WIDTH * 3, HEIGHT);
        for (index, picture) in hit.pictures.iter().enumerate() {
            let picture = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
            image::imageops::replace(&mut row, &picture, i64::from(WIDTH) * index as i64, 0);
        }
        row.save(Path::new(&dir).join("ragdoll-powered-hit.png"))
            .unwrap();
    }
    let swung = hit.hands[1].distance(plain.hands[1]);
    assert!(swung > 0.1, "the hit moves the hand only {swung} m");
    let back = hit.hands[2].distance(plain.hands[2]);
    assert!(
        back < 0.05,
        "the hand is {back} m from its walk one second later"
    );
    for index in 0..3 {
        let drop = plain.heads[index].y - hit.heads[index].y;
        assert!(drop.abs() < 0.05, "the head drops {drop} m");
    }
}

#[path = "ragdoll_capture/powered_lean.rs"]
mod powered_lean;
