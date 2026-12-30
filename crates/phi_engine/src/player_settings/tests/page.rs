//! The settings that a page uses and saves. `tests/web/scriptSettings.spec.ts` checks the storage
//! of the page in Chrome.

use phi_audio::{AudioMixer, AudioSettings};
use phi_core::World;
use phi_input::{Vibration, VibrationStrength};
use phi_render::{
    DisplayControl, DisplaySettings, DisplayValues, GraphicsSettings, Msaa, RenderPreference,
    RenderSettings, WindowMode,
};
use phi_ui::UiViewport;

use crate::player_settings::PlayerSettings;

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(DisplayControl::default());
    world.insert_resource(GraphicsSettings::default());
    world.insert_resource(RenderSettings {
        level: RenderPreference::Standard,
    });
    world.insert_resource(AudioMixer::new(&AudioSettings::default()));
    world.insert_resource(Vibration::default());
    world
}

#[test]
fn a_page_uses_no_saved_level_and_only_the_window_mode_of_the_display() {
    let mut world = world();
    let saved = "[display]\nvsync = false\nwindow_mode = 'fullscreen'\n[graphics]\nmsaa = 1\n\
                 [render]\nlevel = 'basic'\n[input]\nvibration = 0.4\n[ui]\ntext_scale = 1.5\n";

    let settings = PlayerSettings::parse(saved.as_bytes()).unwrap();
    settings.for_page().apply(&mut world);

    let level = world.get_resource::<RenderSettings>().unwrap().level;
    assert_eq!(level, RenderPreference::Standard);
    let display = world.get_resource::<DisplayControl>().unwrap();
    let fullscreen = DisplaySettings {
        window_mode: WindowMode::Fullscreen,
        ..DisplaySettings::default()
    };
    assert_eq!(display.kept(), &DisplayValues::from(fullscreen));
    let graphics = world.get_resource::<GraphicsSettings>().unwrap();
    assert_eq!(graphics.msaa, Msaa::Off);
    let viewport = world.get_resource::<UiViewport>().unwrap();
    assert_eq!(viewport.text_scale, 1.5);
    let vibration = world.get_resource::<Vibration>().unwrap();
    assert_eq!(vibration.strength(), VibrationStrength::new(0.4).unwrap());
}

#[test]
fn a_page_saves_no_level_and_only_the_window_mode_of_the_display() {
    let settings = PlayerSettings::from(&world()).for_page();

    let file: toml::Table = toml::to_string(&settings).unwrap().parse().unwrap();

    let mut names: Vec<_> = file.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["audio", "display", "graphics", "input", "ui", "version"]
    );
    assert_eq!(
        file["display"].as_table().unwrap(),
        &toml::toml! { window_mode = "windowed" }
    );
}
