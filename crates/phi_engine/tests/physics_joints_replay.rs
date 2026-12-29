//! The joints of the 3D and the 2D physics give one exact recording, which Chromium must give too.

#[path = "support/fixture_replay.rs"]
mod fixture_replay;

use std::collections::BTreeMap;

use fixture_replay::FixtureReplay;
use phi_core::{App, Name, Transform2D, Transform3D, Vec3};
use phi_engine::GameState;

const STEPS: usize = 300;

/// The limits of the hinges of the sprite body.
const HINGES: [(&str, [f32; 2]); 9] = [
    ("Head", [-40.0, 40.0]),
    ("Left arm", [-150.0, 60.0]),
    ("Left forearm", [-5.0, 140.0]),
    ("Left leg", [-40.0, 100.0]),
    ("Left shin", [-140.0, 5.0]),
    ("Right arm", [-150.0, 60.0]),
    ("Right forearm", [-5.0, 140.0]),
    ("Right leg", [-40.0, 100.0]),
    ("Right shin", [-140.0, 5.0]),
];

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

/// The angle of the entity around z in the space of its parent, from -180 to 180 degrees.
fn angle(app: &App, name: &str) -> f32 {
    let names = app.world.query::<Name>();
    let (entity, _) = names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap();
    let radians = match app.world.get_component::<Transform2D>(entity) {
        Some(transform) => transform.rotation,
        None => {
            let transform = app.world.get_component::<Transform3D>(entity).unwrap();
            let along = transform.rotation * Vec3::X;
            along.y.atan2(along.x)
        }
    };
    (radians.to_degrees() + 180.0).rem_euclid(360.0) - 180.0
}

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
        for [above, link] in [
            ["Hook", "Link 1"],
            ["Link 1", "Link 2"],
            ["Link 2", "Link 3"],
        ] {
            let length = beside(&state.positions, link, above).length();
            assert!(length < 0.52, "{link} is {length} from {above}");
        }
    }
}

#[test]
fn the_panels_and_the_sprite_body_end_in_their_limits() {
    let (replay, states) = play();
    let app = &replay.app;
    for panel in ["Panel", "Mirrored panel", "Panel 2D", "Mirrored panel 2D"] {
        let angle = angle(app, panel);
        // A mirror on the entity itself changes the side of its limits.
        let limit = if panel.starts_with("Mirrored") {
            80.0
        } else {
            -80.0
        };
        assert!((angle - limit).abs() < 1.0, "{panel} is at {angle}");
    }
    for (name, [min, max]) in HINGES {
        let angle = angle(app, name);
        assert!(
            (min - 1.0..max + 1.0).contains(&angle),
            "{name} is at {angle}"
        );
    }
    let [x, y] = states.last().unwrap().positions2d["Torso"];
    assert!(x > 3.9 && y < -2.8, "the torso ends at {x}, {y}");
    for step in 0..8 {
        let (edge, top) = (0.4 + 0.5 * step as f32, -0.4 * step as f32);
        let is_on_it = |place: [f32; 2]| {
            (edge - 0.5..edge).contains(&place[0]) && (top..top + 0.3).contains(&place[1])
        };
        let parts = || HINGES.iter().map(|(name, _)| *name).chain(["Torso"]);
        let mut places = states
            .iter()
            .flat_map(|state| parts().map(|name| state.positions2d[name]));
        assert!(places.any(is_on_it), "no part is near step {step}");
    }
}

#[test]
fn the_joints_replay_gives_its_recording_exactly() {
    let (replay, states) = play();
    replay.assert_recording(&states);
}
