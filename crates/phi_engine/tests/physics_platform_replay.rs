#[path = "support/fixture_replay.rs"]
mod fixture_replay;

use fixture_replay::FixtureReplay;

#[test]
fn a_lift_that_turns_gives_the_recorded_positions_of_its_characters() {
    let mut replay = FixtureReplay::load("physics_platform_replay");
    let states: Vec<_> = (0..120).map(|_| replay.step()).collect();
    replay.assert_no_script_error();
    let last = &states.last().unwrap().positions;
    let (lift, rider, jumper) = (&last["Lift"], &last["Rider"], &last["Jumper"]);
    assert!(lift[1] == 1.25, "the lift went up: {lift:?}");
    assert!(
        rider[2] < -0.8 && (rider[1] - 2.26).abs() < 0.001,
        "the rider turned and went up with the lift: {rider:?}"
    );
    assert!(
        states[45].positions["Jumper"][1] > 2.0 && (jumper[1] - 2.26).abs() < 0.001,
        "the jumper left the lift and landed on it: {jumper:?}"
    );
    replay.assert_recording(&states);
}
