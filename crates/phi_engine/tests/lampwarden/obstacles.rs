//! The warden and the Glooms walk around the walls, the crates, the barrels, the planters and the
//! bases of the hearth and the lamps.

use phi_core::{Transform3D, Vec2, Vec3};

use crate::game::{frames, Game, FRAME};
use crate::ground::{assert_on_the_ground, WARDEN_HALF_HEIGHT};
use crate::safe_margin;
const WARDEN_RADIUS: f32 = 0.45;
/// The inner faces of the north and the south wall are this far from the centre.
const INNER_WALL_Z: f32 = 10.0;

fn ground(position: Vec3) -> Vec2 {
    Vec2::new(position.x, position.z)
}

fn assert_at_warden_height(game: &Game, when: &str) {
    let y = game.position("Warden").y;
    assert_on_the_ground(
        y,
        WARDEN_HALF_HEIGHT,
        safe_margin(game, "Warden"),
        &format!("the warden {when}"),
    );
}

#[test]
fn the_warden_slides_along_a_wall_when_it_walks_into_the_wall_at_an_angle() {
    let mut game = Game::start_without_glooms();
    game.walk_to_point(Vec3::new(-3.0, WARDEN_HALF_HEIGHT, 2.2), 0.1);
    game.walk_to_point(Vec3::new(-4.0, WARDEN_HALF_HEIGHT, -8.0), 0.1);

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
    game.walk_to_point(Vec3::new(-4.5, WARDEN_HALF_HEIGHT, 0.3), 0.1);

    let goal = Vec2::new(-10.3, 0.3);
    for frame in 0..frames(10.0) {
        let warden = ground(game.position("Warden"));
        // The planter has a radius of 0.95 m, and the warden has a radius of 0.45 m.
        assert!(
            warden.distance(planter) > 1.4 - 0.02,
            "in frame {frame} the warden is in the planter at {warden}"
        );
        if warden.distance(goal) <= 0.2 {
            assert_at_warden_height(&game, "behind the planter");
            return;
        }
        let direction = (goal - warden).normalize();
        game.walk(direction.x, direction.y);
        game.run(FRAME);
    }
    panic!("the warden did not get behind the planter in 10 seconds");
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

    // The warden starts 2 m north of the lamp and walks into its base.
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
    let gap = ground(lamp).distance(ground(game.position("Warden")));
    // The base of a lamp has a radius of 0.4 m.
    assert!(
        gap > 0.4 + WARDEN_RADIUS - 0.005,
        "the warden is in the base of the lamp, {gap} m from its centre"
    );
    assert_at_warden_height(&game, "at the base of the lamp");
}

#[test]
fn the_warden_stays_inside_the_north_wall_while_a_gloom_pushes_it_into_the_wall() {
    let mut game = Game::start();
    // Gloom1 sees the warden from its gate at (-13, 0) and follows it to the wall from the south,
    // so each hit pushes the warden north into the wall.
    let warden = game.entity("Warden");
    let place = &mut game
        .app
        .world
        .get_component_mut::<Transform3D>(warden)
        .unwrap()
        .position;
    (place.x, place.z) = (-11.0, -6.0);
    let oil_before = game.oil();

    game.walk(0.0, -1.0);
    for frame in 0..frames(8.0) {
        game.run(FRAME);
        let warden = game.position("Warden");
        assert!(
            warden.z >= -INNER_WALL_Z + WARDEN_RADIUS - 0.02,
            "in frame {frame} the warden is in the north wall at {warden}"
        );
    }
    // The lantern uses 2.6 % of its oil each second, and each hit of a Gloom takes 12 %.
    let used = oil_before - game.oil();
    assert!(
        used > 0.21 + 0.1,
        "no Gloom hit the warden: it used {used} of the oil"
    );
}

#[test]
fn a_gloom_walks_around_a_planter_to_reach_the_warden() {
    let mut game = Game::start();
    let planter = ground(game.position("Planter8"));
    game.walk_to_point(Vec3::new(5.5, WARDEN_HALF_HEIGHT, 0.3), 0.1);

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
