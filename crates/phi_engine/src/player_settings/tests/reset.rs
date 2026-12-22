use std::fs;

use phi_core::App;
use phi_render::{
    DisplayChange, DisplayControl, FrameLimit, GraphicsSettings, Msaa, RenderPreference,
    RenderSettings, WindowMode,
};
use phi_storage::SettingsActions;

use super::game::{display, level, save, settings_file, text_scale, write_settings_file, Game};

const START: &str = "[display]\nvsync = false\nframe_limit = 30\n[graphics]\nmsaa = 1\n\
                     [render]\nlevel = 'standard'\n";
const PLAYER: &str = "[display]\nvsync = true\nframe_limit = 90\nwindow_mode = 'borderless'\n\
                      [graphics]\nmsaa = 4\nfxaa = true\n[render]\nlevel = 'basic'\n\
                      [ui]\ntext_scale = 1.5\n";

fn reset(app: &mut App) {
    let actions = *app.world.get_resource::<SettingsActions>().unwrap();
    (actions.reset)(&mut app.world);
}

#[test]
fn a_reset_gives_the_values_of_phi_toml_and_changes_no_file() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);
    let mut app = Game::new(folder.path()).tables(START).start();
    assert_eq!(text_scale(&app), 1.5);

    reset(&mut app);

    assert_eq!(text_scale(&app), 1.0);
    assert_eq!(level(&app), RenderPreference::Standard);
    let graphics = app.world.get_resource::<GraphicsSettings>().unwrap();
    assert_eq!(graphics.msaa, Msaa::Off);
    assert!(!graphics.fxaa);
    let values = display(&app);
    assert!(!values.vsync);
    assert_eq!(values.frame_limit, FrameLimit::try_from(30).unwrap());
    assert_eq!(settings_file(folder.path()), PLAYER);
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn the_window_mode_of_a_reset_waits_for_a_confirm() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);
    let mut app = Game::new(folder.path()).tables(START).start();

    reset(&mut app);

    let control = app.world.get_resource::<DisplayControl>().unwrap();
    assert!(matches!(control.change(), DisplayChange::Waiting { .. }));
    assert_eq!(display(&app).window_mode, WindowMode::Windowed);
    save(&mut app);
    assert!(settings_file(folder.path()).contains("window_mode = \"borderless\""));

    let control = app.world.resource_or_default::<DisplayControl>();
    control.confirm();
    save(&mut app);
    assert!(settings_file(folder.path()).contains("window_mode = \"windowed\""));
}

#[test]
fn a_reset_keeps_the_level_of_the_command_line_for_this_run() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);
    let mut app = Game::new(folder.path())
        .tables(START)
        .level(RenderPreference::Full)
        .start();
    // An agent can select a different level while the game runs.
    app.world.resource_or_default::<RenderSettings>().level = RenderPreference::Auto;

    reset(&mut app);

    assert_eq!(level(&app), RenderPreference::Full);
    save(&mut app);
    assert!(settings_file(folder.path()).contains("level = \"standard\""));
}
