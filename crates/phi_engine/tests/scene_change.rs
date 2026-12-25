//! Tests that a scene change removes the old scene, starts the new scene and keeps the settings
//! of the player.

use std::path::Path;

use phi_core::{App, Entity, Name, PauseReason, Time, Transform2D, Vec2};
use phi_engine::LoadedProject;
use phi_input::InputState;
use phi_scene::{PostProcessSettings, ScriptAttachment, ScriptComponents};
use phi_script::ScriptRuntime;
use phi_ui::{UiTree, UiViewport};
use serde_json::Value;

const FRAME: f32 = 1.0 / 60.0;

/// Five counted components start in the first scene: two on the switch, one after the
/// thrower on its entity, one on an entity without a switch, and one on the entity that the
/// switch spawns.
const FIRST_SCENE_COMPONENTS: f32 = 5.0;

const FIRST_SCENE: [&str; 7] = [
    "Dropper", "Keeper", "Plain", "Spawned", "Static", "Switch", "Thrower",
];

const SECOND_SCENE: [&str; 2] = ["Report", "Watcher"];

fn start() -> App {
    start_with(|_| {})
}

/// Starts the first scene after `change` changes it.
fn start_with(change: impl FnOnce(&mut App)) -> App {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change");
    let mut app = LoadedProject::load(project)
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads");
    change(&mut app);
    app.startup();
    run(&mut app, 2);
    app
}

/// Starts the first scene with another path for the scene that the switch changes to.
fn start_with_next(next: &str) -> App {
    start_with(|app| set_property(app, "Switch", "SceneSwitch", "next", Value::from(next)))
}

fn set_property(app: &mut App, name: &str, component: &str, property: &str, value: Value) {
    let found = entity(app, name).expect("the first scene has the entity");
    let scripts = app
        .world
        .get_component_mut::<ScriptComponents>(found)
        .unwrap();
    for script in &mut scripts.0 {
        if script.component == component {
            script.props.insert(property.into(), value.clone());
        }
    }
}

/// Runs the frames and fails on a script error.
fn run(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.tick(FRAME);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
    }
}

/// Presses the action of the switch for one frame.
fn press_next(app: &mut App) {
    for held in [true, false] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_synthetic_action("next", held);
        app.tick(FRAME);
    }
}

fn entity(app: &App, name: &str) -> Option<Entity> {
    app.world
        .query::<Name>()
        .into_iter()
        .find_map(|(entity, found)| (found.0 == name).then_some(entity))
}

fn names(app: &App) -> Vec<String> {
    let mut names: Vec<String> = app
        .world
        .query::<Name>()
        .into_iter()
        .map(|(_, name)| name.0.clone())
        .collect();
    names.sort();
    names
}

fn layers(app: &App) -> usize {
    app.world.get_resource::<UiTree>().unwrap().layers().count()
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.last_error().map(str::to_owned)
}

/// The number of counted components that got onDestroy() exactly once in x, and the number of
/// counted components that started in y.
fn report(app: &App) -> Vec2 {
    let report = entity(app, "Report").expect("the second scene started");
    app.world
        .get_component::<Transform2D>(report)
        .unwrap()
        .position
}

#[test]
fn a_scene_change_removes_the_old_scene_and_starts_the_new_scene() {
    let mut app = start();
    assert_eq!(names(&app), FIRST_SCENE);
    assert_eq!(layers(&app), 1);

    press_next(&mut app);
    run(&mut app, 2);

    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(app.world.entities().len(), 2);
    assert_eq!(
        layers(&app),
        1,
        "only the layer of the second scene is on the screen"
    );
    run(&mut app, 3);
    assert_eq!(
        report(&app),
        Vec2::new(FIRST_SCENE_COMPONENTS, FIRST_SCENE_COMPONENTS + 1.0),
        "each component of the first scene got onDestroy() once, and the new component got none"
    );
}

#[test]
fn the_first_frame_of_the_new_scene_shows_its_interface() {
    let mut app = start();
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("next", true);

    for _ in 0..3 {
        app.tick(FRAME);
        if entity(&app, "Report").is_some() {
            assert_eq!(
                layers(&app),
                1,
                "the components of the new scene started in the frame that shows it"
            );
            return;
        }
        assert_eq!(layers(&app), 1, "the old scene shows its interface");
    }
    panic!("the second scene did not start");
}

#[test]
fn an_on_destroy_that_throws_does_not_stop_the_other_on_destroy_calls() {
    // The thrower is the first entity, and a counted component comes after it on its entity.
    let mut app = start_with(|app| set_property(app, "Thrower", "Thrower", "throws", true.into()));

    press_next(&mut app);
    for _ in 0..3 {
        app.tick(FRAME);
    }

    let error = script_error(&app).expect("the scene end gives the error");
    assert!(error.contains("Thrower onDestroy failed"), "{error}");
    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(
        report(&app),
        Vec2::new(FIRST_SCENE_COMPONENTS, FIRST_SCENE_COMPONENTS + 1.0),
        "each other component of the first scene got onDestroy() once"
    );
}

#[test]
fn a_failed_scene_end_still_removes_each_old_entity_from_the_scripts() {
    let mut app = start_with(|app| {
        let keeper = entity(app, "Keeper").unwrap();
        let scripts = app.world.get_component_mut::<ScriptComponents>(keeper);
        scripts.unwrap().0.push(ScriptAttachment {
            component: "EndStepFailure".into(),
            props: Default::default(),
        });
        // Its onDestroy() asks for the first scene again.
        let back = entity(app, "Static").unwrap();
        app.world.despawn(back);
    });
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("next", true);
    app.tick(FRAME);
    // Only the failed end step gets the news that another tool removed this entity.
    let plain = entity(&app, "Plain").expect("the first scene still runs");
    app.world.despawn(plain);
    app.tick(FRAME);
    assert!(script_error(&app).is_some(), "the end step failed");
    app.tick(FRAME);
    app.tick(FRAME);

    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(
        report(&app),
        Vec2::new(FIRST_SCENE_COMPONENTS, FIRST_SCENE_COMPONENTS + 1.0),
        "each component of the first scene got onDestroy() once"
    );
}

#[test]
fn an_entity_that_an_on_destroy_destroys_at_the_end_of_a_scene_gets_on_destroy_once() {
    // The keeper comes before the entity that it destroys.
    let mut app =
        start_with(|app| set_property(app, "Keeper", "MinionKeeper", "active", true.into()));

    press_next(&mut app);
    run(&mut app, 3);

    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(
        report(&app),
        Vec2::new(FIRST_SCENE_COMPONENTS, FIRST_SCENE_COMPONENTS + 1.0)
    );
}

#[test]
fn an_entity_that_an_on_destroy_spawns_at_the_end_of_a_scene_never_starts() {
    let mut app =
        start_with(|app| set_property(app, "Dropper", "LootDropper", "active", true.into()));

    press_next(&mut app);
    run(&mut app, 3);

    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(
        report(&app),
        Vec2::new(FIRST_SCENE_COMPONENTS, FIRST_SCENE_COMPONENTS + 1.0),
        "the counted component of the loot got no onDestroy()"
    );
}

#[test]
fn a_scene_change_in_on_destroy_at_the_end_of_a_scene_does_nothing() {
    let mut app = start();

    press_next(&mut app);
    run(&mut app, 3);

    assert_eq!(names(&app), SECOND_SCENE);
}

#[test]
fn a_scene_change_keeps_the_settings_and_the_input_map() {
    let mut app = start();
    app.world
        .get_resource_mut::<UiViewport>()
        .unwrap()
        .text_scale = 2.0;
    let input_map = serde_json::to_value(&app.world.get_resource::<InputState>().unwrap().map)
        .expect("the input map serializes");

    press_next(&mut app);
    run(&mut app, 2);

    assert_eq!(names(&app), SECOND_SCENE);
    let viewport = app.world.get_resource::<UiViewport>().unwrap();
    assert_eq!(viewport.text_scale, 2.0);
    let input = app.world.get_resource::<InputState>().unwrap();
    assert_eq!(serde_json::to_value(&input.map).unwrap(), input_map);
}

#[test]
fn a_text_scale_that_a_script_sets_stays_after_its_scene_change() {
    let mut app = start_with(|app| {
        set_property(app, "Switch", "SceneSwitch", "textScale", Value::from(1.5));
    });

    press_next(&mut app);
    run(&mut app, 2);

    assert_eq!(names(&app), SECOND_SCENE);
    let viewport = app.world.get_resource::<UiViewport>().unwrap();
    assert_eq!(viewport.text_scale, 1.5);
    let report = entity(&app, "Report").unwrap();
    let transform = app.world.get_component::<Transform2D>(report).unwrap();
    assert_eq!(transform.z, 1.5, "Settings.textScale in the new scene");
}

#[test]
fn a_scene_keeps_its_tonemap_unless_the_manifest_sets_it() {
    use phi_scene::SceneDocument;
    use phi_script::ScriptSource;
    use std::collections::BTreeMap;

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change");
    let manifest = std::fs::read_to_string(fixture.join("phi.toml")).unwrap();
    let scenes = BTreeMap::from([
        (
            "scenes/first.scn".to_string(),
            phi_scene::Tonemap::PbrNeutral,
        ),
        (
            "scenes/second.scn".to_string(),
            phi_scene::Tonemap::TonyMcMapface,
        ),
    ])
    .into_iter()
    .map(|(path, choice)| {
        let mut scene: SceneDocument =
            serde_json::from_str(&std::fs::read_to_string(fixture.join(&path)).unwrap()).unwrap();
        scene.post_process.tonemap = choice;
        (path, serde_json::to_string(&scene).unwrap())
    })
    .collect::<BTreeMap<_, _>>();

    for (manifest, choices) in [
        (
            manifest.replace(
                "bloom_enabled = false\nbloom_threshold = 1.0\nbloom_intensity = 0.7\nbloom_knee = 0.3\nexposure = 1.4\n",
                "",
            ).replace("vibrance = 0.0\ncontrast = 1.0\n", ""),
            [phi_scene::Tonemap::PbrNeutral, phi_scene::Tonemap::TonyMcMapface],
        ),
        (
            manifest.clone(),
            [
                phi_scene::Tonemap::PbrNeutral,
                phi_scene::Tonemap::TonyMcMapface,
            ],
        ),
        (
            manifest.replace(
                "contrast = 1.0",
                r#"contrast = 1.0
tonemap = "aces""#,
            ),
            [phi_scene::Tonemap::Aces; 2],
        ),
    ] {
        let project = LoadedProject::from_sources(
            &manifest,
            scenes.clone(),
            BTreeMap::new(),
            BTreeMap::new(),
            ScriptSource::Watched(fixture.join("scripts/index.ts")),
        )
        .unwrap();
        let mut app = project.build_app(true).unwrap();
        app.startup();
        run(&mut app, 2);
        for (index, choice) in choices.into_iter().enumerate() {
            let settings = app.world.get_resource::<PostProcessSettings>().unwrap();
            assert_eq!(settings.tonemap, choice);
            assert_eq!(
                settings.saturation, 0.5,
                "the manifest still sets the older fields"
            );
            if index == 0 {
                press_next(&mut app);
                assert_eq!(names(&app), SECOND_SCENE);
            }
        }
    }
}

#[test]
fn a_scene_keeps_its_vignette_unless_the_manifest_sets_it() {
    use phi_scene::SceneDocument;
    use phi_script::ScriptSource;
    use std::collections::BTreeMap;

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change");
    let manifest = std::fs::read_to_string(fixture.join("phi.toml")).unwrap();
    let scenes = BTreeMap::from([
        ("scenes/first.scn".to_string(), 0.0),
        ("scenes/second.scn".to_string(), 0.6),
    ])
    .into_iter()
    .map(|(path, choice)| {
        let mut scene: SceneDocument =
            serde_json::from_str(&std::fs::read_to_string(fixture.join(&path)).unwrap()).unwrap();
        scene.post_process.vignette = choice;
        (path, serde_json::to_string(&scene).unwrap())
    })
    .collect::<BTreeMap<_, _>>();

    for (manifest, choices) in [
        (manifest.clone(), [0.0, 0.6]),
        (
            manifest.replace(
                "contrast = 1.0",
                r#"contrast = 1.0
vignette = 0.3"#,
            ),
            [0.3; 2],
        ),
    ] {
        let project = LoadedProject::from_sources(
            &manifest,
            scenes.clone(),
            BTreeMap::new(),
            BTreeMap::new(),
            ScriptSource::Watched(fixture.join("scripts/index.ts")),
        )
        .unwrap();
        let mut app = project.build_app(true).unwrap();
        app.startup();
        run(&mut app, 2);
        for (index, choice) in choices.into_iter().enumerate() {
            let settings = app.world.get_resource::<PostProcessSettings>().unwrap();
            assert_eq!(settings.vignette, choice);
            assert_eq!(
                settings.saturation, 0.5,
                "the manifest still sets the older fields"
            );
            if index == 0 {
                press_next(&mut app);
                assert_eq!(names(&app), SECOND_SCENE);
            }
        }
    }
}

#[test]
fn a_scene_change_keeps_the_post_process_of_phi_toml() {
    let mut app = start();
    let project_post_process = *app.world.get_resource::<PostProcessSettings>().unwrap();
    assert_eq!(project_post_process.saturation, 0.5);

    press_next(&mut app);

    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(
        *app.world.get_resource::<PostProcessSettings>().unwrap(),
        project_post_process
    );
}

#[test]
fn a_scene_change_ends_a_pause_of_the_game() {
    let mut app = start();
    app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Game);

    press_next(&mut app);

    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(app.world.get_resource::<Time>().unwrap().paused, None);
}

#[test]
fn a_scene_change_keeps_the_focus_pause_of_the_window() {
    let mut app = start();
    app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Focus);

    press_next(&mut app);

    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(
        app.world.get_resource::<Time>().unwrap().paused,
        Some(PauseReason::Focus)
    );
}

#[test]
fn a_path_outside_the_project_gives_an_error_and_keeps_the_scene() {
    for path in ["../scene_change/scenes/second.scn", "/etc/hostname"] {
        let mut app = start_with_next(path);

        press_next(&mut app);

        let error = script_error(&app).expect("the scene change gives an error");
        assert!(error.contains("is not a path in the project"), "{error}");
        assert_eq!(names(&app), FIRST_SCENE);
        assert_eq!(layers(&app), 1);
    }
}

#[test]
fn a_path_without_a_scene_gives_an_error_and_keeps_the_scene() {
    let mut app = start_with_next("scenes/missing.scn");

    press_next(&mut app);

    let error = script_error(&app).expect("the scene change gives an error");
    assert!(
        error.contains("the project has no scene file scenes/missing.scn"),
        "{error}"
    );
    assert_eq!(names(&app), FIRST_SCENE);
}

#[test]
fn a_scene_change_waits_for_a_held_asset_before_the_first_fixed_step() {
    use phi_asset::{
        AssetError, AssetLoader, AssetPath, AssetServer, DependencyBytes, FileReader, LoadContext,
        ReadResult,
    };
    use phi_core::Stage;
    use std::cell::Cell;
    use std::rc::Rc;

    struct DelayedReader {
        ready: Rc<Cell<bool>>,
        pending: Option<AssetPath>,
    }

    impl FileReader for DelayedReader {
        fn start(&mut self, path: &AssetPath) {
            self.pending = Some(path.clone());
        }

        fn poll(&mut self) -> Vec<ReadResult> {
            if self.ready.get() {
                self.pending
                    .take()
                    .map(|path| (path, Ok(vec![42])))
                    .into_iter()
                    .collect()
            } else {
                Vec::new()
            }
        }
    }

    struct TestLoader;
    impl AssetLoader for TestLoader {
        fn extensions(&self) -> &'static [&'static str] {
            &["png"]
        }

        fn load(
            &self,
            bytes: &[u8],
            _: &DependencyBytes,
            context: &mut LoadContext,
        ) -> Result<(), AssetError> {
            context.set_asset(bytes.to_vec());
            Ok(())
        }
    }

    let ready = Rc::new(Cell::new(false));
    let mut server = AssetServer::new(DelayedReader {
        ready: ready.clone(),
        pending: None,
    });
    server.add_loader(TestLoader);
    let path = AssetPath::new("assets/images/fixture.png").unwrap();
    let handle = server.load::<Vec<u8>>(&path.to_string()).unwrap();
    let mut app = start();
    app.insert_resource(server);
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .set_synthetic_action("next", true);
    app.tick(FRAME);
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .set_synthetic_action("next", false);
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .hold([path]);
    let before = app.world.get_resource::<Time>().unwrap().elapsed;

    let fixed_steps = Rc::new(Cell::new(0));
    let observed_steps = fixed_steps.clone();
    app.add_system(Stage::FixedUpdate, move |world| {
        let assets = world
            .get_resource::<AssetServer>()
            .unwrap()
            .assets::<Vec<u8>>();
        assert_eq!(assets.get(handle).unwrap().as_slice(), &[42]);
        observed_steps.set(observed_steps.get() + 1);
    });

    for frame in 0..3 {
        if frame == 1 {
            app.world.resource_or_default::<Time>().paused = Some(PauseReason::Focus);
        } else if frame == 2 {
            app.world.resource_or_default::<Time>().paused = None;
        }
        app.tick(FRAME);
        assert_eq!(names(&app), FIRST_SCENE);
        let time = app.world.get_resource::<Time>().unwrap();
        assert_eq!(time.elapsed, before);
        let reason = if frame == 1 {
            PauseReason::Focus
        } else {
            PauseReason::Loading
        };
        assert_eq!(time.paused, Some(reason));
        assert_eq!(fixed_steps.get(), 0);
    }
    ready.set(true);
    app.tick(FRAME);
    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(fixed_steps.get(), 1);
}

#[path = "scene_change/bad_effect.rs"]
mod bad_effect;

#[test]
fn a_prefab_with_an_unknown_collision_layer_gives_an_error_and_keeps_the_scene() {
    use phi_scene::{PrefabDocument, PrefabLibrary, SceneDocument, SceneLibrary};
    use std::collections::BTreeMap;

    let mut app = start_with(|app| {
        let prefab: PrefabDocument = serde_json::from_str(
            r#"{"version":8,"root":{"name":"Crate","collider2d":{"layers":["props"]}}}"#,
        )
        .unwrap();
        let scene: SceneDocument =
            serde_json::from_str(r#"{"version":8,"entities":[{"prefab":"prefabs/crate.pfb"}]}"#)
                .unwrap();
        app.world.insert_resource(
            PrefabLibrary::new(BTreeMap::from([("prefabs/crate.pfb".to_owned(), prefab)])).unwrap(),
        );
        app.world
            .insert_resource(SceneLibrary::new(BTreeMap::from([(
                "scenes/crates.scn".to_owned(),
                scene,
            )])));
        set_property(
            app,
            "Switch",
            "SceneSwitch",
            "next",
            Value::from("scenes/crates.scn"),
        );
    });

    press_next(&mut app);

    let error = script_error(&app).expect("the scene change gives an error");
    assert!(
        error.contains("prefabs/crate.pfb")
            && error.contains("root.collider2d.layers[0]")
            && error.contains("props"),
        "{error}"
    );
    assert_eq!(names(&app), FIRST_SCENE);
}
