//! A saved scene changes the cloth of a running desktop game with the rule of HLDD 8.2, in a
//! project with the cloth plugin and no ragdoll plugin.

#[path = "../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_core::{App, Entity, Name, Transform3D};
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_scene::{rest_transform, ClipPose, ClothBody, RigCloth};
use serde_json::{json, Value};

const FRAME: f32 = 1.0 / 60.0;
const MODEL: &str = "assets/models/hero.glb";
const SCENE: &str = "scenes/main.scn";

fn tail(name: &str, tail: char) -> Value {
    json!({
        "name": name,
        "bones": cloth_character::tail_bones(tail, cloth_character::TAIL_ROWS),
        "columns": cloth_character::TAIL_COLUMNS,
        "pinned_rows": 3,
    })
}

fn scene(pieces: Vec<Value>) -> String {
    let rig = json!({ "layers": ["cloth"], "mask": [], "cloth": pieces });
    json!({ "version": 25, "entities": [{ "name": "Body", "model": MODEL, "physics_rig": rig }] })
        .to_string()
}

fn both_tails() -> Vec<Value> {
    vec![tail("tail_a", 'A'), tail("tail_b", 'B')]
}

fn project() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    for dir in ["scenes", "assets/models"] {
        fs::create_dir_all(path.join(dir)).unwrap();
    }
    fs::write(
        path.join(MANIFEST_FILE),
        "[project]\nname = \"Cloth reload\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \
         \"scripts/index.ts\"\n[plugins]\ncloth = true\n[physics]\nlayers = [\"world\", \
         \"cloth\"]\n",
    )
    .unwrap();
    fs::write(
        path.join(MODEL),
        cloth_character::cloth_character(cloth_character::TAIL_ROWS),
    )
    .unwrap();
    fs::write(path.join(SCENE), scene(both_tails())).unwrap();
    folder
}

fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    wait_for(&mut app, "both tails run", |app| {
        entries(app).is_some_and(|entries| entries.len() == 2)
    });
    app
}

fn wait_for(app: &mut App, description: &str, mut ready: impl FnMut(&App) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready(app) {
        assert!(Instant::now() < deadline, "{description}");
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn body(app: &App) -> Entity {
    let names = app.world.query::<Name>();
    let found = names.into_iter().find(|(_, name)| name.0 == "Body");
    found.unwrap().0
}

/// The name, the build and the damping of each entry.
fn entries(app: &App) -> Option<Vec<(String, u64, f32)>> {
    let body = app.world.get_component::<ClothBody>(body(app))?;
    let entries = body.pieces.iter();
    Some(
        entries
            .map(|entry| (entry.name.clone(), entry.build, entry.damping))
            .collect(),
    )
}

#[test]
fn a_saved_scene_restarts_the_piece_that_it_changes_and_keeps_the_other_piece() {
    let project = project();
    let mut app = start(project.path());
    let before = entries(&app).unwrap();
    let mut tail_b = tail("tail_b", 'B');
    tail_b["damping"] = json!(2);
    fs::write(
        project.path().join(SCENE),
        scene(vec![tail("tail_a", 'A'), tail_b]),
    )
    .unwrap();
    wait_for(&mut app, "tail_b gets the new damping", |app| {
        entries(app).is_some_and(|entries| entries.get(1).is_some_and(|entry| entry.2 == 2.0))
    });
    let after = entries(&app).unwrap();
    assert_eq!(after[0], before[0], "tail_a keeps its entry");
    assert!(after[1].1 > before[1].1, "tail_b starts again");
}

#[test]
fn a_saved_scene_with_no_piece_gives_its_bones_back_to_the_animation() {
    let project = project();
    let mut app = start(project.path());
    let model = body(&app);
    let tail_b = app.world.get_component::<RigCloth>(model).unwrap().pieces[1].clone();
    fs::write(project.path().join(SCENE), scene(vec![tail("tail_a", 'A')])).unwrap();
    wait_for(&mut app, "tail_b goes", |app| {
        entries(app).is_some_and(|entries| entries.len() == 1)
    });
    for &bone in &tail_b.bones[tail_b.pinned_bones()..] {
        assert!(app.world.get_component::<ClipPose>(bone).is_none());
        assert_eq!(
            app.world.get_component::<Transform3D>(bone).copied(),
            rest_transform(&app.world, bone),
            "the animation owns the bone again"
        );
    }
}

#[cfg(feature = "live_tools")]
#[test]
fn cloth_state_gives_the_error_of_a_bad_save_in_a_project_with_only_cloth() {
    use phi_engine::rpc::{ProjectFolder, RpcDispatcher};

    let project = project();
    let mut app = start(project.path());
    let id = body(&app).to_u64();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(project.path().to_owned()));
    let mut state = |app: &mut App| {
        rpc.dispatch(app, "cloth.state", json!({ "id": id }))
            .unwrap()
    };
    fs::write(project.path().join(SCENE), "{ \"version\": 25, ").unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let error = loop {
        if let Some(error) = state(&mut app)["file_error"].as_str() {
            break error.to_owned();
        }
        assert!(Instant::now() < deadline, "the cloth has the error");
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(error.starts_with("scenes/main.scn: "), "{error}");
    assert_eq!(entries(&app).unwrap().len(), 2, "the last good rig stays");
}
