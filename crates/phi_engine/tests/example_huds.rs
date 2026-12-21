//! Runs the arcade examples without a window, and reads the HUD that their scripts make.

mod support;

use std::path::Path;

use phi_core::App;
use phi_engine::ui::FontPath;
use phi_engine::LoadedProject;
use phi_script::ScriptRuntime;
use support::{styled_text, Screen};

/// Runs one second of the example.
fn app_after_one_second(example: &str) -> App {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(example);
    let mut app = LoadedProject::load(dir)
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads");
    app.startup();
    app.step_frames(60, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    app
}

fn screen_after_one_second(example: &str) -> Screen {
    Screen::read(&app_after_one_second(example), None)
}

#[test]
fn the_neon_survivors_hud_shows_the_health_the_level_the_dash_and_the_score() {
    let screen = screen_after_one_second("neon_survivors");
    for part in ["HP 5/5", "Level 1", "Dash", "Score "] {
        assert!(screen.shows(part), "no {part:?} in {screen}");
    }
    assert_eq!(
        screen.bars.len(),
        3,
        "health, experience and dash: {screen}"
    );
    assert_eq!(screen.bars[0], 1.0, "full health: {screen}");
}

#[test]
fn the_neon_survivors_score_is_in_the_project_font_with_an_outline() {
    let app = app_after_one_second("neon_survivors");
    let (score, _) = styled_text(&app, "Score ").expect("the score text");
    assert_eq!(
        score.font,
        Some(FontPath::new("fonts/Exo2-Regular.ttf")),
        "{score:?}"
    );
    assert!(score.outline.is_some(), "{score:?}");
}

#[test]
fn a_level_up_shows_a_glowing_callout() {
    let mut app = app_after_one_second("neon_survivors");
    let mut seconds = 1;
    while !Screen::read(&app, None).shows("Level 2") {
        assert!(seconds < 60, "no level up in {seconds} seconds");
        app.step_frames(60, 1.0 / 60.0);
        seconds += 1;
    }
    let (callout, layer) = styled_text(&app, "Level 2!").expect("the level up callout");
    assert!(layer.bloom, "{layer:?}");
    assert!(callout.emissive > 1.0, "{callout:?}");
}

#[test]
fn the_crystal_runner_hud_shows_the_hull_the_boost_the_level_and_the_score() {
    let screen = screen_after_one_second("crystal_runner_3d");
    for part in ["Hull 4/4", "Boost", "Level 1", "Score 0"] {
        assert!(screen.shows(part), "no {part:?} in {screen}");
    }
    assert_eq!(screen.bars, [1.0, 1.0], "a full hull and boost: {screen}");
}

#[test]
fn the_neon_survivors_minimap_shows_its_own_camera_and_player_icon() {
    use phi_core::Name;
    use phi_render::{FrameDesc, ViewCamera};
    use phi_scene::{RenderTextureSize, TextureLink, ViewLayer, ViewLayerNames};
    use phi_ui::{UiGraphic, UiViewport};

    let app = app_after_one_second("neon_survivors");
    let frame = FrameDesc::extract(&app.world);
    let map = frame
        .render_textures
        .iter()
        .find(|texture| texture.name == "minimap")
        .expect("the minimap target");
    assert_eq!(map.size, RenderTextureSize::Pixels(256, 256));
    let view = frame
        .views
        .iter()
        .find(|view| view.target == map.id)
        .expect("the map camera");
    let ViewCamera::TwoD(camera) = view.camera else {
        panic!("the map uses a 2D camera");
    };
    let names = app.world.get_resource::<ViewLayerNames>().unwrap();
    let minimap = names.layer("minimap").unwrap();
    assert!(camera.layer_mask.includes(minimap.bit()));
    assert!(camera.layer_mask.includes(ViewLayer::default().bit()));
    assert!(camera.half_height > frame.camera_2d.half_height);
    assert!(!frame.camera_2d.layer_mask.includes(minimap.bit()));
    let icon = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "MinimapPlayerIcon")
        .unwrap()
        .0;
    assert_eq!(app.world.get_component::<ViewLayer>(icon), Some(&minimap));
    assert!(frame
        .sprites
        .iter()
        .any(|sprite| sprite.entity == Some(icon)));
    let image = frame
        .ui
        .layers()
        .flat_map(|(layer, _)| &layer.graphics)
        .find_map(|graphic| match graphic {
            UiGraphic::Image(image) if image.source == TextureLink::Render(map.id) => Some(image),
            _ => None,
        })
        .expect("the HUD shows the map");
    let viewport = app.world.get_resource::<UiViewport>().unwrap();
    assert!(image.rect.x > viewport.width as f32 * 0.5);
    assert!(image.rect.x + image.rect.width <= viewport.width as f32);
}
