#[path = "support/fixture_replay.rs"]
mod fixture_replay;

use fixture_replay::FixtureReplay;
use phi_core::{Name, Transform3D};

#[test]
fn a_compound_body_falls_and_keeps_its_child_shapes() {
    let mut replay = FixtureReplay::load("physics_compound_replay");
    let states: Vec<_> = (0..120).map(|_| replay.step()).collect();
    replay.assert_no_script_error();
    let app = &replay.app;
    let final_positions = &states.last().unwrap().positions;
    assert!((final_positions["Compound"][1] - 0.5).abs() < 0.03);
    for (name, expected) in [("Left", [-1.0, 0.0, 0.0]), ("Right", [1.0, 0.0, 0.0])] {
        let child = app
            .world
            .query::<Name>()
            .into_iter()
            .find(|(_, candidate)| candidate.0 == name)
            .unwrap()
            .0;
        assert_eq!(
            app.world
                .get_component::<Transform3D>(child)
                .unwrap()
                .position
                .to_array(),
            expected
        );
        assert!((final_positions[name][1] - final_positions["Compound"][1]).abs() < 0.03);
    }

    replay.assert_recording(&states);
}
