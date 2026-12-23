//! Each scene and screen of Lampwarden fits the screen and has enough contrast at each window
//! size and text scale.

use phi_engine::ui::{FontPath, UiLayout, UiTree};
use phi_input::KeyCode;
use phi_script::QuitControl;
use phi_ui::UiViewport;

use crate::game::{Device, Game, FRAME};
use crate::project::set_property;
use crate::settings::{block_saves, finish_save, NOTICE, OPENS};
use crate::support::styled_text;

const SIZES: [(u32, u32); 3] = [(1280, 720), (1920, 1080), (2560, 1440)];
const TEXT_SCALES: [f32; 2] = [1.0, 2.0];

/// Lays out the screen at each size and text scale, and fails on an element that is not fully
/// on the screen or on too little contrast.
fn check_each_size(game: &mut Game, screen: &str) {
    for (width, height) in SIZES {
        for text_scale in TEXT_SCALES {
            let viewport = game.app.world.get_resource_mut::<UiViewport>().unwrap();
            viewport.resize(width, height, 1.0);
            viewport.set_text_scale(text_scale).unwrap();
            game.run(FRAME);

            let at = format!("{screen} at {width}x{height}, text scale {text_scale}");
            let layout = game.app.world.get_resource::<UiLayout>().unwrap();
            assert_eq!(layout.overflow_report(), [], "{at}");
            let tree = game.app.world.get_resource::<UiTree>().unwrap();
            assert_eq!(tree.contrast_report(), [], "{at}");
        }
    }
}

#[test]
fn the_title_is_in_the_project_font_with_an_outline_in_a_bloom_layer() {
    let game = Game::from_title();
    let (title, layer) = styled_text(&game.app, "Lampwarden").expect("the title text");
    assert_eq!(
        title.font,
        Some(FontPath::new("fonts/Bangers-Regular.ttf")),
        "{title:?}"
    );
    assert!(title.outline.is_some(), "{title:?}");
    assert!(layer.bloom, "{layer:?}");
}

#[test]
fn the_title_and_its_settings_fit_at_each_size() {
    // A host that can close the game adds Quit, so the title menu is at its tallest.
    let mut game = Game::from_title_with(|app| {
        app.insert_resource(QuitControl::allowed());
    });
    assert!(game.button("Quit").is_some(), "{}", game.screen());
    check_each_size(&mut game, "the title");

    game.press("Settings", Device::Keyboard);
    check_each_size(&mut game, "the settings of the title");
}

#[test]
fn the_hud_with_the_light_prompt_fits_at_each_size() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 1.4);
    assert!(!game.prompt().texts.is_empty(), "no light prompt");

    check_each_size(&mut game, "the HUD");
}

#[test]
fn the_pause_menu_and_its_settings_fit_at_each_size() {
    let mut game = Game::start_without_glooms();
    game.tap_key(KeyCode::Escape);
    check_each_size(&mut game, "the pause menu");

    game.press("Settings", Device::Keyboard);
    check_each_size(&mut game, "the settings of the pause menu");
}

#[test]
fn the_dawn_and_the_win_fit_at_each_size() {
    let mut game = Game::start_with(|app| {
        set_property(app, "Night", "glooms", 0.into());
        set_property(app, "Night", "extraGloomsEachNight", 0.into());
        set_property(app, "Night", "nights", 2.into());
    });
    game.light_every_lamp();
    assert!(game.message().contains("Dawn"), "{}", game.message());
    check_each_size(&mut game, "the dawn");

    game.next_night();
    game.light_every_lamp();
    assert!(
        game.message().contains("You kept the light"),
        "{}",
        game.message()
    );
    check_each_size(&mut game, "the win");
}

#[test]
fn the_loss_fits_at_each_size() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 3.0);
    game.hold("light", true);
    game.run(45.0);
    assert!(game.message().contains("went out"), "{}", game.message());

    check_each_size(&mut game, "the loss");
}

#[test]
fn the_display_page_and_its_prompt_fit_at_each_size() {
    for (menu, open) in OPENS {
        let mut game = Game::from_title();
        open(&mut game);
        game.press("Display", Device::Keyboard);
        check_each_size(&mut game, &format!("the display page of {menu}"));

        game.focus(game.choice("Window").unwrap(), Device::Keyboard);
        game.tap_key(KeyCode::Right);
        assert!(game.button("Keep").is_some(), "{}", game.screen());
        check_each_size(&mut game, &format!("the prompt of {menu}"));
    }
}

#[test]
fn a_menu_with_the_notice_of_a_failed_save_fits_at_each_size() {
    for (menu, open) in OPENS {
        let folder = tempfile::tempdir().unwrap();
        let mut game = Game::from_title_in(folder.path());
        block_saves(folder.path());
        open(&mut game);
        game.press("Back", Device::Keyboard);
        finish_save(&mut game);
        assert!(game.screen().shows(NOTICE), "{}", game.screen());
        check_each_size(&mut game, &format!("the notice of {menu}"));
    }
}
