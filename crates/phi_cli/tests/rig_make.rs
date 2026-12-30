//! Tests `phi rig make`, which writes the first physics rig of a model into a prefab.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "rig_make/fall.rs"]
mod fall;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "rig_make/human_model.rs"]
mod human_model;
#[path = "rig_make/skin_size.rs"]
mod skin_size;
#[path = "rig_make/spine_model.rs"]
mod spine_model;

use std::collections::BTreeMap;
use std::f32::consts::PI;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use phi_core::{Name, World};
use phi_engine::asset::{AssetServer, LoadState, MemoryReader};
use phi_scene::{
    spawn_prefab, Body, Collider3D, CollisionLayerNames, GltfLoader, Joint, Model, PrefabDocument,
    PrefabInstanceNode, PrefabLibrary, RagdollsEnabled,
};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/spine.glb";
const PREFAB: &str = "prefabs/enemy.pfb";
const MANIFEST: &str = "[project]\nname = 'Rig make'\n[plugins]\nragdoll = true\n[physics]\n\
                        layers = ['world', 'enemy_parts']\n";
const DEFAULT_SWING: f64 = 45.0;
const DEFAULT_TWIST: [f64; 2] = [-30.0, 30.0];

fn body(name: &str) -> Value {
    json!({ "name": name, "model": MODEL })
}

fn prefab(children: Value) -> Value {
    json!({ "version": 24, "root": { "name": "Enemy", "children": children } })
}

/// A project with the model and the prefab, in a new folder.
fn project(test: &str, model: (Value, Vec<u8>), prefab: &Value) -> PathBuf {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("rig_make")
        .join(test);
    match fs::remove_dir_all(&project) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            panic!("cannot clear {}: {err}", project.display())
        }
        _ => {}
    }
    let (root, bytes) = model;
    for (file, contents) in [
        ("phi.toml", MANIFEST.as_bytes().to_vec()),
        (
            "scenes/main.scn",
            br#"{ "version": 24, "entities": [] }"#.to_vec(),
        ),
        (PREFAB, prefab.to_string().into_bytes()),
        (MODEL, glb::glb(root, bytes)),
    ] {
        let path = project.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    project
}

fn rig_make(project: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(["rig", "make", PREFAB])
        .args(args)
        .current_dir(project)
        .output()
        .expect("the phi binary runs")
}

/// The bones of the parts of `PARTS`.
const BONES: &str = "Hips,Chest,Head";
const PARTS: [&str; 6] = [
    "--bones",
    BONES,
    "--layers",
    "enemy_parts",
    "--mask",
    "world",
];

fn succeeds(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn fails(output: &Output) -> String {
    assert!(!output.status.success(), "phi rig make did not fail");
    String::from_utf8(output.stderr.clone()).unwrap()
}

fn prefab_file(project: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(project.join(PREFAB)).unwrap()).unwrap()
}

fn written_rig(project: &Path) -> Value {
    prefab_file(project)["root"]["children"][0]["physics_rig"].clone()
}

fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| panic!("{value} is a number"))
}

fn assert_near(found: &Value, expected: f64) {
    let found = number(found);
    assert!(
        (found - expected).abs() < 1.0e-5,
        "{found} is not {expected}"
    );
}

fn assert_near_all(found: &Value, expected: &[f64]) {
    let found = found.as_array().unwrap();
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (found, &expected) in found.iter().zip(expected) {
        assert_near(found, expected);
    }
}

/// A capsule of the height and a tenth of it as radius, at 1000 kg per cubic metre.
fn capsule_mass(height: f64) -> f64 {
    let radius = height / 10.0;
    1000.0
        * (f64::from(PI) * radius * radius * (height - 2.0 * radius)
            + 4.0 / 3.0 * f64::from(PI) * radius.powi(3))
}

fn assert_capsule(part: &Value, bone: &str, height: f64) {
    assert_eq!(part["bone"], bone);
    let capsule = &part["shape"]["capsule"];
    assert_near(&capsule["height"], height);
    assert_near(&capsule["radius"], height / 10.0);
    assert_near_all(&part["offset"], &[0.0, height / 2.0, 0.0]);
    assert!(
        (part["mass"].as_f64().unwrap() - capsule_mass(height)).abs() < 1.0e-4,
        "{part}"
    );
}

fn assert_ball(part: &Value, swing: f64, twist: [f64; 2]) {
    let joint = &part["joint"];
    assert_eq!(joint["kind"], "ball", "{part}");
    assert_near(&joint["swing_degrees"], swing);
    assert_near_all(&joint["twist_degrees"], &twist);
}

#[test]
fn the_capsule_of_a_bone_reaches_its_child_farthest_along_y() {
    let project = project(
        "capsules",
        spine_model::spine_model(),
        &prefab(json!([body("Body")])),
    );
    succeeds(&rig_make(&project, &PARTS));
    let rig = written_rig(&project);
    assert_eq!(rig["layers"], json!(["enemy_parts"]));
    assert_eq!(rig["mask"], json!(["world"]));
    let parts = rig["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 3, "{rig}");
    assert_capsule(&parts[0], "Hips", 0.2);
    assert!(parts[0].get("joint").is_none(), "{rig}");
    // LeftArm is farther from Chest, but Head is farther along +Y.
    assert_capsule(&parts[1], "Chest", 0.3);
    assert_capsule(&parts[2], "Head", 0.2);
    for part in &parts[1..] {
        assert_ball(part, DEFAULT_SWING, DEFAULT_TWIST);
    }
}

#[test]
fn the_limits_contain_each_key_of_each_clip_with_the_bones_between_two_parts() {
    let project = project(
        "clips",
        spine_model::clip_model(),
        &prefab(json!([body("Body")])),
    );
    succeeds(&rig_make(&project, &PARTS));
    let rig = written_rig(&project);
    let parts = rig["parts"].as_array().unwrap();
    assert!(parts[0].get("joint").is_none(), "{rig}");
    // Spine turns Chest 35 degrees from Hips at its last key, and Turn twists Chest -30 degrees.
    // Each limit has 5 degrees more.
    assert_ball(&parts[1], 40.0, [-35.0, 5.0]);
    // The turn of Chest does not change the angle of Head from Chest.
    assert_ball(&parts[2], 55.0, [-5.0, 5.0]);
}

#[test]
fn the_angles_start_at_the_rest_pose_of_the_bones_between_two_parts() {
    let project = project(
        "bent_spine",
        spine_model::bent_spine_model(),
        &prefab(json!([body("Body")])),
    );
    let text = succeeds(&rig_make(
        &project,
        &[
            "--bones",
            "Hips,Chest",
            "--layers",
            "enemy_parts",
            "--mask",
            "world",
        ],
    ));
    assert!(
        text.contains("  Chest: x 0.0 to 20.0, y 0.0 to 0.0, z 0.0 to 0.0\n"),
        "{text}"
    );
    assert_ball(&written_rig(&project)["parts"][1], 25.0, [-5.0, 5.0]);
}

#[test]
fn the_command_prints_the_angles_of_each_part_around_each_axis() {
    let project = project(
        "angles",
        spine_model::clip_model(),
        &prefab(json!([body("Body")])),
    );
    assert_eq!(
        succeeds(&rig_make(&project, &PARTS)),
        format!(
            "The angles of each part from its rest pose in the clips, in degrees around x, y and \
             z of its bone:\n  Chest: x 0.0 to 35.0, y -30.0 to 0.0, z 0.0 to 0.0\n  Head: x 0.0 \
             to 0.0, y 0.0 to 0.0, z 0.0 to 50.0\nTo make a hinge of a part that turns around one \
             axis, change its joint by hand.\nWrote physics_rig with 3 parts onto Body in \
             {PREFAB}.\n"
        )
    );
}

#[test]
fn the_command_prints_the_default_limits_of_a_model_with_no_clips() {
    let project = project(
        "no_clips",
        spine_model::spine_model(),
        &prefab(json!([body("Body")])),
    );
    assert_eq!(
        succeeds(&rig_make(&project, &PARTS)),
        format!(
            "The model has no clips, so each ball has swing_degrees 45 and twist_degrees \
             [-30, 30].\nWrote physics_rig with 3 parts onto Body in {PREFAB}.\n"
        )
    );
}

#[test]
fn the_file_has_the_short_form_of_each_number() {
    let project = project(
        "numbers",
        spine_model::spine_model(),
        &prefab(json!([body("Body")])),
    );
    succeeds(&rig_make(&project, &PARTS));
    let text = fs::read_to_string(project.join(PREFAB)).unwrap();
    for line in ["\"linear_damping\": 0.4,", "\"angular_damping\": 1.7,"] {
        assert!(text.contains(line), "{line} is not in {text}");
    }
}

#[test]
fn the_mass_comes_from_the_size_in_the_world() {
    let mut node = body("Body");
    node["transform3d"] = json!({ "scale": [2, 2, 2] });
    let project = project("scaled", spine_model::spine_model(), &prefab(json!([node])));
    succeeds(&rig_make(
        &project,
        &[
            "--bones",
            "Hips",
            "--layers",
            "enemy_parts",
            "--mask",
            "world",
        ],
    ));
    let part = &written_rig(&project)["parts"][0];
    assert_near(&part["shape"]["capsule"]["height"], 0.2);
    assert!(
        (part["mass"].as_f64().unwrap() - 8.0 * capsule_mass(0.2)).abs() < 1.0e-3,
        "{part}"
    );
}

/// An asset server with the model of the project, ready.
fn model_server(project: &Path) -> AssetServer {
    let reader = MemoryReader::default();
    reader
        .insert(MODEL, fs::read(project.join(MODEL)).unwrap())
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    server
}

fn layers() -> CollisionLayerNames {
    CollisionLayerNames::new(vec!["world".into(), "enemy_parts".into()]).unwrap()
}

/// Spawns the prefab of the project as `instance` gives it.
fn spawn_project_prefab(world: &mut World, project: &Path) {
    let text = fs::read_to_string(project.join(PREFAB)).unwrap();
    let document: PrefabDocument = phi_scene::parse_prefab_json(text.as_bytes()).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), document)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    spawn_prefab(world, &library, &instance, None).expect("the prefab loads");
}

fn spawned_names(project: &Path) -> Vec<(String, bool, bool, bool)> {
    let mut world = World::new();
    world.insert_resource(model_server(project));
    world.insert_resource(layers());
    world.insert_resource(RagdollsEnabled);
    spawn_project_prefab(&mut world, project);
    let mut names: Vec<(String, bool, bool, bool)> = world
        .query::<Name>()
        .into_iter()
        .filter(|(_, name)| BONES.split(',').any(|bone| bone == name.0))
        .map(|(entity, name)| {
            (
                name.0.clone(),
                world.get_component::<Body>(entity).is_some(),
                world.get_component::<Collider3D>(entity).is_some(),
                world.get_component::<Joint>(entity).is_some(),
            )
        })
        .collect();
    names.sort();
    names
}

#[test]
fn the_written_rig_loads_with_the_checks_of_a_prefab() {
    let project = project(
        "loads",
        spine_model::spine_model(),
        &prefab(json!([body("Body")])),
    );
    succeeds(&rig_make(&project, &PARTS));
    assert_eq!(
        spawned_names(&project),
        vec![
            ("Chest".to_owned(), true, true, true),
            ("Head".to_owned(), true, true, true),
            ("Hips".to_owned(), true, true, false),
        ]
    );
}

#[test]
fn a_prefab_below_version_24_gets_the_steps_to_the_new_version() {
    for (version, more) in [
        (23, ""),
        (
            21,
            " Also move the clear_color of each texture_camera2d into clear, as \
             \"clear\": { \"color\": [...] }.",
        ),
    ] {
        let mut file = prefab(json!([body("Body")]));
        file["version"] = json!(version);
        let project = project(
            &format!("version_{version}"),
            spine_model::spine_model(),
            &file,
        );
        let error = fails(&rig_make(&project, &PARTS));
        assert_eq!(
            error,
            format!(
                "{PREFAB} has version {version}, and physics_rig needs version 24. Set \
                 \"version\": 24 in the file. A shape sprite with no image then fills a half size \
                 of 1, unless its shape_half_size is 0.82.{more}\n"
            )
        );
        assert_eq!(prefab_file(&project), file);
    }
}

#[test]
fn a_rig_that_exists_stays() {
    let mut node = body("Body");
    node["physics_rig"] = json!({ "layers": ["enemy_parts"], "mask": [], "parts": [] });
    let file = prefab(json!([node]));
    let project = project("existing", spine_model::spine_model(), &file);
    let error = fails(&rig_make(&project, &PARTS));
    assert_eq!(
        error,
        format!(
            "Body in {PREFAB} already has a physics_rig. phi rig make does not write over it.\n"
        )
    );
    assert_eq!(prefab_file(&project), file);
}

#[test]
fn a_wrong_bone_name_gives_the_nearest_bone() {
    let file = prefab(json!([body("Body")]));
    let project = project("wrong_bone", spine_model::spine_model(), &file);
    let error = fails(&rig_make(
        &project,
        &[
            "--bones",
            "Hips,Chets",
            "--layers",
            "enemy_parts",
            "--mask",
            "world",
        ],
    ));
    assert_eq!(
        error,
        format!("{MODEL} has no bone Chets. Did you mean Chest?\n")
    );
    assert_eq!(prefab_file(&project), file);
}

#[test]
fn a_bone_with_no_child_along_y_needs_its_part_by_hand() {
    let file = prefab(json!([body("Body")]));
    let project = project("no_child", spine_model::spine_model(), &file);
    let error = fails(&rig_make(
        &project,
        &[
            "--bones",
            "Hips,LeftArm",
            "--layers",
            "enemy_parts",
            "--mask",
            "world",
        ],
    ));
    assert_eq!(
        error,
        "LeftArm has no child bone along +Y, so its length is not known. Add its part by hand.\n"
    );
    assert_eq!(prefab_file(&project), file);
}

#[test]
fn a_prefab_with_two_models_needs_the_node() {
    let file = prefab(json!([body("Body"), body("Sword")]));
    let project = project("two_models", spine_model::spine_model(), &file);
    let error = fails(&rig_make(&project, &PARTS));
    assert_eq!(
        error,
        format!("{PREFAB} has more than one model node: Body, Sword. Give one with --node.\n")
    );
    assert_eq!(prefab_file(&project), file);

    let error = fails(&rig_make(
        &project,
        &[&PARTS[..], &["--node", "Swrod"]].concat(),
    ));
    assert_eq!(
        error,
        format!("{PREFAB} has no model node Swrod. Did you mean Sword?\n")
    );

    succeeds(&rig_make(
        &project,
        &[&PARTS[..], &["--node", "Sword"]].concat(),
    ));
    let children = &prefab_file(&project)["root"]["children"];
    assert!(children[0].get("physics_rig").is_none(), "{children}");
    assert_eq!(children[1]["physics_rig"]["parts"][0]["bone"], "Hips");
}

#[test]
fn two_model_nodes_with_the_name_of_the_node_are_an_error() {
    let file = prefab(json!([body("Body"), body("Body")]));
    let project = project("same_name", spine_model::spine_model(), &file);
    let error = fails(&rig_make(
        &project,
        &[&PARTS[..], &["--node", "Body"]].concat(),
    ));
    assert_eq!(
        error,
        format!(
            "{PREFAB} has more than one model node with the name Body: root.children[0], \
             root.children[1]\n"
        )
    );
    assert_eq!(prefab_file(&project), file);
}

#[test]
fn a_rig_with_no_joint_prints_no_limits() {
    let project = project(
        "one_part",
        spine_model::spine_model(),
        &prefab(json!([body("Body")])),
    );
    assert_eq!(
        succeeds(&rig_make(
            &project,
            &[
                "--bones",
                "Hips",
                "--layers",
                "enemy_parts",
                "--mask",
                "world"
            ],
        )),
        format!("Wrote physics_rig with 1 parts onto Body in {PREFAB}.\n")
    );
}

#[test]
fn an_unknown_layer_gives_the_error_of_the_load() {
    let file = prefab(json!([body("Body")]));
    let project = project("unknown_layer", spine_model::spine_model(), &file);
    let error = fails(&rig_make(
        &project,
        &[
            "--bones",
            "Hips",
            "--layers",
            "enemy_part",
            "--mask",
            "world",
        ],
    ));
    assert_eq!(
        error,
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.layers[0]: unknown collision layer \
             \"enemy_part\"\n"
        )
    );
    assert_eq!(prefab_file(&project), file);
}

#[test]
fn a_flag_that_is_not_complete_or_comes_two_times_gives_its_name() {
    let all = ["--bones", "Hips", "--layers", "parts", "--mask", "world"];
    for (more, line) in [
        (&["--node"][..], "flag \"--node\" needs a value.\n"),
        (&["--bones", "Chest"], "give --bones only one time\n"),
    ] {
        let output = rig_make(Path::new("."), &[&all[..], more].concat());
        assert_eq!(fails(&output), line, "{more:?}");
    }
}
