#[path = "support/reload.rs"]
mod reload;

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use phi_core::{App, Entity, Name, Tag, Transform2D, Transform3D, Vec2, Vec3};
use phi_scene::{
    Body, ChildOf, Collider3D, PrefabDocument, PrefabInstance, PrefabLibrary, ScenePlugin,
    ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const PREFAB: &str = include_str!("fixtures/prefab_spawn/room.pfb");

fn fixture(folder: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(folder)
        .join("index.ts")
}

fn start(entry: PathBuf, component: &str) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    app.world.insert_resource(
        PrefabLibrary::new(BTreeMap::from([(
            "prefabs/room.pfb".into(),
            serde_json::from_str::<PrefabDocument>(PREFAB).unwrap(),
        )]))
        .unwrap(),
    );
    let actor = app.world.spawn();
    app.world.insert_component(actor, Transform2D::default());
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: component.into(),
            props: serde_json::Map::new(),
        }]),
    );
    (app, actor)
}

fn runtime(app: &App) -> &ScriptRuntime {
    app.world.get_resource::<ScriptRuntime>().unwrap()
}

fn named(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, value)| value.0 == name)
        .unwrap()
        .0
}

#[test]
fn a_script_reads_physics_on_a_spawned_prefab_in_the_same_step() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "PhysicsPrefab");
    app.world.insert_resource(
        PrefabLibrary::new(BTreeMap::from([(
            "prefabs/room.pfb".into(),
            serde_json::from_str::<PrefabDocument>(include_str!(
                "fixtures/prefab_spawn/physics.pfb"
            ))
            .unwrap(),
        )]))
        .unwrap(),
    );
    app.tick(0.0);
    assert_eq!(runtime(&app).first_error(), None);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(actor)
            .unwrap()
            .position
            .x,
        1.0
    );
    let root = named(&app, "body");
    let child = named(&app, "collider");
    assert!(app.world.get_component::<Body>(root).is_some());
    assert!(app.world.get_component::<Collider3D>(root).is_some());
    assert!(app.world.get_component::<Collider3D>(child).unwrap().sensor);
}

#[test]
fn a_script_places_the_prefab_tree_and_reads_its_components_in_the_same_step() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "BuildPrefab");
    app.tick(0.0);
    assert_eq!(runtime(&app).first_error(), None);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    let root = named(&app, "instance");
    let leaf = named(&app, "leaf");
    assert_eq!(
        app.world.get_component::<ChildOf>(root).unwrap().parent(),
        actor
    );
    assert_eq!(
        app.world.get_component::<ChildOf>(leaf).unwrap().parent(),
        root
    );
    assert_eq!(
        app.world
            .get_component::<PrefabInstance>(root)
            .unwrap()
            .path,
        "prefabs/room.pfb"
    );
    assert_eq!(app.world.get_component::<Tag>(root).unwrap().0, "level");
    let transform = app.world.get_component::<Transform2D>(root).unwrap();
    assert_eq!(transform.position, Vec2::new(9.0, 2.0));
    assert_eq!(transform.scale, Vec2::new(2.0, 3.0));
    assert_eq!(transform.rotation, 0.5);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(root)
            .unwrap()
            .position,
        Vec3::new(4.0, 10.0, 6.0)
    );
    assert_eq!(
        app.world
            .get_component::<Transform2D>(leaf)
            .unwrap()
            .position
            .x,
        7.0
    );
    assert_eq!(
        app.world.get_component::<ScriptComponents>(leaf).unwrap().0[0].props["value"],
        42
    );
    app.tick(0.0);
    assert_eq!(runtime(&app).first_error(), None);
}

#[test]
fn an_unlisted_path_throws_without_adding_a_copy() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "RejectPrefab");
    app.tick(0.0);
    assert_eq!(runtime(&app).first_error(), None);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    assert_eq!(app.world.query::<PrefabInstance>().len(), 0);
}

#[test]
fn the_prefab_list_and_pending_command_repeat_after_a_failed_step() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "RetryPrefab");
    app.tick(0.0);
    assert!(runtime(&app)
        .first_error()
        .unwrap()
        .contains("retry the prefab step"));
    assert_eq!(app.world.query::<PrefabInstance>().len(), 0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    assert_eq!(app.world.query::<PrefabInstance>().len(), 1);
    app.tick(0.0);
    assert_eq!(app.world.query::<PrefabInstance>().len(), 1);
}

#[test]
fn a_reload_resends_the_library_to_a_new_script_session() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("prefab-reload/index.ts");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("import {:?};\n", fixture("prefab_spawn"))).unwrap();
    let (mut app, _) = start(path.clone(), "BuildPrefab");
    app.tick(0.0);
    let old = named(&app, "instance");
    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
    reload::wait(&mut app);
    app.tick(0.0);
    assert_eq!(runtime(&app).reload_count, 2);
    assert_eq!(runtime(&app).first_error(), None);
    assert!(!app.world.is_alive(old));
    assert_eq!(app.world.query::<PrefabInstance>().len(), 1);
}

#[test]
fn the_wrong_local_id_count_refuses_the_command_without_spawning() {
    let (mut app, _) = start(fixture("bad_prefab_ids"), "unused");
    app.tick(0.0);
    assert!(
        runtime(&app)
            .first_error()
            .unwrap()
            .contains("needs 2 local IDs"),
        "{:?}",
        runtime(&app).first_error()
    );
    assert_eq!(app.world.query::<PrefabInstance>().len(), 0);
}

#[test]
fn two_instances_have_separate_script_component_props() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "SeparateProps");
    app.tick(0.0);
    assert_eq!(runtime(&app).first_error(), None);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    assert_eq!(app.world.query::<PrefabInstance>().len(), 2);
}

#[test]
fn a_transform_option_can_be_a_transform_instance_with_a_rotation() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "OverrideRotation");
    app.tick(0.0);
    assert_eq!(runtime(&app).first_error(), None);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    let root = named(&app, "room");
    let transform = app.world.get_component::<Transform3D>(root).unwrap();
    assert_eq!(transform.position.x, 11.0);
    assert!((transform.rotation.y - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.00001);
}

#[test]
fn removing_the_parent_of_a_pending_prefab_retires_all_of_its_unborn_entities() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "CancelPendingPrefab");
    let parent = app.world.spawn();
    app.world.insert_component(parent, Name("old".into()));
    app.world.insert_component(parent, Transform2D::default());
    app.tick(0.0);
    assert!(runtime(&app)
        .first_error()
        .unwrap()
        .contains("retry after making a prefab"));
    app.world.despawn(parent);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    assert_eq!(app.world.query::<PrefabInstance>().len(), 0);
}

#[test]
fn removing_a_pending_childs_optimistic_parent_preserves_the_prefab_copy() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "KeepPendingPrefab");
    let old = app.world.spawn();
    app.world.insert_component(old, Name("old".into()));
    app.world.insert_component(old, Transform2D::default());
    app.tick(0.0);
    assert!(runtime(&app)
        .first_error()
        .unwrap()
        .contains("retry the moved prefab child"));
    app.world.despawn(old);
    app.tick(0.0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    let room = named(&app, "room");
    let leaf = named(&app, "leaf");
    assert_eq!(
        app.world.get_component::<ChildOf>(leaf).unwrap().parent(),
        room
    );
}

#[test]
fn wrong_prefab_transform_values_fail_at_the_call_without_stopping_a_valid_spawn() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "RejectPrefabOptions");
    app.tick(0.0);
    assert_eq!(runtime(&app).first_error(), None);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    assert_eq!(app.world.query::<PrefabInstance>().len(), 1);
}

#[test]
fn a_live_child_recovers_its_accepted_parent_after_a_pending_prefab_is_canceled() {
    let (mut app, actor) = start(fixture("prefab_spawn"), "RestoreExistingChild");
    let old = app.world.spawn();
    app.world.insert_component(old, Name("old".into()));
    app.world.insert_component(old, Transform2D::default());
    let child = app.world.spawn();
    app.world
        .insert_component(child, Name("existing child".into()));
    phi_scene::set_parent(
        &mut app.world,
        child,
        Some(actor),
        phi_scene::KeepTransform::Local,
    )
    .unwrap();
    app.tick(0.0);
    assert!(runtime(&app)
        .first_error()
        .unwrap()
        .contains("retry the existing child"));
    app.world.despawn(old);
    app.tick(0.0);
    assert!(runtime(&app)
        .last_error()
        .unwrap()
        .contains("does not exist or was despawned"));
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(actor).unwrap().z,
        1.0
    );
    assert!(app.world.is_alive(child));
    assert_eq!(
        app.world.get_component::<ChildOf>(child).unwrap().parent(),
        actor
    );
    assert_eq!(app.world.query::<PrefabInstance>().len(), 0);
}
