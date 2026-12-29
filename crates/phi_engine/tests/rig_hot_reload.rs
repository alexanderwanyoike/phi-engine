//! A saved prefab or scene changes the physics rigs of a running desktop game.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use phi_core::{App, Entity, Name};
use phi_engine::{LoadedProject, MANIFEST_FILE};
use phi_physics::PhysicsWorld3D;
use phi_scene::{
    apply_scene_command, spawn_prefab, Body, PhysicsRig, PrefabInstanceNode, PrefabLibrary,
};
use serde_json::{json, Value};
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::Layer;

const FRAME: f32 = 1.0 / 60.0;
const MODEL: &str = "assets/models/rig.glb";
const PREFAB: &str = "prefabs/enemy.pfb";

fn part(bone: &str, joint: bool) -> Value {
    let mut part = json!({ "bone": bone, "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 });
    if joint {
        part["joint"] = json!({ "kind": "ball" });
    }
    part
}

fn rig(parts: Vec<Value>) -> Value {
    json!({ "layers": ["parts"], "mask": ["world"], "parts": parts })
}

fn full_rig() -> Value {
    rig(vec![
        part("Hips", false),
        part("Chest", true),
        part("LeftArm", true),
    ])
}

fn prefab(rig: &Value) -> String {
    json!({ "version": 24, "root": { "name": "Enemy", "children": [
        { "name": "Body", "model": MODEL, "physics_rig": rig }
    ] } })
    .to_string()
}

fn scene(rig: &Value) -> String {
    json!({ "version": 24, "entities": [
        { "prefab": PREFAB, "name": "Enemy" },
        { "name": "Hero", "model": MODEL, "physics_rig": rig }
    ] })
    .to_string()
}

fn project() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    for dir in ["scenes", "prefabs", "assets/models"] {
        fs::create_dir_all(path.join(dir)).unwrap();
    }
    fs::write(
        path.join(MANIFEST_FILE),
        "[project]\nname = \"Rig reload\"\nentry_scene = \"scenes/main.scn\"\nscripts_entry = \
         \"scripts/index.ts\"\n[plugins]\nragdoll = true\n[physics]\nlayers = [\"parts\", \
         \"world\"]\n",
    )
    .unwrap();
    let (root, bytes) = rig::rig();
    fs::write(path.join(MODEL), glb::glb(root, bytes)).unwrap();
    fs::write(path.join(PREFAB), prefab(&full_rig())).unwrap();
    fs::write(path.join("scenes/main.scn"), scene(&full_rig())).unwrap();
    folder
}

fn start(project: &Path) -> App {
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    wait_for(&mut app, "the scene loads", |app| models(app).len() == 2);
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

/// The name of the parent of each live rig, and its number of parts.
fn models(app: &App) -> Vec<(Entity, usize)> {
    let mut models: Vec<(Entity, usize)> = app
        .world
        .query::<PhysicsRig>()
        .into_iter()
        .map(|(model, rig)| (model, rig.file.parts.len()))
        .collect();
    models.sort_unstable_by_key(|(model, _)| model.to_u64());
    models
}

fn parts_of(app: &App, name: &str) -> usize {
    let entity = named(app, name);
    let rigs = models(app);
    let model = if rigs.iter().any(|&(model, _)| model == entity) {
        entity
    } else {
        phi_scene::descendants(&app.world, entity)
            .into_iter()
            .find(|found| rigs.iter().any(|(model, _)| model == found))
            .unwrap()
    };
    rigs.into_iter()
        .find(|&(found, _)| found == model)
        .unwrap()
        .1
}

fn named(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap()
        .0
}

fn bodies(app: &App) -> usize {
    app.world
        .get_resource::<PhysicsWorld3D>()
        .unwrap()
        .counts()
        .bodies
}

fn library(app: &App) -> &PrefabLibrary {
    app.world.get_resource::<PrefabLibrary>().unwrap()
}

#[test]
fn a_saved_prefab_changes_its_live_models_and_the_next_spawn() {
    let project = project();
    let mut app = start(project.path());
    steps(&mut app, 3);
    let before = bodies(&app);
    assert_eq!(before, 6, "the parts of the enemy and of the hero");
    let revision = library(&app).revision();
    let two = rig(vec![part("Hips", false), part("Chest", true)]);
    fs::write(project.path().join(PREFAB), prefab(&two)).unwrap();
    wait_for(&mut app, "the live enemy gets the new rig", |app| {
        parts_of(app, "Enemy") == 2
    });
    assert_eq!(parts_of(&app, "Hero"), 3, "the scene model keeps its rig");
    let arms: Vec<bool> = app
        .world
        .query::<Name>()
        .into_iter()
        .filter(|(_, name)| name.0 == "LeftArm")
        .map(|(entity, _)| app.world.get_component::<Body>(entity).is_some())
        .collect();
    assert_eq!(arms.iter().filter(|&&body| body).count(), 1, "{arms:?}");
    steps(&mut app, 3);
    assert_eq!(bodies(&app), before - 1);
    assert_ne!(library(&app).revision(), revision);
    let library = library(&app).clone();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    let spawned = spawn_prefab(&mut app.world, &library, &instance, None).unwrap();
    let model = phi_scene::descendants(&app.world, spawned)
        .into_iter()
        .find(|&entity| app.world.get_component::<PhysicsRig>(entity).is_some())
        .unwrap();
    let rig = app.world.get_component::<PhysicsRig>(model).unwrap();
    assert_eq!(rig.file.parts.len(), 2);
}

#[test]
fn a_saved_scene_changes_the_rig_of_its_model() {
    let project = project();
    let mut app = start(project.path());
    let two = rig(vec![part("Hips", false), part("Chest", true)]);
    fs::write(project.path().join("scenes/main.scn"), scene(&two)).unwrap();
    wait_for(&mut app, "the hero gets the new rig", |app| {
        parts_of(app, "Hero") == 2
    });
    assert_eq!(parts_of(&app, "Enemy"), 3);
}

/// The text of each error of the rig reload.
#[derive(Clone, Default)]
struct RigErrors(Arc<Mutex<Vec<String>>>);

impl<S: Subscriber> Layer<S> for RigErrors {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let meta = event.metadata();
        if meta.level() == &Level::ERROR && meta.target() == "phi_engine::rig_files" {
            let mut message = Message(String::new());
            event.record(&mut message);
            self.0.lock().unwrap().push(message.0);
        }
    }
}

struct Message(String);

impl Visit for Message {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

fn steps(app: &mut App, count: usize) {
    for _ in 0..count {
        app.step_frames(1, FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_bad_rig_logs_its_field_and_keeps_the_last_good_rig() {
    let project = project();
    let mut app = start(project.path());
    let revision = library(&app).revision();
    let errors = RigErrors::default();
    let subscriber = tracing_subscriber::registry().with(errors.clone());
    phi_test_log::with_default(subscriber, || {
        let wrong = rig(vec![part("Hips", false), part("LeftArn", true)]);
        fs::write(project.path().join(PREFAB), prefab(&wrong)).unwrap();
        wait_for(&mut app, "the reload logs the error", |_| {
            !errors.0.lock().unwrap().is_empty()
        });
    });
    assert_eq!(
        *errors.0.lock().unwrap(),
        [
            "prefab prefabs/enemy.pfb: root.children[0].physics_rig.parts[1].bone: \
          assets/models/rig.glb has no bone LeftArn. Did you mean LeftArm?"
        ]
    );
    assert_eq!(parts_of(&app, "Enemy"), 3);
    assert_eq!(library(&app).revision(), revision);
}

#[test]
fn a_save_that_changes_no_rig_changes_nothing() {
    let project = project();
    let mut app = start(project.path());
    let revision = library(&app).revision();
    let mut same = serde_json::from_str::<Value>(&prefab(&full_rig())).unwrap();
    same["root"]["name"] = json!("Renamed");
    fs::write(project.path().join(PREFAB), same.to_string()).unwrap();
    steps(&mut app, 30);
    assert_eq!(parts_of(&app, "Enemy"), 3);
    assert_eq!(library(&app).revision(), revision);
}

#[test]
fn a_saved_rig_during_a_powered_ragdoll_leaves_no_body_or_joint_behind() {
    let project = project();
    let mut app = start(project.path());
    steps(&mut app, 3);
    let counts = app.world.get_resource::<PhysicsWorld3D>().unwrap().counts();
    let enemy = named(&app, "Enemy");
    let model = phi_scene::descendants(&app.world, enemy)
        .into_iter()
        .find(|&entity| app.world.get_component::<PhysicsRig>(entity).is_some())
        .unwrap();
    let command = json!({ "type": "start_ragdoll", "id": model.to_u64(), "strength": 0.5 });
    apply_scene_command(&mut app.world, serde_json::from_value(command).unwrap()).unwrap();
    steps(&mut app, 3);
    let powered = app.world.get_resource::<PhysicsWorld3D>().unwrap().counts();
    assert!(powered.bodies > counts.bodies, "{powered:?}");
    assert!(powered.joints > counts.joints, "{powered:?}");
    let two = rig(vec![part("Hips", false), part("Chest", true)]);
    fs::write(project.path().join(PREFAB), prefab(&two)).unwrap();
    wait_for(&mut app, "the live enemy gets the new rig", |app| {
        parts_of(app, "Enemy") == 2
    });
    steps(&mut app, 3);
    let after = app.world.get_resource::<PhysicsWorld3D>().unwrap().counts();
    assert_eq!(after.bodies, counts.bodies - 1);
    assert_eq!(
        after.joints, counts.joints,
        "an off rig has no joint in Rapier"
    );
}

fn file_error(app: &App, name: &str) -> Option<String> {
    let entity = named(app, name);
    let model = std::iter::once(entity)
        .chain(phi_scene::descendants(&app.world, entity))
        .find(|&entity| app.world.get_component::<PhysicsRig>(entity).is_some())
        .unwrap();
    phi_ragdoll::rig_report(&app.world, model.to_u64())
        .unwrap()
        .file_error
}

#[test]
fn the_last_reload_error_stays_on_the_live_rigs_of_the_file_until_a_good_save() {
    let project = project();
    let mut app = start(project.path());
    fs::write(project.path().join(PREFAB), "{ \"version\": 24, ").unwrap();
    wait_for(&mut app, "the enemy has the error", |app| {
        file_error(app, "Enemy").is_some()
    });
    let error = file_error(&app, "Enemy").unwrap();
    assert!(error.contains("prefabs/enemy.pfb"), "{error}");
    assert_eq!(
        file_error(&app, "Hero"),
        None,
        "the scene file has no error"
    );
    let two = rig(vec![part("Hips", false), part("Chest", true)]);
    fs::write(project.path().join(PREFAB), prefab(&two)).unwrap();
    wait_for(&mut app, "a good save removes the error", |app| {
        file_error(app, "Enemy").is_none()
    });
    assert_eq!(parts_of(&app, "Enemy"), 2);
}

#[test]
fn a_model_that_spawns_after_a_bad_save_has_the_error_of_its_file() {
    let project = project();
    let mut app = start(project.path());
    let wrong = rig(vec![part("Hips", false), part("LeftArn", true)]);
    fs::write(project.path().join(PREFAB), prefab(&wrong)).unwrap();
    wait_for(&mut app, "the enemy has the error", |app| {
        file_error(app, "Enemy").is_some()
    });
    let library = library(&app).clone();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    let spawned = spawn_prefab(&mut app.world, &library, &instance, None).unwrap();
    let model = phi_scene::descendants(&app.world, spawned)
        .into_iter()
        .find(|&entity| app.world.get_component::<PhysicsRig>(entity).is_some())
        .unwrap();
    let report = phi_ragdoll::rig_report(&app.world, model.to_u64()).unwrap();
    assert_eq!(report.file_error, file_error(&app, "Enemy"));
    assert_eq!(report.parts.len(), 3, "the last good rig");
}
