//! Tests the interface elements that components make with phi-engine/ui.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use phi_asset::{AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Entity, Transform2D};
use phi_input::{InputPlugin, InputState};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents, Sky};
use phi_script::{ScriptChanges, ScriptPlugin, ScriptRuntime, ScriptSource};
use phi_ui::{ElementId, ElementProps, UiPlugin, UiTree, UiViewport};

const FRAME: f32 = 1.0 / 60.0;

fn fixture_file(fixture: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.ts")
}

fn start(fixture: &str) -> App {
    start_with_file(fixture_file(fixture))
}

fn start_with_file(entry_file: PathBuf) -> App {
    let mut app = App::new();
    app.add_plugin(InputPlugin::default())
        .add_plugin(UiPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    app
}

fn add(app: &mut App, component: &str, props: serde_json::Value) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props: props.as_object().cloned().unwrap_or_default(),
        }]),
    );
    entity
}

fn last_error(app: &App) -> Option<&str> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
}

/// Runs the frames and fails on a script error.
fn run(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.tick(FRAME);
        assert_eq!(last_error(app), None);
    }
}

/// Holds the action for one frame, and then releases it.
fn press(app: &mut App, action: &str) {
    for held in [true, false] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_synthetic_action(action, held);
        run(app, 1);
    }
}

/// The text of each text element in each layer, in the order of the layers.
fn texts(app: &App) -> Vec<String> {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    tree.layers()
        .flat_map(|(layer, _)| tree.children(layer))
        .filter_map(|&id| match &tree.get(id)?.props {
            ElementProps::Text(text) => Some(text.content.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn two_components_own_separate_elements_and_a_change_to_one_does_not_change_the_other() {
    let mut app = start("ui_owners");
    let oil = add(
        &mut app,
        "StatusLine",
        serde_json::json!({ "label": "oil" }),
    );
    add(
        &mut app,
        "StatusLine",
        serde_json::json!({ "label": "lamps" }),
    );
    run(&mut app, 2);
    assert_eq!(texts(&app), ["oil 0", "lamps 0"]);

    press(&mut app, "oil");
    assert_eq!(texts(&app), ["oil 1", "lamps 0"]);

    app.world.despawn(oil);
    run(&mut app, 1);
    assert_eq!(
        texts(&app),
        ["lamps 0"],
        "the elements of a removed component go"
    );
}

#[test]
fn a_press_event_reaches_only_the_component_that_owns_the_button() {
    let mut app = start("ui_buttons");
    add(
        &mut app,
        "MenuButton",
        serde_json::json!({ "label": "resume", "top": 0 }),
    );
    add(
        &mut app,
        "MenuButton",
        serde_json::json!({ "label": "quit", "top": 200 }),
    );
    run(&mut app, 2);

    press(&mut app, "ui_down");
    press(&mut app, "ui_accept");
    assert_eq!(texts(&app), ["resume 1", "quit 0"]);

    press(&mut app, "ui_down");
    press(&mut app, "ui_accept");
    assert_eq!(texts(&app), ["resume 1", "quit 1"]);
}

#[test]
fn half_of_an_emoji_in_a_log_line_a_text_and_a_key_does_not_stop_the_other_commands_of_the_step() {
    let mut app = start("half_character");
    // The sky keeps its params only with an asset server.
    app.insert_resource(AssetServer::new(MemoryReader::default()))
        .add_plugin(AssetPlugin);
    let entity = add(&mut app, "HalfCharacter", serde_json::json!({}));

    let log = phi_test_log::log_text(|| run(&mut app, 2));

    let position = app.world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!(position.position.x, 1.0);
    assert_eq!(texts(&app), ["Half \u{FFFD}"]);
    assert!(log.contains("Half \u{FFFD}"), "{log}");
    assert!(log.contains(r"Not half \ud83d"), "{log}");
    let sky = app
        .world
        .get_resource::<Sky>()
        .expect("the sky of the script");
    assert_eq!(sky.params.keys().collect::<Vec<_>>(), ["\u{FFFD}"]);
}

#[test]
fn an_element_over_the_limit_is_a_script_error_and_the_other_commands_apply() {
    let mut app = start("ui_limit");
    let entity = add(&mut app, "TooManyElements", serde_json::json!({}));
    app.tick(FRAME);

    let error = last_error(&app).expect("the limit gives a script error");
    assert!(error.contains("limit of 4096 elements"), "{error}");
    let position = app.world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!(position.position.x, 1.0);
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let (layer, _) = tree.layers().next().expect("the layer");
    assert_eq!(tree.children(layer).len(), UiTree::MAX_ELEMENTS - 1);
}

#[test]
fn a_reload_removes_the_elements_that_the_scripts_made() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ui_reload");
    let entry_file = folder.join("index.ts");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        &entry_file,
        format!("import {:?};\n", fixture_file("ui_owners")),
    )
    .unwrap();
    let mut app = start_with_file(entry_file.clone());
    add(
        &mut app,
        "StatusLine",
        serde_json::json!({ "label": "oil" }),
    );
    run(&mut app, 2);
    press(&mut app, "oil");
    assert_eq!(texts(&app), ["oil 1"]);
    app.world.resource_or_default::<ScriptChanges>().record();
    run(&mut app, 2);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.reload_count, 2);
    assert_eq!(
        texts(&app),
        ["oil 0"],
        "only the elements of the new scripts stay"
    );
}

#[test]
fn the_scripts_get_the_viewport_in_ui_units() {
    let mut app = start("ui_viewport");
    let entity = add(&mut app, "ViewportReader", serde_json::json!({}));
    let viewport = app.world.get_resource_mut::<UiViewport>().unwrap();
    *viewport = UiViewport {
        text_scale: 1.5,
        ..UiViewport::new(1280, 720, 1.0)
    };
    run(&mut app, 1);

    let transform = app.world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!(transform.position.x, 1280.0 / 0.75);
    assert_eq!(transform.position.y, 720.0 / 0.75);
    assert_eq!(transform.rotation, 0.75);
    assert_eq!(transform.z, 1.5);
}

#[test]
fn a_property_that_is_not_a_finite_number_gives_an_error_where_the_script_sets_it() {
    let mut app = start("ui_not_finite");
    add(&mut app, "BrokenBar", serde_json::json!({}));
    app.tick(FRAME);

    let error = last_error(&app).expect("the value gives a script error");
    assert!(
        error.contains("Bar.value must be a finite number, not NaN"),
        "{error}"
    );
}

#[test]
fn an_order_that_is_not_whole_or_a_colour_that_is_not_finite_gives_an_error_where_the_script_sets_it(
) {
    for (value, expected) in [
        ("order", "Layer.order must be a whole number"),
        ("color", "Text.color.r must be a finite number, not NaN"),
        (
            "text_scale",
            "Settings.textScale must be from 1 to 2, not 3",
        ),
    ] {
        let mut app = start("ui_wrong_values");
        add(
            &mut app,
            "WrongValue",
            serde_json::json!({ "value": value }),
        );
        app.tick(FRAME);

        let error = last_error(&app).expect("the value gives a script error");
        assert!(error.contains(expected), "{value}: {error}");
    }
}

/// The value of each control in the tree, in tree order.
fn control_values(app: &App) -> Vec<String> {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let mut values = Vec::new();
    let mut next: Vec<ElementId> = tree.layers().map(|(id, _)| id).collect();
    while let Some(id) = next.pop() {
        match &tree.get(id).unwrap().props {
            ElementProps::Toggle(toggle) => values.push(format!("toggle {}", toggle.value)),
            ElementProps::Slider(slider) => values.push(format!("slider {}", slider.value)),
            ElementProps::Choice(choice) => values.push(format!("choice {}", choice.selected)),
            _ => {}
        }
        next.extend(tree.children(id).iter().rev());
    }
    values
}

fn text_scale(app: &App) -> f32 {
    app.world.get_resource::<UiViewport>().unwrap().text_scale
}

#[test]
fn the_ui_actions_change_the_controls_and_the_callbacks_get_the_new_values() {
    let mut app = start("ui_controls");
    let entity = add(&mut app, "SettingsMenu", serde_json::json!({}));
    run(&mut app, 3);
    assert_eq!(
        control_values(&app),
        ["toggle false", "slider 50", "choice 0"]
    );

    press(&mut app, "ui_accept");
    press(&mut app, "ui_down");
    press(&mut app, "ui_right");
    press(&mut app, "ui_down");
    press(&mut app, "ui_right");
    press(&mut app, "ui_right");

    assert_eq!(
        control_values(&app),
        ["toggle true", "slider 60", "choice 2"]
    );
    let transform = app.world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!(transform.position.x, 60.0, "the volume");
    assert_eq!(transform.position.y, 1.0, "the sound is on");
    assert_eq!(transform.rotation, 2.0, "the text size");
    assert_eq!(transform.z, 2.0, "Settings.textScale");
    assert_eq!(text_scale(&app), 2.0);
}

#[test]
fn the_text_scale_stays_after_a_reload_of_the_scripts() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ui_text_scale_reload");
    let entry_file = folder.join("index.ts");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        &entry_file,
        format!("import {:?};\n", fixture_file("ui_controls")),
    )
    .unwrap();
    let mut app = start_with_file(entry_file.clone());
    let entity = add(&mut app, "SettingsMenu", serde_json::json!({}));
    run(&mut app, 3);
    for action in ["ui_down", "ui_down", "ui_right"] {
        press(&mut app, action);
    }
    assert_eq!(text_scale(&app), 1.5);
    app.world.resource_or_default::<ScriptChanges>().record();
    run(&mut app, 3);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.reload_count, 2);
    assert_eq!(text_scale(&app), 1.5);
    let transform = app.world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!(transform.z, 1.5, "the new scripts read the text scale");
}

#[test]
fn a_change_that_a_new_range_refuses_does_not_stop_the_scripts() {
    for focus_moves in [0, 1] {
        let mut app = start("ui_stale_change");
        let entity = add(&mut app, "RangeChanger", serde_json::json!({}));
        run(&mut app, 3);
        for _ in 0..focus_moves {
            press(&mut app, "ui_down");
        }

        press(&mut app, "ui_right");

        let transform = app.world.get_component::<Transform2D>(entity).unwrap();
        assert_eq!(transform.position.x, 90.0, "the slider keeps its value");
        assert_eq!(transform.position.y, 1.0, "the choice keeps its selection");
    }
}

#[test]
fn a_script_changes_an_interface_image_between_a_render_texture_and_an_image_file() {
    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_scene::{Image, RenderTextureSize, RenderTextures, TextureLink};
    use phi_ui::{ImageProps, UiColor, UiDrawList, UiGraphic};

    fn image(app: &App) -> ImageProps {
        let tree = app.world.get_resource::<UiTree>().unwrap();
        tree.layers()
            .flat_map(|(layer, _)| tree.children(layer))
            .find_map(|id| match tree.get(*id)?.props {
                ElementProps::Image(image) => Some(image),
                _ => None,
            })
            .expect("the script made an image")
    }
    let reader = MemoryReader::default();
    reader
        .insert(
            "assets/panel.png",
            include_bytes!("fixtures/sprite_regions/sheet.png").to_vec(),
        )
        .unwrap();
    let mut app = App::new();
    let textures =
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(64, 32))].into())
            .unwrap();
    let target = textures.get("map").unwrap().0;
    app.insert_resource(textures)
        .insert_resource(AssetServer::new(reader))
        .add_plugin(InputPlugin::default())
        .add_plugin(UiPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(fixture_file(
            "ui_images",
        ))));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new("assets/panel.png").unwrap();
    let handle = server.load::<Image>("assets/panel.png").unwrap();
    server.wait_ready(&[path], Duration::from_secs(2)).unwrap();
    add(&mut app, "InterfaceImages", serde_json::json!({}));
    run(&mut app, 1);
    let initial = image(&app);
    assert_eq!(initial.source, TextureLink::Render(target));
    assert_eq!((initial.width, initial.height), (80.0, 40.0));
    assert_eq!(initial.tint, UiColor::hex(0xFFFFFF));
    assert!(app.world.get_resource::<UiDrawList>().unwrap().layers[0]
        .graphics
        .iter()
        .any(|graphic| {
            matches!(graphic, UiGraphic::Image(image) if image.source == initial.source)
        }));
    run(&mut app, 1);
    assert_eq!(image(&app), initial);
    run(&mut app, 1);
    assert_eq!(image(&app).source, TextureLink::Image(handle));
    assert_eq!(image(&app).tint, UiColor::from([0.5, 1.0, 1.0, 1.0]));
    run(&mut app, 1);
    assert_eq!(image(&app).source, TextureLink::Render(target));
}

#[test]
fn a_wrong_interface_image_value_gives_an_error_at_the_script_call() {
    for (component, parts) in [
        (
            "BrokenImageSource",
            ["Image.source", "assets/panel.wav", "assets/images/hero.png"],
        ),
        ("BrokenImageSize", ["Image.width", "0", "such as 160"]),
        ("BrokenImageTint", ["Image.tint.r", "1e+40", "such as 1"]),
        (
            "BrokenImageTintUpdate",
            ["Image.tint.g", "NaN", "such as 1"],
        ),
    ] {
        let mut app = start("ui_image_invalid");
        app.insert_resource(
            phi_scene::RenderTextures::new(
                [(
                    "map".to_owned(),
                    phi_scene::RenderTextureSize::Pixels(64, 64),
                )]
                .into(),
            )
            .unwrap(),
        );
        add(&mut app, component, serde_json::json!({}));
        app.tick(FRAME);
        let error = last_error(&app).expect("the call must give an error");
        for part in parts {
            assert!(error.contains(part), "{part:?} missing from {error}");
        }
    }
}
