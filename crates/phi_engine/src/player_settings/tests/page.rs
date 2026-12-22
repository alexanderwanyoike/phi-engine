//! The settings that a page uses and saves. `tests/web/scriptSettings.spec.ts` checks the storage
//! of the page in Chrome.

use phi_core::World;
use phi_render::{DisplayControl, GraphicsSettings, Msaa, RenderPreference, RenderSettings};
use phi_ui::UiViewport;

use crate::player_settings::PlayerSettings;

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(DisplayControl::default());
    world.insert_resource(GraphicsSettings::default());
    world.insert_resource(RenderSettings {
        level: RenderPreference::Standard,
    });
    world
}

#[test]
fn a_page_uses_no_saved_level_and_no_saved_display() {
    let mut world = world();
    let saved = "[display]\nvsync = false\nwindow_mode = 'borderless'\n[graphics]\nmsaa = 1\n\
                 [render]\nlevel = 'basic'\n[ui]\ntext_scale = 1.5\n";

    let settings = PlayerSettings::parse(saved.as_bytes()).unwrap();
    settings.for_page().apply(&mut world);

    let level = world.get_resource::<RenderSettings>().unwrap().level;
    assert_eq!(level, RenderPreference::Standard);
    let display = world.get_resource::<DisplayControl>().unwrap();
    assert_eq!(display.current(), DisplayControl::default().current());
    let graphics = world.get_resource::<GraphicsSettings>().unwrap();
    assert_eq!(graphics.msaa, Msaa::Off);
    let viewport = world.get_resource::<UiViewport>().unwrap();
    assert_eq!(viewport.text_scale, 1.5);
}

#[test]
fn a_page_saves_only_the_graphics_and_the_text_scale() {
    let settings = PlayerSettings::from(&world()).for_page();

    let file: toml::Table = toml::to_string(&settings).unwrap().parse().unwrap();

    let mut names: Vec<_> = file.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(names, ["graphics", "ui", "version"]);
}
