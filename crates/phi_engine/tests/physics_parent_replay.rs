#[path = "support/fixture_replay.rs"]
mod fixture_replay;

use fixture_replay::FixtureReplay;

#[test]
fn a_rotating_parent_and_its_platform_give_the_recorded_crate_positions() {
    let mut replay = FixtureReplay::load("physics_parent_replay");
    let states: Vec<_> = (0..90).map(|_| replay.step()).collect();
    replay.assert_no_script_error();
    let last = &states.last().unwrap().positions["Crate"];
    assert!(
        last[2] < -0.3 && last[1] > 0.5,
        "the crate moved with the platform: {last:?}"
    );
    replay.assert_recording(&states);
}
