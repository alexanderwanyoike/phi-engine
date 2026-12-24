//! The gamepad vibration of Lampwarden. The app has no window host, so no motor moves.

use phi_core::Transform3D;
use phi_input::{KeyCode, Vibration, VibrationStatus, VibrationStrength};

use crate::audio::assert_near;
use crate::game::{frames, Device, Game, FRAME};
use crate::project::set_property;
use crate::settings::{restart, OPENS};

/// `PULSES.gloomHit` of `pulses.ts`.
const GLOOM_HIT: (f32, f32, f32) = (0.9, 0.35, 0.25);
/// `PULSES.strengthCheck` of `pulses.ts`.
const STRENGTH_CHECK: (f32, f32, f32) = (0.6, 0.6, 0.15);
/// A hit takes 12 % of the oil. The lantern uses less than 0.001 in one frame.
const HIT_OIL: f32 = 0.1;
/// The time that a Gloom rests after an attack, as in `Gloom.ts`.
const REST_SECONDS: f32 = 2.6;

fn vibration(game: &Game) -> &Vibration {
    game.app.world.get_resource::<Vibration>().unwrap()
}

fn vibration_mut(game: &mut Game) -> &mut Vibration {
    game.app.world.get_resource_mut::<Vibration>().unwrap()
}

/// The levels and the time of each pulse in the log, before the strength of the player.
fn pulses(game: &Game) -> Vec<(f32, f32, f32)> {
    vibration(game)
        .log()
        .iter()
        .map(|pulse| (pulse.low, pulse.high, pulse.seconds))
        .collect()
}

#[test]
fn the_first_attack_of_a_gloom_gives_one_pulse_and_a_gloom_that_rests_or_misses_gives_none() {
    let mut game = Game::start_with(|app| {
        set_property(app, "Night", "glooms", 1.into());
        set_property(app, "Night", "extraGloomsEachNight", 0.into());
    });
    // Near the gate of Gloom1 at (-13, 0), so the Gloom comes to the warden at once.
    let warden = game.entity("Warden");
    let place = &mut game
        .app
        .world
        .get_component_mut::<Transform3D>(warden)
        .unwrap()
        .position;
    (place.x, place.z) = (-13.0, 2.2);

    let mut oil = game.oil();
    let mut hit = false;
    for frame in 0..frames(8.0) {
        game.run(FRAME);
        let used = oil - game.oil();
        oil = game.oil();
        if used > HIT_OIL {
            assert_eq!(pulses(&game), [GLOOM_HIT], "the first hit in frame {frame}");
            hit = true;
            break;
        }
        // The Gloom walks to the warden and is not yet near enough for an attack.
        assert_eq!(pulses(&game), [], "frame {frame} has no hit");
    }
    assert!(hit, "Gloom1 did not hit the warden");

    // The push of the hit moves the warden away, so the test holds the warden within the reach
    // of the Gloom. Then only the rest of the Gloom can stop a second attack.
    let gloom = game.entity("Gloom1");
    for frame in 0..frames(REST_SECONDS - 0.2) {
        let near = game
            .app
            .world
            .get_component::<Transform3D>(gloom)
            .unwrap()
            .position;
        let place = &mut game
            .app
            .world
            .get_component_mut::<Transform3D>(warden)
            .unwrap()
            .position;
        (place.x, place.z) = (near.x + 0.5, near.z);
        game.run(FRAME);
        let used = oil - game.oil();
        oil = game.oil();
        assert!(used < HIT_OIL, "a second hit in frame {frame} of the rest");
        assert_eq!(pulses(&game), [GLOOM_HIT], "frame {frame} of the rest");
    }
}

/// Moves the focus to the vibration slider of the settings, and gives its value.
fn focus_the_vibration_slider(game: &mut Game) -> f32 {
    let slider = game
        .slider("Vibration")
        .unwrap_or_else(|| panic!("the settings have no Vibration slider in {}", game.screen()));
    game.focus(slider, Device::Keyboard);
    game.slider_value(slider)
}

#[test]
fn the_vibration_slider_sets_the_strength_and_plays_one_short_pulse() {
    for (menu, open) in OPENS {
        let mut game = Game::from_title();
        open(&mut game);
        assert_eq!(focus_the_vibration_slider(&mut game), 100.0, "{menu}");

        game.tap_key(KeyCode::Left);

        assert_near(vibration(&game).strength().get(), 0.9, menu);
        assert_eq!(pulses(&game), [STRENGTH_CHECK], "{menu}");
    }
}

#[test]
fn a_drag_of_the_vibration_slider_leaves_one_live_pulse() {
    // A pad with no device: the test reads the levels, and no motor moves.
    let mut game = Game::from_title_with(|app| {
        let vibration = app.world.get_resource_mut::<Vibration>().unwrap();
        vibration.set_pad(VibrationStatus::Ready);
    });
    game.press("Settings", Device::Keyboard);
    focus_the_vibration_slider(&mut game);

    // Each step comes before the pulse of the step before it ends.
    for _ in 0..5 {
        game.tap_key(KeyCode::Left);
    }

    assert_near(
        vibration(&game).motors().low(),
        0.6 * 0.5,
        "one pulse at the strength 0.5",
    );
    assert_eq!(pulses(&game).len(), 5);
}

#[test]
fn the_settings_have_no_vibration_slider_where_vibration_is_unsupported() {
    let mut game = Game::from_title_with(|app| {
        let vibration = app.world.get_resource_mut::<Vibration>().unwrap();
        vibration.set_pad(VibrationStatus::Unsupported);
    });
    game.press("Settings", Device::Keyboard);
    assert!(game.slider("Music").is_some(), "{}", game.screen());
    assert!(game.slider("Vibration").is_none(), "{}", game.screen());
}

#[test]
fn the_vibration_slider_shows_a_strength_that_a_tool_set_while_the_settings_were_closed() {
    let mut game = Game::from_title();
    vibration_mut(&mut game).set_strength(VibrationStrength::new(0.5).unwrap());
    game.run(FRAME);

    game.press("Settings", Device::Keyboard);
    assert_eq!(focus_the_vibration_slider(&mut game), 50.0);
}

#[test]
fn the_vibration_strength_of_the_settings_stays_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let mut game = Game::from_title_in(folder.path());
    game.press("Settings", Device::Keyboard);
    focus_the_vibration_slider(&mut game);
    game.tap_key(KeyCode::Left);
    game.press("Back", Device::Keyboard);

    let mut game = restart(game, folder.path());
    assert_near(vibration(&game).strength().get(), 0.9, "after a restart");
    game.press("Settings", Device::Keyboard);
    assert_eq!(focus_the_vibration_slider(&mut game), 90.0);
}
