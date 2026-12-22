use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use phi_core::{App, Name};
use phi_render::{
    AmbientOcclusion, Confirm, DisplayControl, DisplayPatch, DisplaySettings, FrameLimit,
    GraphicsSettings, Msaa, RenderPreference, RenderSettings, ShadowQuality, WindowMode,
};
use phi_script::ScriptSource;
use phi_storage::{SettingsActions, SettingsError, Storage, WriteState};
use phi_ui::UiViewport;
use serde_json::json;

use crate::{LoadedProject, RunOptions};

const MANIFEST: &str = "[project]\nname = 'Test'\nentry_scene = 'scenes/main.scn'\n";

/// A game with no window. Its settings file is in the folder.
struct Game<'a> {
    folder: &'a Path,
    tables: &'a str,
    level: Option<RenderPreference>,
}

impl<'a> Game<'a> {
    fn new(folder: &'a Path) -> Self {
        Self {
            folder,
            tables: "",
            level: None,
        }
    }

    /// Adds these tables to `phi.toml`.
    fn tables(self, tables: &'a str) -> Self {
        Self { tables, ..self }
    }

    /// Gives the level as the option `--render-level`.
    fn level(self, level: RenderPreference) -> Self {
        let level = Some(level);
        Self { level, ..self }
    }

    /// The game before its first frame.
    fn start(self) -> App {
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/player_settings/scripts/index.ts");
        let scene = json!({
            "version": 22,
            "entities": [{
                "name": "Reader",
                "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
                "scripts": [{ "component": "ReadTextScale" }],
            }],
        });
        let options = RunOptions {
            level: self.level,
            saves: Some(self.folder.to_owned()),
        };
        LoadedProject::from_sources(
            &format!("{MANIFEST}{}", self.tables),
            BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
            BTreeMap::new(),
            BTreeMap::new(),
            ScriptSource::Watched(scripts),
        )
        .unwrap()
        .build_headless_app(&options)
        .unwrap()
    }
}

fn try_save(app: &mut App) -> Result<(), SettingsError> {
    let actions = *app.world.get_resource::<SettingsActions>().unwrap();
    let saved = (actions.save)(&mut app.world);
    app.world.resource_or_default::<Storage>().finish();
    saved
}

fn save(app: &mut App) {
    try_save(app).unwrap();
    let storage = app.world.get_resource::<Storage>().unwrap();
    assert_eq!(*storage.settings_write(), WriteState::Saved);
}

fn text_scale(app: &App) -> f32 {
    app.world.get_resource::<UiViewport>().unwrap().text_scale
}

fn set_text_scale(app: &mut App, scale: f32) {
    let viewport = app.world.resource_or_default::<UiViewport>();
    viewport.set_text_scale(scale).unwrap();
}

fn display(app: &App) -> DisplaySettings {
    let control = app.world.get_resource::<DisplayControl>().unwrap();
    control.current().settings
}

fn level(app: &App) -> RenderPreference {
    app.world.get_resource::<RenderSettings>().unwrap().level
}

fn settings_file(folder: &Path) -> String {
    fs::read_to_string(folder.join("settings.toml")).unwrap()
}

fn write_settings_file(folder: &Path, text: &str) {
    fs::write(folder.join("settings.toml"), text).unwrap();
}

#[test]
fn a_saved_text_scale_is_there_in_the_next_start_before_the_first_script_step() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    set_text_scale(&mut app, 1.5);
    save(&mut app);

    let mut app = Game::new(folder.path()).start();

    assert_eq!(text_scale(&app), 1.5);
    app.tick(1.0 / 60.0);
    let mut names = app.world.entities().into_iter();
    let is_report = |name: &Name| name.0 == "text scale 1.5";
    assert!(
        names.any(|entity| app.world.get_component(entity).is_some_and(is_report)),
        "the script got a different text scale"
    );
}

#[test]
fn a_save_writes_each_value_in_the_form_of_the_docs() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .tables("[render]\nlevel = 'standard'\n[graphics]\nmsaa = 1\n")
        .start();
    set_text_scale(&mut app, 1.1);
    let patch = DisplayPatch {
        vsync: Some(false),
        frame_limit: Some(FrameLimit::try_from(90).unwrap()),
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    let control = app.world.resource_or_default::<DisplayControl>();
    control.apply(&patch, Confirm::NotNeeded).unwrap();
    let changed_display = display(&app);
    let graphics = GraphicsSettings {
        msaa: Msaa::Off,
        fxaa: true,
        shadow_quality: ShadowQuality::Low,
        shadow_atlas_size: 2048.try_into().unwrap(),
        max_shadowed_point_lights: 3.try_into().unwrap(),
        max_shadowed_spot_lights: 2.try_into().unwrap(),
        ambient_occlusion: AmbientOcclusion::Medium,
    };
    app.world.insert_resource(graphics);

    save(&mut app);

    assert_eq!(
        settings_file(folder.path()),
        "version = 1\n\n\
         [display]\nvsync = false\nframe_limit = 90\nwindow_mode = \"borderless\"\n\n\
         [graphics]\nmsaa = 1\nfxaa = true\nshadow_quality = \"low\"\nshadow_atlas_size = 2048\n\
         max_shadowed_point_lights = 3\nmax_shadowed_spot_lights = 2\n\
         ambient_occlusion = \"medium\"\n\n\
         [render]\nlevel = \"standard\"\n\n\
         [ui]\ntext_scale = 1.1\n"
    );
    // The game has different defaults after an update, but the player keeps each choice.
    let app = Game::new(folder.path())
        .tables("[render]\nlevel = 'basic'\n")
        .start();
    assert_eq!(text_scale(&app), 1.1);
    assert_eq!(display(&app), changed_display);
    assert_eq!(
        app.world.get_resource::<GraphicsSettings>(),
        Some(&graphics)
    );
    assert_eq!(level(&app), RenderPreference::Standard);
}

#[test]
fn a_display_change_that_waits_is_not_saved() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    let control = app.world.resource_or_default::<DisplayControl>();
    control.apply(&patch, Confirm::default()).unwrap();
    assert_eq!(display(&app).window_mode, WindowMode::Borderless);

    save(&mut app);

    let app = Game::new(folder.path()).start();
    assert_eq!(display(&app).window_mode, WindowMode::Windowed);
}

#[test]
fn a_file_of_release_0_13_gets_the_version_at_the_next_save() {
    let folder = tempfile::tempdir().unwrap();
    let old =
        "[display]\nframe_limit = 90\n[render]\nlevel = 'standard'\n[graphics]\nfxaa = true\n";
    write_settings_file(folder.path(), old);

    let mut app = Game::new(folder.path())
        .tables("[display]\nvsync = false\n[graphics]\nmsaa = 1\n")
        .start();

    assert_eq!(
        display(&app),
        DisplaySettings {
            vsync: false,
            frame_limit: FrameLimit::try_from(90).unwrap(),
            ..DisplaySettings::default()
        }
    );
    assert_eq!(
        app.world.get_resource::<GraphicsSettings>(),
        Some(&GraphicsSettings {
            msaa: Msaa::Off,
            fxaa: true,
            ..GraphicsSettings::default()
        })
    );
    assert_eq!(level(&app), RenderPreference::Standard);
    assert_eq!(settings_file(folder.path()), old);
    save(&mut app);
    assert!(settings_file(folder.path()).starts_with("version = 1\n"));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_file_that_the_game_cannot_use_changes_no_setting_and_the_first_save_keeps_it() {
    for (text, kept) in [
        ("[display\n", "settings.bad.toml"),
        ("[ui]\ntext_scale = 3\n", "settings.bad.toml"),
        ("[display]\nvsnyc = false\n", "settings.bad.toml"),
        ("version = 'one'\n", "settings.bad.toml"),
        ("version = 2\n[new]\nvalue = 1\n", "settings.newer.toml"),
        ("version = 5000000000\n", "settings.newer.toml"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let text = format!("{text}\n[render]\nlevel = \"standard\"\n");
        write_settings_file(folder.path(), &text);

        let mut app = Game::new(folder.path())
            .tables("[render]\nlevel = 'basic'\n")
            .start();

        assert_eq!(level(&app), RenderPreference::Basic, "{text}");
        assert_eq!(settings_file(folder.path()), text);
        save(&mut app);
        assert_eq!(fs::read_to_string(folder.path().join(kept)).unwrap(), text);
        assert!(settings_file(folder.path()).contains("level = \"basic\""));
    }
}

#[test]
fn a_file_that_phi_cannot_read_stays_and_the_save_gives_an_error() {
    let folder = tempfile::tempdir().unwrap();
    // Phi cannot read a folder as a file, on each system and for each user.
    fs::create_dir(folder.path().join("settings.toml")).unwrap();
    let mut app = Game::new(folder.path()).start();

    let error = try_save(&mut app)
        .expect_err("the save must fail")
        .to_string();

    assert!(error.contains("cannot read settings.toml"), "{error}");
    assert!(folder.path().join("settings.toml").is_dir());
}

#[test]
fn the_level_of_the_command_line_is_not_saved() {
    let folder = tempfile::tempdir().unwrap();
    let start = || {
        Game::new(folder.path())
            .tables("[render]\nlevel = 'full'\n")
            .level(RenderPreference::Basic)
            .start()
    };
    // With no file, the level of the player is the level of `phi.toml`.
    let mut app = start();
    assert_eq!(level(&app), RenderPreference::Basic);
    save(&mut app);
    assert!(settings_file(folder.path()).contains("level = \"full\""));

    write_settings_file(folder.path(), "[render]\nlevel = 'standard'\n");
    let mut app = start();
    assert_eq!(level(&app), RenderPreference::Basic);
    save(&mut app);
    assert!(settings_file(folder.path()).contains("level = \"standard\""));

    // An agent can select a different level while the game runs.
    let mut app = start();
    app.world.resource_or_default::<RenderSettings>().level = RenderPreference::Auto;
    save(&mut app);
    assert!(settings_file(folder.path()).contains("level = \"auto\""));
}

#[test]
fn the_actions_give_all_values_of_the_settings() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    set_text_scale(&mut app, 1.1);
    let actions = app.world.get_resource::<SettingsActions>().unwrap();

    let values = (actions.read)(&app.world);

    assert_eq!(values["ui"], json!({ "text_scale": 1.1 }));
    assert_eq!(values["render"], json!({ "level": "auto" }));
    assert_eq!(values["display"]["window_mode"], "windowed");
    assert_eq!(values["graphics"]["msaa"], 4);
}

#[test]
fn a_text_that_the_game_cannot_use_gives_the_field_and_the_line() {
    for (text, field, line) in [
        ("[display]\nvsnyc = false\n", "vsnyc", "line 2"),
        ("[display]\nframe_limit = 5\n", "frame_limit", "line 2"),
        ("\n[ui]\ntext_scale = 3\n", "text_scale", "line 3"),
        ("[render]\nlevel = 'high'\n", "level", "line 2"),
        ("[graphics]\nmsaa = 3\n", "msaa", "line 2"),
        ("[audio]\nvolume = 1\n", "audio", "line 1"),
    ] {
        let Err(phi_storage::SettingsFault::Damaged { reason }) =
            super::PlayerSettings::parse(text.as_bytes())
        else {
            panic!("{text} is not damaged");
        };
        assert!(reason.contains(field), "{reason}");
        assert!(reason.contains(line), "{reason}");
    }
}

#[test]
fn a_file_that_is_not_utf_8_gives_a_clear_reason() {
    // The start of a UTF-16 file of a Windows editor.
    let text = b"\xff\xfe[\0u\0i\0]\0";

    let fault = super::PlayerSettings::parse(text).unwrap_err();

    let reason = "the file is not UTF-8 text".to_owned();
    assert_eq!(fault, phi_storage::SettingsFault::Damaged { reason });
}
