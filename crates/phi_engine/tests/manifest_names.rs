//! An unknown name in `phi.toml` stops the game. The error gives the line, the name and the
//! nearest known name.

use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;

/// The two lines of `[project]` come first, so the first line of `settings` is line 3.
fn load(settings: &str) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Names'\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), "{}".to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

fn error_of(settings: &str) -> String {
    match load(settings) {
        Ok(_) => panic!("phi.toml accepted {settings:?}"),
        Err(error) => error.to_string(),
    }
}

fn assert_unknown_name(settings: &str, start: &str, nearest: &str) {
    let error = error_of(settings);
    assert!(error.starts_with(start), "{error}");
    assert!(
        error.ends_with(&format!("Did you mean {nearest}?")),
        "{error}"
    );
}

#[test]
fn an_unknown_name_gives_the_line_the_table_the_known_names_and_the_nearest_name() {
    assert_eq!(
        error_of("[window]\nwidht = 800\n"),
        "phi.toml line 4: window: unknown name \"widht\". It has width, height. Did you mean \
         width?"
    );
}

#[test]
fn an_unknown_section_stops_the_game() {
    assert_unknown_name(
        "[grapics]\nvsync = true\n",
        "phi.toml line 3: unknown name \"grapics\". It has project, window,",
        "graphics",
    );
}

#[test]
fn the_old_web_table_stops_the_game() {
    let error = error_of("[web]\nmax_gzip_kb = 2000\n");
    assert!(
        error.starts_with("phi.toml line 3: unknown name \"web\". It has project, window,"),
        "{error}"
    );
}

#[test]
fn an_unknown_name_in_the_project_table_stops_the_game() {
    assert_unknown_name(
        "entry_scen = 'scenes/main.scn'\n",
        "phi.toml line 3: project: unknown name \"entry_scen\".",
        "entry_scene",
    );
}

#[test]
fn an_unknown_name_in_the_ui_table_stops_the_game() {
    assert_unknown_name(
        "[ui]\nfont = []\n",
        "phi.toml line 4: ui: unknown name \"font\".",
        "fonts",
    );
}

#[test]
fn an_unknown_name_in_the_input_table_stops_the_game() {
    assert_unknown_name(
        "[input]\nlabel = {}\n",
        "phi.toml line 4: input: unknown name \"label\".",
        "labels",
    );
}

#[test]
fn an_unknown_name_in_an_axis_stops_the_game() {
    assert_unknown_name(
        "[input.axes.move_x]\npositve = []\n",
        "phi.toml line 4: input.axes.move_x: unknown name \"positve\".",
        "positive",
    );
}

#[test]
fn an_unknown_name_in_a_binding_stops_the_game() {
    // serde makes the message of a binding, because a binding is an adjacently tagged enum.
    assert_eq!(
        error_of("[input.actions]\njump = [{ device = 'key', code = 'Space', devise = 'key' }]\n"),
        "phi.toml line 4: input.actions.jump[0]: invalid value: string \"devise\", expected \
         \"device\" or \"code\""
    );
}

#[test]
fn a_table_that_refused_an_unknown_name_before_also_gives_the_nearest_name() {
    assert_unknown_name(
        "[render]\nlevle = 'standard'\n",
        "phi.toml line 4: render: unknown name \"levle\".",
        "level",
    );
}

#[test]
fn an_unknown_name_in_graphics_physics_or_a_render_texture_stops_the_game() {
    assert_unknown_name(
        "[graphics]\nfxa = true\n",
        "phi.toml line 4: graphics: unknown name \"fxa\".",
        "fxaa",
    );
    assert_unknown_name(
        "[physics]\ngravty = [0, -9.8, 0]\n",
        "phi.toml line 4: physics: unknown name \"gravty\".",
        "gravity",
    );
    assert_unknown_name(
        "[render_textures.map]\nscael = 1\n",
        "phi.toml line 4: render_textures.map: unknown name \"scael\".",
        "scale",
    );
}

#[test]
fn a_syntax_error_gives_its_line() {
    let error = error_of("[window\nwidth = 800\n");
    assert!(error.starts_with("phi.toml line 3: "), "{error}");
}

#[test]
fn the_tables_of_names_from_the_game_accept_each_name() {
    let project = load(
        "[input.actions]\nlight_the_lamp = [{ device = 'key', code = 'Space' }]\n\
         [input.axes.steer]\npositive = [{ device = 'key', code = 'D' }]\n\
         [input.labels]\nlight_the_lamp = 'Hold to light'\n\
         [audio.buses]\nchoir = {}\n\
         [render]\nview_layers = ['map_overlay']\n\
         [render_textures.rear_mirror]\nsize = [64, 64]\n",
    )
    .unwrap();
    let manifest = serde_json::to_value(&project.manifest).unwrap();
    assert!(manifest["input"]["actions"]["light_the_lamp"].is_array());
    assert!(manifest["input"]["axes"]["steer"].is_object());
    assert!(manifest["audio"]["buses"]["choir"].is_object());
    assert!(manifest["render_textures"]["rear_mirror"].is_object());
}

#[test]
fn an_error_that_a_table_makes_after_its_values_gives_the_line_of_the_table() {
    let error = error_of("[audio.buses]\nmusic = { volume = -1 }\n");
    assert!(
        error.starts_with("phi.toml line 3: audio: [audio.buses] music: volume needs"),
        "{error}"
    );
}
