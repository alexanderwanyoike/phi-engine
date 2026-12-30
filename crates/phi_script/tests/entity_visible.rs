//! `entity.visible` and `entity.isVisibleInTree` of the scripts, and `Hidden` in Rust.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D};
use phi_scene::{
    apply_scene_command, set_parent, Hidden, KeepTransform, PrefabDocument, PrefabLibrary,
    SceneCommand, ScenePlugin, ScriptAttachment, ScriptComponents, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const LAMP: &str = r#"{ "version": 26, "root": {
    "name": "lamp", "hidden": true,
    "children": [{ "name": "leaf", "hidden": true }]
} }"#;
const PLAIN: &str = r#"{ "version": 26, "root": { "name": "plain" } }"#;

fn prefab_library(path: &str, file: &str) -> PrefabLibrary {
    let prefab: PrefabDocument = serde_json::from_str(file).unwrap();
    PrefabLibrary::new(BTreeMap::from([(path.to_owned(), prefab)])).unwrap()
}

fn start(entry: &str, component: &str) -> (App, Entity) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/entity_visible");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            fixtures.join(entry),
        )));
    app.world
        .insert_resource(prefab_library("prefabs/lamp.pfb", LAMP));
    let actor = app.world.spawn();
    app.world.insert_component(actor, Transform2D::default());
    let script = ScriptAttachment {
        component: component.to_owned(),
        props: serde_json::Map::new(),
    };
    app.world
        .insert_component(actor, ScriptComponents(vec![script]));
    (app, actor)
}

fn step(app: &mut App) {
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(last_error(app), None);
}

fn last_error(app: &App) -> Option<&str> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
}

fn add_named(app: &mut App, name: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_owned()));
    app.world.insert_component(entity, Transform2D::default());
    entity
}

fn is_hidden(app: &App, entity: Entity) -> bool {
    app.world.get_component::<Hidden>(entity).is_some()
}

fn hidden_names(app: &App) -> Vec<String> {
    let mut names: Vec<String> = app
        .world
        .query::<Name>()
        .into_iter()
        .filter(|(entity, _)| is_hidden(app, *entity))
        .map(|(_, name)| name.0.clone())
        .collect();
    names.sort();
    names
}

fn transform(app: &mut App, entity: Entity) -> &mut Transform2D {
    app.world.get_component_mut::<Transform2D>(entity).unwrap()
}

/// The `visible` and `isVisibleInTree` that `VisibleReporter` read.
fn reported(app: &mut App, reporter: Entity) -> (bool, bool) {
    let position = transform(app, reporter).position;
    assert!(position.x != 0.0, "the reporter read no target");
    (position.x > 0.0, position.y > 0.0)
}

fn scene_update(app: &mut App, entity: Entity, hidden: bool) {
    let command = serde_json::json!({ "id": entity.to_u64(), "hidden": hidden });
    let args = serde_json::from_value(command).unwrap();
    apply_scene_command(&mut app.world, SceneCommand::UpdateEntity(args)).unwrap();
}

#[test]
fn a_script_adds_and_removes_hidden() {
    let (mut app, actor) = start("index.ts", "HideOnSignal");
    step(&mut app);
    assert!(!is_hidden(&app, actor));

    transform(&mut app, actor).z = 1.0;
    step(&mut app);
    assert!(is_hidden(&app, actor));

    transform(&mut app, actor).z = 0.0;
    step(&mut app);
    assert!(!is_hidden(&app, actor));
}

#[test]
fn the_scripts_see_hidden_of_a_new_entity_and_each_change_of_a_tool() {
    let (mut app, reporter) = start("index.ts", "VisibleReporter");
    let parent = add_named(&mut app, "parent");
    let target = add_named(&mut app, "target");
    set_parent(&mut app.world, target, Some(parent), KeepTransform::Local).unwrap();
    app.world.insert_component(target, Hidden);
    step(&mut app);
    assert_eq!(reported(&mut app, reporter), (false, false));

    scene_update(&mut app, target, false);
    step(&mut app);
    assert_eq!(reported(&mut app, reporter), (true, true));

    scene_update(&mut app, parent, true);
    step(&mut app);
    assert_eq!(reported(&mut app, reporter), (true, false));

    app.world.remove_component::<Hidden>(parent);
    step(&mut app);
    assert_eq!(reported(&mut app, reporter), (true, true));
}

#[test]
fn a_script_shows_its_entity_again_after_a_tool_hides_it() {
    let (mut app, actor) = start("index.ts", "KeepVisible");
    step(&mut app);

    scene_update(&mut app, actor, true);
    step(&mut app);

    assert!(!is_hidden(&app, actor));
}

#[test]
fn a_failed_step_keeps_the_write_of_visible() {
    let (mut app, actor) = start("index.ts", "HideAndThrow");
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");

    app.step_frames(1, 1.0 / 60.0);

    assert!(is_hidden(&app, actor));
}

#[test]
fn a_failed_comparison_keeps_the_write_of_visible() {
    let (mut app, actor) = start("index.ts", "HideAndBreakComparison");
    app.world.insert_component(actor, Sprite2D::default());
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the comparison did not fail");
    assert!(!is_hidden(&app, actor));

    app.step_frames(1, 1.0 / 60.0);

    assert!(is_hidden(&app, actor));
}

#[test]
fn is_visible_in_tree_reads_the_script_tree_of_the_same_phase() {
    let (mut app, actor) = start("index.ts", "ReadVisibleTree");
    step(&mut app);
    assert_eq!(transform(&mut app, actor).z, 1.0);
}

#[test]
fn a_spawn_takes_visible_and_a_later_write_in_the_same_phase_wins() {
    let (mut app, _) = start("index.ts", "SpawnHidden");
    step(&mut app);
    step(&mut app);
    assert_eq!(
        hidden_names(&app),
        ["hidden", "hidden child", "hidden later"]
    );
}

#[test]
fn a_prefab_spawn_keeps_hidden_of_the_file_unless_the_script_changes_it() {
    let (mut app, _) = start("index.ts", "PrefabVisibility");
    step(&mut app);
    step(&mut app);
    let hidden: Vec<bool> = ["kept", "shown", "shown later"]
        .map(|name| {
            let (root, _) = app
                .world
                .query::<Name>()
                .into_iter()
                .find(|(_, value)| value.0 == name)
                .unwrap();
            let leaf = phi_scene::descendants(&app.world, root)[0];
            [is_hidden(&app, root), is_hidden(&app, leaf)]
        })
        .concat();
    assert_eq!(hidden, [true, true, false, false, false, true]);
}

#[test]
fn a_wrong_write_of_visible_throws_and_changes_nothing() {
    let text = phi_test_log::log_text(|| {
        let (mut app, _) = start("index.ts", "RefuseWrites");
        step(&mut app);
    });
    for line in [
        "TypeError: entity.visible needs true or false. It got 0.",
        "TypeError: entity.visible needs true or false. It got undefined.",
        "TypeError: entity.visible needs true or false. It got null.",
        "TypeError: entity.visible needs true or false. It got \"no\".",
        "TypeError: entity.visible needs true or false. It got 1.",
        "TypeError: spawnPrefab: options.visible needs true or false. It got \"yes\".",
        "still visible: true, entities: 2",
        "Error: entity.visible: entity ID does not exist or was despawned. Use a live entity, such as this.entity.",
    ] {
        assert!(text.contains(line), "no `{line}` in:\n{text}");
    }
}

#[test]
fn a_game_with_no_hidden_sends_no_hidden() {
    let (mut app, actor) = start("noHidden.ts", "ChangeWithNoHidden");
    app.world
        .insert_resource(prefab_library("prefabs/plain.pfb", PLAIN));
    for _ in 0..3 {
        // Rust sends the change of a tool in `entity_updates`.
        transform(&mut app, actor).position.y += 1.0;
        step(&mut app);
    }
}
