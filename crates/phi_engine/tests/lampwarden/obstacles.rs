//! The warden and the Glooms walk around the walls, the crates, the barrels, the planters and the
//! bases of the hearth and the lamps.

use phi_core::{Transform3D, Vec2, Vec3};

use crate::game::{frames, Game, FRAME};

/// The height of the centre of the warden, which stays the same because nothing lifts it.
const WARDEN_HEIGHT: f32 = 0.7;
const WARDEN_RADIUS: f32 = 0.45;
/// The inner face of each wall of the courtyard is this far from the centre.
const INNER_WALL_X: f32 = 14.0;
const INNER_WALL_Z: f32 = 10.0;

fn ground(position: Vec3) -> Vec2 {
    Vec2::new(position.x, position.z)
}

fn assert_at_warden_height(game: &Game, when: &str) {
    let y = game.position("Warden").y;
    assert!(
        (y - WARDEN_HEIGHT).abs() < 1e-4,
        "the warden is at a height of {y} {when}"
    );
}

#[test]
fn the_warden_slides_along_a_wall_when_it_walks_into_the_wall_at_an_angle() {
    let mut game = Game::start_without_glooms();
    game.walk_to_point(Vec3::new(-3.0, WARDEN_HEIGHT, 2.2), 0.1);
    game.walk_to_point(Vec3::new(-4.0, WARDEN_HEIGHT, -8.0), 0.1);

    game.walk(-1.0, -1.0);
    game.run(1.0);
    let at_wall = game.position("Warden");
    assert!(
        (at_wall.z + INNER_WALL_Z - WARDEN_RADIUS).abs() < 0.02,
        "the warden is not at the north wall: {at_wall}"
    );

    game.run(0.5);
    let slid = game.position("Warden");
    assert!(
        at_wall.x - slid.x > 1.0,
        "the warden did not slide along the wall: from {at_wall} to {slid}"
    );
    assert!(
        (slid.z - at_wall.z).abs() < 0.02,
        "the warden left the wall: {slid}"
    );
    assert_at_warden_height(&game, "after the slide");
}

#[test]
fn the_warden_walks_around_a_planter_to_a_place_behind_it() {
    let mut game = Game::start_without_glooms();
    let planter = ground(game.position("Planter7"));
    game.walk_to_point(Vec3::new(-4.5, WARDEN_HEIGHT, 0.3), 0.1);

    game.walk_to_point(Vec3::new(-10.3, WARDEN_HEIGHT, 0.3), 0.2);
    let behind = ground(game.position("Warden"));
    assert!(
        behind.distance(planter) > 1.4 - 0.02,
        "the warden is in the planter"
    );
    assert_at_warden_height(&game, "behind the planter");
}

#[test]
fn the_warden_does_not_step_onto_the_south_wall_or_the_base_of_a_lamp() {
    let mut game = Game::start_without_glooms();
    game.walk(0.0, 1.0);
    game.run(3.0);
    let at_wall = game.position("Warden");
    assert!(
        (at_wall.z - INNER_WALL_Z + WARDEN_RADIUS).abs() < 0.02,
        "the warden is not at the south wall: {at_wall}"
    );
    assert_at_warden_height(&game, "at the south wall");

    // The warden starts on the line to the lamp, because a walk that is a bit to the side goes
    // around the round base.
    let lamp = game.position("Lamp2");
    let warden = game.entity("Warden");
    let place = &mut game
        .app
        .world
        .get_component_mut::<Transform3D>(warden)
        .unwrap()
        .position;
    (place.x, place.z) = (lamp.x, lamp.z - 2.0);
    game.walk(0.0, 1.0);
    game.run(1.5);
    let gap = lamp.z - game.position("Warden").z;
    // The base of a lamp has a radius of 0.4 m.
    assert!(
        (gap - 0.4 - WARDEN_RADIUS).abs() < 0.02,
        "the warden stopped {gap} m from the lamp"
    );
    assert_at_warden_height(&game, "at the base of the lamp");
}

#[test]
fn the_warden_stays_inside_the_walls_while_a_gloom_pushes_it() {
    let mut game = Game::start();
    game.walk_to_point(Vec3::new(-13.0, WARDEN_HEIGHT, 2.2), 0.1);
    let oil_before = game.oil();

    game.walk(-1.0, 0.0);
    for frame in 0..frames(6.0) {
        game.run(FRAME);
        let warden = game.position("Warden");
        assert!(
            warden.x.abs() <= INNER_WALL_X - WARDEN_RADIUS + 0.02
                && warden.z.abs() <= INNER_WALL_Z - WARDEN_RADIUS + 0.02,
            "in frame {frame} the warden is in a wall at {warden}"
        );
    }
    // The lantern uses 2.6 % of its oil each second, and each hit of a Gloom takes 12 %.
    let used = oil_before - game.oil();
    assert!(
        used > 0.16 + 0.1,
        "no Gloom hit the warden: it used {used} of the oil"
    );
}

#[test]
fn a_gloom_walks_around_a_planter_to_reach_the_warden() {
    let mut game = Game::start();
    let planter = ground(game.position("Planter8"));
    game.walk_to_point(Vec3::new(5.5, WARDEN_HEIGHT, 0.3), 0.1);

    let mut reached = false;
    for frame in 0..frames(8.0) {
        game.run(FRAME);
        let gloom = ground(game.position("Gloom2"));
        // The planter has a radius of 0.95 m, and a Gloom has a radius of 0.45 m.
        assert!(
            gloom.distance(planter) > 1.4 - 0.02,
            "in frame {frame} Gloom2 is in the planter at {gloom}"
        );
        if gloom.distance(ground(game.position("Warden"))) <= 1.0 {
            reached = true;
            break;
        }
    }
    assert!(reached, "Gloom2 did not reach the warden");
}
