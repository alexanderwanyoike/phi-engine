//! The parts of a physics rig are kinematic hit boxes on the bones, in the physics world.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Vec3};
#[cfg(feature = "live_tools")]
use phi_engine::mcp::McpServer;
use phi_engine::physics::{PhysicsWorld3D, QueryOptions3D, RayQuery3D};
#[cfg(feature = "live_tools")]
use phi_engine::rpc::{ProjectFolder, RpcDispatcher};
use phi_engine::LoadedProject;
use phi_scene::{
    apply_scene_command, export_scene, world_transform_3d, PlayAnimationArgs, SceneCommand,
};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";
const DT: f32 = 1.0 / 60.0;
const RADIUS: f32 = 0.1;
const MASS: f32 = 2.0;
const MOUNT_HALF_EXTENT: f32 = 0.05;
const MOUNT_DENSITY: f32 = 2000.0;
/// Each part and the position of its bone at scale 1.
const PARTS: [(&str, [f32; 2]); 5] = [
    ("Hips", [0.0, 1.0]),
    ("Chest", [0.0, 1.6]),
    ("LeftArm", [0.4, 1.6]),
    ("Hand", [1.2, 1.6]),
    ("LeftUpLeg", [0.2, 0.6]),
];

fn rig_value() -> Value {
    let parts: Vec<Value> = PARTS
        .iter()
        .map(|(bone, _)| {
            let mut part = json!({
                "bone": bone,
                "shape": { "sphere": { "radius": RADIUS } },
                "mass": MASS
            });
            if *bone != "Hips" {
                part["joint"] = json!({ "kind": "ball", "swing_degrees": 40 });
            }
            part
        })
        .collect();
    json!({ "layers": ["parts"], "mask": ["world"], "parts": parts })
}

fn model_node() -> Value {
    json!({ "name": "Body", "model": MODEL, "physics_rig": rig_value() })
}

/// A cube on a bone with no body. It joins the body of the nearest part at or above the bone.
fn mount(name: &str, bone: &str) -> Value {
    json!({
        "name": name,
        "bone_attachment": { "model": "Body", "bone": bone },
        "transform3d": { "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "collider3d": {
            "shape": { "box": { "half_extents": [MOUNT_HALF_EXTENT, MOUNT_HALF_EXTENT, MOUNT_HALF_EXTENT] } },
            "density": MOUNT_DENSITY,
            "layers": ["world"]
        }
    })
}

fn enemy(scale: f32) -> Value {
    json!({
        "name": "Enemy",
        "transform3d": {
            "position": [0, 0, 0],
            "rotation": [0, 0, 0, 1],
            "scale": [scale, scale, scale]
        },
        "children": [model_node(), mount("Helmet", "Chest"), mount("Glove", "Hand")]
    })
}

fn build(entities: Value) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/rig_parts_project/scripts/index.ts");
    let prefab = json!({ "version": 24, "root": { "name": "Enemy", "children": [model_node()] } });
    let scene = json!({ "version": 24, "entities": entities });
    let reader = MemoryReader::default();
    let (root, bytes) = rig::rig();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    LoadedProject::from_sources(
        "[project]\nname = 'Rig parts'\n[plugins]\nragdoll = true\n[physics]\nlayers = ['parts', \
         'world']\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::from([("prefabs/rig.pfb".to_owned(), prefab.to_string())]),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
}

fn named(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap()
        .0
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

fn step(app: &mut App, steps: u32) {
    app.step_frames(steps, DT);
    assert_eq!(script_error(app), None);
}

/// The first hit of a ray along +z through the point, with only the layer of the parts.
fn ray(app: &mut App, x: f32, y: f32) -> Option<(Entity, f32)> {
    let mut physics = app.world.remove_resource::<PhysicsWorld3D>().unwrap();
    physics.prepare_queries(&app.world);
    let query = RayQuery3D {
        from: Vec3::new(x, y, -5.0),
        direction: Vec3::Z,
        max_distance: 10.0,
        options: QueryOptions3D {
            mask: Some(vec!["parts".into()]),
            exclude: Vec::new(),
            include_sensors: false,
        },
    };
    let hit = physics.intersect_ray("test", &query).unwrap();
    app.world.insert_resource(physics);
    hit.map(|hit| (hit.entity, hit.point.z))
}

fn play_walk(app: &mut App, time: f32) {
    let id = named(app, "Body").to_u64();
    let args: PlayAnimationArgs =
        serde_json::from_value(json!({ "id": id, "clip": "Walk", "time": time })).unwrap();
    apply_scene_command(&mut app.world, SceneCommand::PlayAnimation(args)).unwrap();
}

#[test]
fn a_part_has_its_bone_for_a_ray_and_its_mass_at_scale_one_a_hundredth_and_two() {
    for scale in [1.0, 0.01, 2.0] {
        let mut app = build(json!([enemy(scale)]));
        step(&mut app, 1);
        for (bone, [x, y]) in PARTS {
            let hit = ray(&mut app, x * scale, y * scale);
            assert_eq!(
                hit.map(|(entity, _)| entity),
                Some(named(&app, bone)),
                "{bone} at scale {scale}"
            );
        }
        assert_eq!(
            ray(&mut app, 0.6 * scale, 1.0 * scale),
            None,
            "scale {scale}"
        );
        let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
        // The helmet on Chest and the glove on Hand keep their density, so their mass follows
        // the scale.
        let mount = MOUNT_DENSITY * 8.0 * (MOUNT_HALF_EXTENT * scale).powi(3);
        for (bone, expected) in [
            ("Hips", MASS),
            ("LeftArm", MASS),
            ("LeftUpLeg", MASS),
            ("Chest", MASS + mount),
            ("Hand", MASS + mount),
        ] {
            let mass = physics.body(named(&app, bone)).unwrap().mass();
            assert!(
                (mass - expected).abs() < 1e-3 * expected,
                "{bone} at scale {scale}: {mass}, not {expected}"
            );
        }
    }
}

#[test]
fn a_part_keeps_its_mass_when_the_scale_of_its_model_changes() {
    let mut app = build(json!([enemy(1.0)]));
    step(&mut app, 1);
    let enemy = named(&app, "Enemy");
    app.world
        .get_component_mut::<phi_core::Transform3D>(enemy)
        .unwrap()
        .scale = Vec3::splat(2.0);
    step(&mut app, 1);
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let hips = physics.body(named(&app, "Hips")).unwrap();
    assert!((hips.mass() - MASS).abs() < 1e-3 * MASS, "{}", hips.mass());
    let inertia = hips.mass_properties().local_mprops.principal_inertia().x;
    let ball = 0.4 * MASS * (RADIUS * 2.0).powi(2);
    assert!(
        (inertia - ball).abs() < 1e-3 * ball,
        "the collider has the new scale: {inertia}"
    );
}

#[test]
fn the_inertia_of_a_part_follows_its_mass_and_its_scaled_shape() {
    let mut app = build(json!([enemy(2.0)]));
    step(&mut app, 1);
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let body = physics.body(named(&app, "Hips")).unwrap();
    let inertia = body.mass_properties().local_mprops.principal_inertia();
    let ball = 0.4 * MASS * (RADIUS * 2.0).powi(2);
    assert!(
        (inertia.x - ball).abs() < 1e-3 * ball,
        "{inertia:?}, not {ball}"
    );
}

#[test]
fn a_ray_gives_the_bone_of_a_part_in_the_middle_of_the_walk_clip() {
    let mut app = build(json!([enemy(1.0)]));
    step(&mut app, 1);
    play_walk(&mut app, 0.5);
    step(&mut app, 1);
    let leg = named(&app, "LeftUpLeg");
    let z = world_transform_3d(&app.world, leg).unwrap().0.translation.z;
    assert!(z > 0.4, "the clip moves the leg: z {z}");
    for (bone, [x, y]) in PARTS {
        let part = named(&app, bone);
        let z = world_transform_3d(&app.world, part)
            .unwrap()
            .0
            .translation
            .z;
        let (entity, hit_z) = ray(&mut app, x, y).unwrap();
        assert_eq!(entity, part, "{bone}");
        assert!(
            (hit_z - (z - RADIUS)).abs() < 1e-3,
            "{bone}: hit {hit_z}, bone {z}"
        );
    }
}

#[test]
fn a_collider_on_a_bone_joins_the_body_of_the_nearest_part_at_or_above_it() {
    let mut app = build(json!([enemy(1.0)]));
    step(&mut app, 1);
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    for (part, colliders) in [("Chest", 2), ("LeftArm", 1), ("Hand", 2), ("Hips", 1)] {
        let body = physics.body(named(&app, part)).unwrap();
        assert_eq!(body.colliders().len(), colliders, "{part}");
    }
}

#[test]
fn a_stepped_scene_in_the_middle_of_a_clip_exports_the_file_that_it_loaded() {
    let mut app = build(json!([enemy(2.0)]));
    let loaded = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    step(&mut app, 1);
    play_walk(&mut app, 0.2);
    step(&mut app, 12);
    let stepped = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(stepped, loaded);
    let text = stepped.to_string();
    assert!(!text.contains("\"body\""), "{text}");
    assert!(text.contains("\"physics_rig\""), "{text}");
}

#[test]
fn a_script_sees_the_parts_in_the_phase_of_its_spawn_prefab() {
    let mut app = build(json!([
        { "name": "Reader", "scripts": [{ "component": "PartReader", "props": {} }] }
    ]));
    step(&mut app, 10);
    let report = app
        .world
        .query::<Name>()
        .into_iter()
        .find_map(|(_, name)| serde_json::from_str::<Value>(&name.0).ok())
        .unwrap_or_else(|| {
            let names: Vec<String> = app
                .world
                .query::<Name>()
                .into_iter()
                .map(|(_, name)| name.0.clone())
                .collect();
            panic!("the script spawned no prefab: {names:?}")
        });
    assert_eq!(
        report,
        json!({ "kind": "kinematic", "layers": ["parts"], "swing": 40 })
    );
}

fn refusal(app: &App, bone: &str, field: &str) -> String {
    let id = named(app, bone).to_u64();
    format!(
        "entity {id}.{field}: entity {id} is the part {bone} of a physics rig. Change the \
         physics_rig field of its model."
    )
}

#[test]
fn a_script_cannot_change_the_collider_or_the_joint_of_a_part() {
    for (change, bone, field) in [
        ("collider", "Hips", "collider3d"),
        ("joint", "Chest", "joint"),
    ] {
        let props = json!({ "change": change });
        let mut app = build(json!([
            { "name": "Reader", "scripts": [{ "component": "PartReader", "props": props }] }
        ]));
        app.step_frames(10, DT);
        let error = script_error(&app).expect("the change is refused");
        assert!(error.contains(&refusal(&app, bone, field)), "{error}");
    }
}

#[cfg(feature = "live_tools")]
#[test]
fn the_rpc_and_the_mcp_cannot_change_the_body_or_the_joint_of_a_part() {
    let mut app = build(json!([enemy(1.0)]));
    step(&mut app, 1);
    for (field, value) in [
        ("body", json!({ "kind": "dynamic" })),
        ("joint", json!({ "swing_degrees": 90 })),
        ("joint", Value::Null),
    ] {
        refuses_the_change_of_the_chest(&mut app, field, &value);
    }
}

#[cfg(feature = "live_tools")]
fn refuses_the_change_of_the_chest(app: &mut App, field: &str, value: &Value) {
    let params = json!({ "id": named(app, "Chest").to_u64(), (field): value });
    let folder = || ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let error = RpcDispatcher::new(64, 64, folder())
        .dispatch(app, &format!("physics.set_{field}"), params.clone())
        .unwrap_err();
    assert!(error.contains(&refusal(app, "Chest", field)), "{error}");

    let message = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": format!("physics_set_{field}"), "arguments": params }
    });
    let reply = McpServer::new(64, 64, folder())
        .handle_message(app, message)
        .unwrap();
    let text = reply["error"]["message"].as_str().unwrap_or_default();
    assert!(text.contains(&refusal(app, "Chest", field)), "{text}");
}

/// The time of one fixed step with 10 models, with and without their rigs. Run it with
/// `cargo test --release -p phi_engine --test rig_parts_project -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, not a check"]
fn the_cost_of_ten_rigs() {
    const STEPS: u32 = 600;
    let enemies = |rigged: bool| {
        let enemies: Vec<Value> = (0..10)
            .map(|index| {
                let mut enemy = enemy(1.0);
                enemy["name"] = json!(format!("Enemy{index}"));
                enemy["transform3d"]["position"] = json!([index as f32 * 3.0, 0, 0]);
                if !rigged {
                    enemy["children"] = json!([{ "name": "Body", "model": MODEL }]);
                }
                enemy
            })
            .collect();
        Value::Array(enemies)
    };
    for rigged in [false, true] {
        let mut app = build(enemies(rigged));
        step(&mut app, 60);
        let bodies: Vec<u64> = app
            .world
            .query::<Name>()
            .into_iter()
            .filter(|(_, name)| name.0 == "Body")
            .map(|(entity, _)| entity.to_u64())
            .collect();
        for id in bodies {
            let args = json!({ "id": id, "clip": "Walk", "loop": true });
            let args: PlayAnimationArgs = serde_json::from_value(args).unwrap();
            apply_scene_command(&mut app.world, SceneCommand::PlayAnimation(args)).unwrap();
        }
        let start = std::time::Instant::now();
        step(&mut app, STEPS);
        let ms = start.elapsed().as_secs_f64() * 1000.0 / f64::from(STEPS);
        println!("rigs {rigged}: {ms:.3} ms for each fixed step");
    }
}
