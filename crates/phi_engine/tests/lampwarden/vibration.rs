//! The gamepad vibration of Lampwarden. The app has no window host, so no motor moves.

use phi_core::Transform3D;
use phi_input::Vibration;

use crate::game::{frames, Game, FRAME};
use crate::project::set_property;

/// `PULSES.gloomHit` of `pulses.ts`.
const GLOOM_HIT: (f32, f32, f32) = (0.9, 0.35, 0.25);
/// A hit takes 12 % of the oil. The lantern uses less than 0.001 in one frame.
const HIT_OIL: f32 = 0.1;
/// The time that a Gloom rests after an attack, as in `Gloom.ts`.
const REST_SECONDS: f32 = 2.6;

fn vibration(game: &Game) -> &Vibration {
    game.app.world.get_resource::<Vibration>().unwrap()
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
