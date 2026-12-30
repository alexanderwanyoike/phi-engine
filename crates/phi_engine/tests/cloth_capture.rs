//! The tails of the cloth test model lie on the torso of a character that walks back, and the
//! picture between two fixed steps shows the cloth between its two poses.

#[path = "../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Stage, Time, Transform3D, Vec3, World};
use phi_engine::render::{with_frame, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;
use phi_scene::{world_transform_3d, ClothBody, RigCloth};
use phi_script::{ScriptRuntime, ScriptSource};
use phi_ui::UiViewport;
use serde_json::{json, Value};

const MODEL: &str = "assets/models/cloth.glb";
const DT: f32 = 1.0 / 60.0;
const WIDTH: u32 = 480;
const HEIGHT: u32 = 360;
const WALK_STEPS: u32 = 50;
const TORSO_RADIUS: f32 = 0.13;
/// The length of the straight part of the torso capsule.
const TORSO_LENGTH: f32 = 0.4;

fn transform(position: [f32; 3], scale: [f32; 3]) -> Value {
    json!({ "position": position, "rotation": [0, 0, 0, 1], "scale": scale })
}

fn material(r: f32, g: f32, b: f32) -> Value {
    json!({
        "albedo": { "r": r, "g": g, "b": b, "a": 1 },
        "metallic": 0,
        "roughness": 0.9,
        "emissive": { "r": 0, "g": 0, "b": 0, "a": 1 },
        "emissive_strength": 0
    })
}

fn rig() -> Value {
    let tail = |name: &str, tail: char| {
        json!({
            "name": name,
            "bones": cloth_character::tail_bones(tail),
            "columns": cloth_character::TAIL_COLUMNS,
            "pinned_rows": 3,
            "layers": ["cloth"],
            "mask": ["world", "parts", "cloth"],
        })
    };
    let torso = json!({ "capsule": { "radius": TORSO_RADIUS, "height": TORSO_LENGTH + 2.0 * TORSO_RADIUS } });
    json!({
        "layers": ["parts"],
        "mask": ["world", "cloth"],
        "parts": [{ "bone": "Torso", "shape": torso, "mass": 8 }],
        "cloth": [tail("tail_a", 'A'), tail("tail_b", 'B')]
    })
}

/// The scene with the character, which walks back if `walks`.
fn scene(walks: bool) -> Value {
    let walker = json!([{ "component": "Walker", "props": { "vx": 0, "vz": -1.5 } }]);
    json!({
        "version": 25,
        "camera3d": {
            "position": [1.7, 1.5, -2.9],
            "target": [0, 1.0, -1.25],
            "up": [0, 1, 0],
            "fov_y_degrees": 35,
            "near": 0.1,
            "far": 100
        },
        "directional_light": {
            "direction": [-0.4, -1, 0.5],
            "color": { "r": 1, "g": 1, "b": 1, "a": 1 },
            "intensity": 2
        },
        "entities": [
            {
                "name": "Floor",
                "transform3d": transform([0.0, -0.5, 0.0], [1.0; 3]),
                "body": { "kind": "static" },
                "collider3d": {
                    "shape": { "box": { "half_extents": [20, 0.5, 20] } },
                    "layers": ["world"]
                }
            },
            {
                "name": "FloorPicture",
                "transform3d": transform([0.0; 3], [12.0; 3]),
                "mesh3d": { "shape": "plane", "material": material(0.3, 0.32, 0.36), "visible": true }
            },
            {
                "name": "Hero",
                "transform3d": transform([0.0, 1.01, 0.0], [1.0; 3]),
                "character_body": {},
                "collider3d": {
                    "shape": { "capsule": { "radius": 0.3, "height": 2 } },
                    "layers": ["world"]
                },
                // The tails hang at -Z, so a walk to -Z presses them on the torso.
                "scripts": if walks { walker } else { json!([]) },
                "children": [
                    {
                        "name": "Body",
                        "model": MODEL,
                        "transform3d": transform([0.0, -1.0, 0.0], [1.0; 3]),
                        "physics_rig": rig()
                    },
                    torso_picture("TorsoPicture", "cylinder", 0.0, TORSO_LENGTH),
                    torso_picture("TorsoTop", "sphere", TORSO_LENGTH / 2.0, 2.0 * TORSO_RADIUS),
                    torso_picture("TorsoBottom", "sphere", -TORSO_LENGTH / 2.0, 2.0 * TORSO_RADIUS)
                ]
            }
        ]
    })
}

/// One piece of the picture of the torso capsule, at the height `y` of the torso bone.
fn torso_picture(name: &str, shape: &str, y: f32, height: f32) -> Value {
    let width = 2.0 * TORSO_RADIUS;
    json!({
        "name": name,
        "transform3d": transform([0.0, y, 0.0], [width, height, width]),
        "mesh3d": { "shape": shape, "material": material(0.2, 0.45, 0.8), "visible": true }
    })
}

fn build(walks: bool) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rig_character/scripts/index.ts");
    let reader = MemoryReader::default();
    reader
        .insert(MODEL, cloth_character::cloth_character())
        .unwrap();
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Cloth capture'\n[plugins]\ncloth = true\nragdoll = true\n\
         [physics]\nlayers = ['world', 'cloth', 'parts']\ninterpolation = true\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene(walks).to_string())]),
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

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap()
        .0
}

fn step(app: &mut App, frames: u32, dt: f32) {
    app.step_frames(frames, dt);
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

fn differing_pixels(first: &[u8], second: &[u8]) -> usize {
    first
        .chunks_exact(4)
        .zip(second.chunks_exact(4))
        // More than the noise of the shading between two runs.
        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 24))
        .count()
}

/// The pixels of the red cloth.
fn cloth_pixels(picture: &[u8]) -> usize {
    picture
        .chunks_exact(4)
        .filter(|pixel| u16::from(pixel[0]) > u16::from(pixel[1]) + 40)
        .count()
}

#[test]
fn the_picture_between_two_fixed_steps_shows_the_tails_between_their_two_poses() {
    let mut app = build(true);
    let names = app.world.query::<Name>();
    let body = names
        .into_iter()
        .find(|(_, name)| name.0 == "Body")
        .unwrap()
        .0;
    let id = body.to_u64();
    let command = json!({ "type": "play_animation", "id": id, "clip": "walk", "loop": true });
    phi_scene::apply_scene_command(&mut app.world, serde_json::from_value(command).unwrap())
        .unwrap();
    step(&mut app, WALK_STEPS, DT);
    // Each half frame then ends a fixed step or ends between two.
    app.world.get_resource_mut::<Time>().unwrap().accumulator = 0.0;
    let before = render(&mut app);
    step(&mut app, 1, DT * 0.5);
    let between = render(&mut app);
    step(&mut app, 1, DT * 0.5);
    let after = render(&mut app);
    if let Some(dir) = std::env::var_os("PHI_CLOTH_CAPTURE_DIR") {
        let mut row = image::RgbaImage::new(WIDTH * 3, HEIGHT);
        for (index, picture) in [&before, &between, &after].into_iter().enumerate() {
            let picture = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
            image::imageops::replace(&mut row, &picture, i64::from(WIDTH) * index as i64, 0);
        }
        row.save(Path::new(&dir).join("cloth-hanging.png")).unwrap();
    }

    for picture in [&before, &between, &after] {
        assert!(
            cloth_pixels(picture) > 500,
            "{} cloth pixels",
            cloth_pixels(picture)
        );
    }
    let step_change = differing_pixels(&before, &after);
    assert!(step_change > 0, "the model walks");
    assert!(differing_pixels(&before, &between) < step_change);
    assert!(differing_pixels(&between, &after) < step_change);
}

/// The largest distance of a pinned particle from its bone.
fn pin_gap(world: &World) -> f32 {
    let model = named(world, "Body");
    let cloth = world.get_component::<RigCloth>(model).unwrap();
    let body = world.get_component::<ClothBody>(model).unwrap();
    body.pieces
        .iter()
        .flat_map(|entry| {
            // The entries are only those of the pieces that run.
            let piece = cloth
                .pieces
                .iter()
                .find(|piece| piece.file.name == entry.name)
                .unwrap();
            piece.bones[..piece.pinned_bones()]
                .iter()
                .zip(&entry.positions)
                .map(|(&bone, &particle)| {
                    let bone = Vec3::from(world_transform_3d(world, bone).unwrap().0.translation);
                    particle.distance(bone)
                })
        })
        .fold(0.0, f32::max)
}

/// Puts the pictures of the torso, which are children of `Hero`, on the torso part of the limp
/// rig in each frame.
fn torso_pictures_follow_the_torso(world: &mut World) {
    let torso = world_transform_3d(world, named(world, "Torso")).unwrap().0;
    let hero = world_transform_3d(world, named(world, "Hero")).unwrap().0;
    let (_, rotation, translation) = (hero.inverse() * torso).to_scale_rotation_translation();
    for (name, y) in [
        ("TorsoPicture", 0.0),
        ("TorsoTop", TORSO_LENGTH / 2.0),
        ("TorsoBottom", -TORSO_LENGTH / 2.0),
    ] {
        let picture = named(world, name);
        let transform = world.get_component_mut::<Transform3D>(picture).unwrap();
        transform.position = translation + rotation * (Vec3::Y * y);
        transform.rotation = rotation;
    }
}

#[test]
fn the_tails_stay_on_their_collar_in_a_limp_fall_onto_the_floor() {
    let mut app = build(false);
    app.add_system(Stage::PostUpdate, torso_pictures_follow_the_torso);
    let id = named(&app.world, "Body").to_u64();
    let command = json!({ "type": "play_animation", "id": id, "clip": "idle", "loop": true });
    phi_scene::apply_scene_command(&mut app.world, serde_json::from_value(command).unwrap())
        .unwrap();
    step(&mut app, 30, DT);
    let command = json!({ "type": "start_ragdoll", "id": id });
    phi_scene::apply_scene_command(&mut app.world, serde_json::from_value(command).unwrap())
        .unwrap();
    let mut pictures = Vec::new();
    let mut gap: f32 = 0.0;
    for frames in [1, 15, 15, 30] {
        for _ in 0..frames {
            step(&mut app, 1, DT);
            gap = gap.max(pin_gap(&app.world));
        }
        app.world.get_resource_mut::<Time>().unwrap().accumulator = 0.0;
        pictures.push(render(&mut app));
    }
    if let Some(dir) = std::env::var_os("PHI_CLOTH_CAPTURE_DIR") {
        let mut row = image::RgbaImage::new(WIDTH * 4, HEIGHT);
        for (index, picture) in pictures.iter().enumerate() {
            let picture = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
            image::imageops::replace(&mut row, &picture, i64::from(WIDTH) * index as i64, 0);
        }
        row.save(Path::new(&dir).join("cloth-fall.png")).unwrap();
    }
    for picture in &pictures {
        assert!(
            cloth_pixels(picture) > 500,
            "{} cloth pixels",
            cloth_pixels(picture)
        );
    }
    assert!(
        differing_pixels(&pictures[0], &pictures[3]) > 0,
        "the rig falls"
    );
    assert!(gap < 0.01, "a pin is {gap} from its bone");
}
