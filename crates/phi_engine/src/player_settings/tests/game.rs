use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use phi_core::{App, Name};
use phi_render::{DisplayControl, DisplaySettings, RenderPreference, RenderSettings};
use phi_script::{ScriptRuntime, ScriptSource};
use phi_storage::{SettingsActions, SettingsError, SettingsState, Storage};
use phi_ui::UiViewport;
use serde_json::{json, Value};

use crate::{LoadedProject, RunOptions};

pub(super) const DT: f32 = 1.0 / 60.0;
const MANIFEST: &str = "[project]\nname = 'Test'\nentry_scene = 'scenes/main.scn'\n";

/// A game with no window. Its settings file is in the folder.
pub(super) struct Game<'a> {
    folder: &'a Path,
    tables: &'a str,
    level: Option<RenderPreference>,
    script: Value,
}

impl<'a> Game<'a> {
    pub(super) fn new(folder: &'a Path) -> Self {
        Self {
            folder,
            tables: "",
            level: None,
            script: json!({ "component": "ReadTextScale" }),
        }
    }

    /// Adds these tables to `phi.toml`.
    pub(super) fn tables(self, tables: &'a str) -> Self {
        Self { tables, ..self }
    }

    /// Gives the level as the option `--render-level`.
    pub(super) fn level(self, level: RenderPreference) -> Self {
        let level = Some(level);
        Self { level, ..self }
    }

    /// Uses this component in place of the one that reads the text scale.
    pub(super) fn script(self, component: &str, props: &Value) -> Self {
        let script = json!({ "component": component, "props": props });
        Self { script, ..self }
    }

    /// The game before its first frame.
    pub(super) fn start(self) -> App {
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/player_settings/scripts/index.ts");
        let scene = json!({
            "version": 22,
            "entities": [{
                "name": "Reader",
                "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
                "scripts": [self.script],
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

pub(super) fn try_save(app: &mut App) -> Result<(), SettingsError> {
    let actions = *app.world.get_resource::<SettingsActions>().unwrap();
    let saved = (actions.save)(&mut app.world);
    app.world.resource_or_default::<Storage>().finish();
    saved
}

pub(super) fn save(app: &mut App) {
    try_save(app).unwrap();
    let storage = app.world.get_resource::<Storage>().unwrap();
    assert_eq!(storage.settings_state(), SettingsState::Saved);
}

pub(super) fn text_scale(app: &App) -> f32 {
    app.world.get_resource::<UiViewport>().unwrap().text_scale
}

pub(super) fn set_text_scale(app: &mut App, scale: f32) {
    let viewport = app.world.resource_or_default::<UiViewport>();
    viewport.set_text_scale(scale).unwrap();
}

pub(super) fn display(app: &App) -> DisplaySettings {
    let control = app.world.get_resource::<DisplayControl>().unwrap();
    control.current().settings
}

pub(super) fn level(app: &App) -> RenderPreference {
    app.world.get_resource::<RenderSettings>().unwrap().level
}

pub(super) fn settings_file(folder: &Path) -> String {
    fs::read_to_string(folder.join("settings.toml")).unwrap()
}

pub(super) fn write_settings_file(folder: &Path, text: &str) {
    fs::write(folder.join("settings.toml"), text).unwrap();
}

/// The values that a script reported in the name of an entity, after the label.
pub(super) fn report(app: &App, label: &str) -> Value {
    let prefix = format!("{label} ");
    let entities = app.world.entities().into_iter();
    let mut names = entities.filter_map(|entity| app.world.get_component::<Name>(entity));
    let text = names.find_map(|name| name.0.strip_prefix(&prefix));
    let error = script_error(app);
    serde_json::from_str(text.unwrap_or_else(|| panic!("no report '{label}': {error:?}"))).unwrap()
}

pub(super) fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}
