//! The contact events of a small scene give one exact recording, which Chromium must give too.

#[path = "support/fixture_replay.rs"]
mod fixture_replay;

use fixture_replay::FixtureReplay;
use phi_engine::GameState;

const STEPS: usize = 300;

fn play() -> (FixtureReplay, Vec<GameState>) {
    let mut replay = FixtureReplay::load("physics_contact_replay");
    let states = (0..STEPS).map(|_| replay.step()).collect();
    replay.assert_no_script_error();
    (replay, states)
}

/// The enters, the exits and the entities that touch, as the scripts of `name` count them.
fn touches(state: &GameState, name: &str) -> [f32; 3] {
    state.positions[&format!("{name} touches")]
}

/// Only the floor asks for the events. The bottle breaks at its first touch.
#[test]
fn a_ball_that_bounces_gives_an_enter_and_an_exit_for_each_bounce() {
    let (_, states) = play();
    let end = states.last().unwrap();
    let [enters, exits, touching] = touches(end, "Ball");
    assert!(enters > 3.0, "{enters} bounces");
    assert_eq!([exits, touching], [enters - 1.0, 1.0]);
    assert!(!end.positions2d.contains_key("Bottle"));
    assert_eq!(touches(end, "Floor"), [enters + 1.0, exits, 1.0]);
    assert_eq!(touches(end, "Quiet ball"), [0.0; 3]);
}

/// Only the crate asks for the events. It sleeps before its jump.
#[test]
fn a_crate_that_jumps_gives_one_exit_and_one_more_enter() {
    let (_, states) = play();
    for name in ["Crate", "Ground"] {
        assert_eq!(touches(&states[170], name), [1.0, 0.0, 1.0], "{name}");
        assert_eq!(touches(&states[185], name), [1.0, 1.0, 0.0], "{name}");
        assert_eq!(touches(&states[STEPS - 1], name), [2.0, 1.0, 1.0], "{name}");
    }
}

#[test]
fn the_contact_replay_gives_its_recording_exactly() {
    let (replay, states) = play();
    replay.assert_recording(&states);
}
