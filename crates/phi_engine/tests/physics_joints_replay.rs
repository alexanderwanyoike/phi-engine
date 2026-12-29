//! The joints of the 3D and the 2D physics give one exact recording, which Chromium must give too.

#[path = "support/fixture_replay.rs"]
mod fixture_replay;

use std::collections::BTreeMap;

use fixture_replay::FixtureReplay;
use phi_core::{Name, Transform2D, Vec3};
use phi_engine::GameState;

const STEPS: usize = 300;

fn play() -> (FixtureReplay, Vec<GameState>) {
    let mut replay = FixtureReplay::load("physics_joints_replay");
    let states = (0..STEPS).map(|_| replay.step()).collect();
    replay.assert_no_script_error();
    (replay, states)
}

/// The place of `name` in the space of `base`, which does not turn.
fn beside(positions: &BTreeMap<String, [f32; 3]>, name: &str, base: &str) -> Vec3 {
    Vec3::from_array(positions[name]) - Vec3::from_array(positions[base])
}

/// The largest change of the distance to the joint point, for each body with a joint.
#[test]
fn each_joint_holds_its_body_to_the_moving_base() {
    let (_, states) = play();
    for state in &states {
        for suffix in ["", " 2D"] {
            let place = |name: &str| {
                beside(
                    &state.positions,
                    &format!("{name}{suffix}"),
                    &format!("Drone{suffix}"),
                )
            };
            for (panel, side) in [("Panel", 1.0), ("Mirrored panel", -1.0)] {
                let radius = (place(panel) - Vec3::X * 0.4 * side).length();
                assert!((radius - 0.4).abs() < 0.02, "{panel}{suffix}: {radius}");
            }
            let cargo = place("Cargo");
            assert!(
                cargo.x.abs() < 0.02 && (-1.32..-0.53).contains(&cargo.y),
                "{cargo}"
            );
            assert!(place("Antenna").distance(Vec3::Y * 0.6) < 0.02);
        }
        let mut above = "Hook";
        for link in ["Link 1", "Link 2", "Link 3"] {
            let length = beside(&state.positions, link, above).length();
            assert!(length < 0.52, "{link} is {length} from {above}");
            above = link;
        }
    }
}

#[test]
fn the_sprite_body_goes_down_the_steps() {
    let (replay, states) = play();
    let [x, y] = states.last().unwrap().positions2d["Torso"];
    assert!(x > 2.85 && y < -1.5, "the torso ends at {x}, {y}");
    let world = &replay.app.world;
    let turn = |name: &str| {
        let names = world.query::<Name>().into_iter();
        let (entity, _) = names.filter(|(_, found)| found.0 == name).last().unwrap();
        let angle = world.get_component::<Transform2D>(entity).unwrap().rotation;
        (angle.to_degrees() + 180.0).rem_euclid(360.0) - 180.0
    };
    for (name, [min, max]) in [
        ("Left forearm", [-5.0, 140.0]),
        ("Right forearm", [-5.0, 140.0]),
        ("Left shin", [-140.0, 5.0]),
        ("Right shin", [-140.0, 5.0]),
    ] {
        let angle = turn(name);
        assert!(
            (min - 1.0..max + 1.0).contains(&angle),
            "{name} is at {angle}"
        );
    }
}

#[test]
fn the_joints_replay_gives_its_recording_exactly() {
    let (replay, states) = play();
    replay.assert_recording(&states);
}
