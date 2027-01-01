//! Loads a project from text in memory, as the web build does.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use phi_core::App;
use phi_engine::render::{DisplayControl, DisplaySettings, FrameLimit, WindowMode};
use phi_engine::ui::UiFonts;
use phi_engine::{LoadedProject, ProjectError};
use phi_scene::export_scene;
use phi_script::{ScriptRuntime, ScriptSource};

const ENTRY_SCENE: &str = "scenes/title.scn";
const GAME_SCENE: &str = "scenes/main.scn";

fn lampwarden() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden")
}

fn read(path: &str) -> String {
    fs::read_to_string(lampwarden().join(path)).unwrap()
}

fn scripts() -> ScriptSource {
    ScriptSource::Watched(lampwarden().join("scripts/index.ts"))
}

/// Runs one second of the game, and gives the entities as scene JSON.
fn run_one_second(project: &LoadedProject) -> serde_json::Value {
    let mut app: App = project.build_app(true).unwrap();
    app.startup();
    app.step_frames(60, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    serde_json::to_value(export_scene(&app.world).unwrap()).unwrap()
}

#[test]
fn a_project_from_text_builds_the_same_app_as_the_project_folder() {
    let from_text =
        LoadedProject::from_sources(&read("phi.toml"), scenes(), prefabs(), fonts(), scripts())
            .unwrap();
    let from_folder = LoadedProject::load(lampwarden()).unwrap();

    assert_eq!(run_one_second(&from_text), run_one_second(&from_folder));
}

#[test]
fn a_project_without_its_entry_scene_names_the_missing_file() {
    let error = LoadedProject::from_sources(
        &read("phi.toml"),
        BTreeMap::new(),
        BTreeMap::new(),
        fonts(),
        scripts(),
    )
    .expect_err("the entry scene is missing");

    assert!(
        matches!(&error, ProjectError::MissingScene(path) if path == ENTRY_SCENE),
        "{error}"
    );
}

/// The Lampwarden manifest with these fonts in place of its own.
fn with_fonts(fonts: &[&str]) -> String {
    let mut manifest: toml::Table = read("phi.toml").parse().unwrap();
    let ui = manifest["ui"].as_table_mut().unwrap();
    ui.insert("fonts".to_owned(), fonts.to_vec().into());
    manifest.to_string()
}

/// The font files of Lampwarden by their paths.
fn fonts() -> BTreeMap<String, Vec<u8>> {
    let manifest: toml::Table = read("phi.toml").parse().unwrap();
    manifest["ui"]["fonts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| {
            let path = path.as_str().unwrap();
            (path.to_owned(), fs::read(lampwarden().join(path)).unwrap())
        })
        .collect()
}

fn scenes() -> BTreeMap<String, String> {
    [ENTRY_SCENE, GAME_SCENE]
        .map(|path| (path.to_owned(), read(path)))
        .into()
}

fn prefabs() -> BTreeMap<String, String> {
    [
        "prefabs/barrel.pfb",
        "prefabs/hearth.pfb",
        "prefabs/lamp-stand.pfb",
    ]
    .map(|path| (path.to_owned(), read(path)))
    .into()
}

#[test]
fn a_font_in_phi_toml_without_its_bytes_names_the_missing_file() {
    let manifest = with_fonts(&["fonts/Extra.ttf"]);
    let error = LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts())
        .expect_err("the font is missing");

    assert!(
        matches!(&error, ProjectError::MissingFont(path) if path == "fonts/Extra.ttf"),
        "{error}"
    );
}

#[test]
fn font_bytes_that_are_not_a_font_stop_the_app_with_the_font_path() {
    let manifest = with_fonts(&["fonts/Extra.ttf"]);
    let fonts = BTreeMap::from([("fonts/Extra.ttf".to_owned(), b"not a font".to_vec())]);
    let project = LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts, scripts())
        .expect("the project has its font file");

    let Err(error) = project.build_app(true) else {
        panic!("an app with a font that is not a font");
    };
    assert!(error.to_string().contains("fonts/Extra.ttf"), "{error}");
}

#[test]
fn the_project_fonts_load_in_the_order_of_phi_toml() {
    // Two test fonts, because a project font cannot have a face of the engine font.
    let test_fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_ui/tests/fonts");
    let font = |name: &str| fs::read(test_fonts.join(name)).unwrap();
    let manifest = with_fonts(&["fonts/b.ttf", "fonts/a.ttf"]);
    let fonts = BTreeMap::from([
        ("fonts/a.ttf".to_owned(), font("Exo2-Variable.ttf")),
        ("fonts/b.ttf".to_owned(), font("CapFromH-Regular.ttf")),
    ]);
    let project =
        LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts, scripts()).unwrap();
    let mut app = project.build_app(true).unwrap();

    let fonts = app.world.get_resource_mut::<UiFonts>().unwrap();
    let project_faces: Vec<String> = fonts
        .system_mut()
        .db()
        .faces()
        .skip(2)
        .map(|face| face.post_script_name.clone())
        .collect();
    assert_eq!(project_faces, ["CapFromH-Regular", "Exo2-Regular"]);
}

fn display_settings(app: &App) -> DisplaySettings {
    let display = app.world.get_resource::<DisplayControl>();
    display.expect("the display control").current().settings
}

#[test]
fn the_display_table_of_phi_toml_gives_the_display_settings_of_the_game() {
    let manifest = format!(
        "{}\n[display]\nvsync = false\nframe_limit = 120\n",
        read("phi.toml")
    );
    let project =
        LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts()).unwrap();

    let app = project.build_app(true).unwrap();

    let settings = DisplaySettings {
        vsync: false,
        frame_limit: FrameLimit::try_from(120).unwrap(),
        ..DisplaySettings::default()
    };
    assert_eq!(display_settings(&app), settings);
}

#[test]
fn a_project_without_a_display_table_uses_vsync_with_no_frame_limit() {
    let project =
        LoadedProject::from_sources(&read("phi.toml"), scenes(), prefabs(), fonts(), scripts())
            .unwrap();

    let app = project.build_app(true).unwrap();

    assert_eq!(display_settings(&app), DisplaySettings::default());
}

#[test]
fn the_display_table_of_phi_toml_gives_the_window_mode() {
    let manifest = format!(
        "{}\n[display]\nwindow_mode = \"borderless\"\n",
        read("phi.toml")
    );
    let project =
        LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts()).unwrap();

    let app = project.build_app(true).unwrap();

    assert_eq!(display_settings(&app).window_mode, WindowMode::Borderless);
}

#[test]
fn phi_toml_refuses_the_display_values_that_only_a_player_can_know() {
    for value in [
        "fullscreen_mode = { width = 1920, height = 1080, refresh_rate = 60 }",
        "window_size = { width = 1280, height = 720 }",
        "monitor = \"DP-1\"",
    ] {
        let manifest = format!("{}\n[display]\n{value}\n", read("phi.toml"));

        let error = LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts())
            .err()
            .unwrap_or_else(|| panic!("phi.toml accepted {value}"));

        let name = value.split(' ').next().unwrap();
        let text = error.to_string();
        assert!(
            text.contains(&format!("unknown name \"{name}\"")),
            "{value}: {text}"
        );
    }
}

#[test]
fn the_render_table_sets_the_maximum_level() {
    use phi_engine::render::{RenderPreference, RenderSettings};
    // Lampwarden has a render table for its view layers.
    let manifest = read("phi.toml").replace("[render]\n", "[render]\nlevel = \"standard\"\n");
    assert!(manifest.contains("level = \"standard\""));
    let project =
        LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts()).unwrap();
    let app = project.build_app(true).unwrap();
    assert_eq!(
        app.world.get_resource::<RenderSettings>().unwrap().level,
        RenderPreference::Standard
    );
}

#[test]
fn the_graphics_table_of_phi_toml_gives_the_graphics_settings_of_the_game() {
    let manifest = format!(
        "{}\n[graphics]\nmsaa = 1\nfxaa = true\nshadow_quality = \"low\"\nshadow_atlas_size = 2048\nmax_shadowed_point_lights = 3\nmax_shadowed_spot_lights = 2\nambient_occlusion = \"off\"\n",
        read("phi.toml")
    );
    let project =
        LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts()).unwrap();

    assert_eq!(
        serde_json::to_value(&project.manifest).unwrap()["graphics"],
        serde_json::json!({
            "msaa": 1,
            "fxaa": true,
            "shadow_quality": "low",
            "shadow_atlas_size": 2048,
            "max_shadowed_point_lights": 3,
            "max_shadowed_spot_lights": 2,
            "ambient_occlusion": "off"
        })
    );
}

#[test]
fn a_game_with_an_invalid_msaa_count_is_rejected() {
    let manifest = format!("{}\n[graphics]\nmsaa = 2\n", read("phi.toml"));
    let error = LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts())
        .expect_err("unsupported MSAA sample count must fail");

    assert!(error.to_string().contains("msaa must be 1 or 4"), "{error}");
}

#[test]
fn the_app_receives_the_graphics_settings_of_the_game() {
    use phi_engine::render::GraphicsSettings;

    let manifest = format!("{}\n[graphics]\nfxaa = true\n", read("phi.toml"));
    let project =
        LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts()).unwrap();
    let app = project.build_app(true).unwrap();

    assert_eq!(
        app.world.get_resource::<GraphicsSettings>(),
        Some(&GraphicsSettings {
            fxaa: true,
            ..GraphicsSettings::default()
        })
    );
}

#[test]
fn a_misspelt_post_process_key_stops_the_project_load() {
    use phi_engine::render::GraphicsSettings;
    use phi_scene::{PostProcessSettings, Tonemap};

    let manifest = format!(
        "{}\n[graphics]\nfxaa = true\n[post_process]\ntoneamp = 'pbr_neutral'\n",
        read("phi.toml")
    );
    let error = LoadedProject::from_sources(&manifest, scenes(), prefabs(), fonts(), scripts())
        .expect_err("a misspelt post-process key must fail");
    assert!(matches!(&error, ProjectError::Manifest(_)), "{error}");
    assert!(error.to_string().contains("toneamp"), "{error}");

    let corrected = manifest.replace("toneamp", "tonemap");
    let project =
        LoadedProject::from_sources(&corrected, scenes(), prefabs(), fonts(), scripts()).unwrap();
    let app = project.build_app(true).unwrap();
    assert!(app.world.get_resource::<GraphicsSettings>().unwrap().fxaa);
    assert_eq!(
        app.world
            .get_resource::<PostProcessSettings>()
            .unwrap()
            .tonemap,
        Tonemap::PbrNeutral
    );
}

#[test]
fn prefabs_supplied_as_text_are_available_in_the_app() {
    let path = "prefabs/room.pfb";
    let mut with_room = prefabs();
    with_room.insert(
        path.to_owned(),
        r#"{"version":4,"root":{"name":"Room"}}"#.to_owned(),
    );
    let app =
        LoadedProject::from_sources(&read("phi.toml"), scenes(), with_room, fonts(), scripts())
            .unwrap()
            .build_app(true)
            .unwrap();

    let library = app
        .world
        .get_resource::<phi_scene::PrefabLibrary>()
        .expect("the app has the prefab library");
    assert_eq!(
        library
            .get(path)
            .unwrap()
            .root()
            .as_entity()
            .unwrap()
            .name
            .as_deref(),
        Some("Room")
    );
}
