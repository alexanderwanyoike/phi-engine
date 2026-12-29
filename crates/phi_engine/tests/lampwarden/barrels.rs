//! The warden and the Glooms push the barrels of the courtyard.

use phi_core::{Transform3D, Vec2, Vec3};

use crate::game::{Game, FRAME};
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
