//! The warden and the Glooms push the barrels of the courtyard.

use phi_core::{Transform3D, Vec2, Vec3};

use crate::game::{frames, Game, FRAME};
use crate::project::set_property;

const HALF_HEIGHT: f32 = 0.5;
/// A line along the south side of the courtyard with no obstacle between x = -9 and x = 9.
const OPEN_Z: f32 = 8.0;

/// Starts with a lantern that uses no oil, so the night does not end.
fn start(glooms: usize) -> Game {
    Game::start_with(|app| {
        set_property(app, "Night", "glooms", glooms.into());
        set_property(app, "Lantern", "oilPerSecond", 0.into());
    })
}

/// Puts the entity at this place on the ground and keeps its height.
fn put(game: &mut Game, name: &str, x: f32, z: f32) {
    let entity = game.entity(name);
    let place = &mut game
        .app
        .world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .position;
    (place.x, place.z) = (x, z);
}

fn ground(position: Vec3) -> Vec2 {
    Vec2::new(position.x, position.z)
}

#[test]
fn the_warden_pushes_a_barrel_and_the_barrel_stops_again() {
    let mut game = start(0);
    put(&mut game, "Barrel1", -5.0, OPEN_Z);
    put(&mut game, "Warden", -7.0, OPEN_Z);
    game.run(FRAME);

    game.walk(1.0, 0.0);
    game.run(2.0);
    let pushed = game.position("Barrel1");
    assert!(
        pushed.x > -5.0 + 2.0,
        "the warden did not push the barrel: {pushed}"
    );
    let gap = ground(pushed).distance(ground(game.position("Warden")));
    // The barrel has a radius of 0.375 m, and the warden has a radius of 0.45 m.
    assert!(gap > 0.8, "the warden is in the barrel, {gap} m from it");

    game.walk(0.0, 0.0);
    game.run(3.0);
    let stopped = game.position("Barrel1");
    game.run(1.0);
    assert_eq!(game.position("Barrel1"), stopped, "the barrel still moves");
    assert!(
        (stopped.y - HALF_HEIGHT).abs() < 0.03,
        "the barrel does not stand on the ground: {stopped}"
    );
}

/// Starts a night with one Gloom, which appears at the first gate at (-13, 0).
fn start_with_one_gloom() -> Game {
    start(1)
}

/// The number of frames until the Gloom is this close to the point.
fn frames_until_the_gloom_is_near(game: &mut Game, goal: Vec2, distance: f32) -> Option<u32> {
    (0..frames(60.0)).find(|_| {
        game.run(FRAME);
        ground(game.position("Gloom1")).distance(goal) <= distance
    })
}

#[test]
fn a_gloom_pushes_its_way_between_two_barrels_that_are_too_close_for_it() {
    let mut game = start_with_one_gloom();
    put(&mut game, "Gloom1", -6.0, OPEN_Z);
    // The gap between the barrels is 0.45 m, and a Gloom is 0.9 m wide.
    put(&mut game, "Barrel1", -4.0, OPEN_Z - 0.6);
    put(&mut game, "Barrel2", -4.0, OPEN_Z + 0.6);
    put(&mut game, "Warden", 0.0, OPEN_Z);

    let goal = Vec2::new(0.0, OPEN_Z);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    // The way of 5 m takes 2.3 s at the speed of the first night with nothing in the way.
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}

#[test]
fn a_gloom_gets_past_one_barrel_in_its_way() {
    let mut game = start_with_one_gloom();
    put(&mut game, "Gloom1", -6.0, OPEN_Z);
    put(&mut game, "Barrel1", -4.5, OPEN_Z);
    put(&mut game, "Warden", 0.0, OPEN_Z);

    let goal = Vec2::new(0.0, OPEN_Z);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    // The Gloom pushes the barrel to the warden, and then goes around it.
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}

#[test]
fn a_gloom_reaches_the_warden_when_it_pins_a_barrel_against_the_base_of_a_lamp() {
    let mut game = start_with_one_gloom();
    let lamp = game.position("Lamp2");
    put(&mut game, "Gloom1", lamp.x - 3.0, lamp.z);
    put(&mut game, "Barrel1", lamp.x - 0.4 - 0.375 - 0.02, lamp.z);
    put(&mut game, "Warden", lamp.x + 1.5, lamp.z);

    let goal = Vec2::new(lamp.x + 1.5, lamp.z);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}

#[test]
fn a_gloom_that_appears_on_a_barrel_gets_out_and_goes_to_the_warden() {
    let mut game = start_with_one_gloom();
    let gate = game.position("Gloom1");
    put(&mut game, "Barrel1", gate.x, gate.z);
    put(&mut game, "Warden", -8.0, 4.0);

    let goal = Vec2::new(-8.0, 4.0);
    let reached = frames_until_the_gloom_is_near(&mut game, goal, 1.0);
    assert!(
        reached.is_some_and(|count| count < frames(8.0)),
        "the Gloom reached the warden after {reached:?} frames"
    );
}
