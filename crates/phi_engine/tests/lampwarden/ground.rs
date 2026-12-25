//! The warden and the Glooms stand on the ground of the courtyard. Gravity holds them on it, so
//! their height does not change when they push against an obstacle.

use phi_core::{Transform3D, Vec2, Vec3};
use phi_physics::{CharacterMove3D, CharacterMovement3D, PhysicsWorld3D};
use phi_scene::CharacterBody;

use crate::game::{frames, Game, FRAME};
use crate::project::set_property;
use crate::safe_margin;

/// The gravity of the scripts, in `examples/lampwarden/scripts/gravity.ts`.
const GRAVITY: f32 = 9.81;
/// The centre of the warden is this far above its foot.
pub const WARDEN_HALF_HEIGHT: f32 = 0.7;
/// The centre of a Gloom is this far above its foot.
pub const GLOOM_HALF_HEIGHT: f32 = 0.75;
/// The first moves put the warden on the ground, so the checks start after them.
const SETTLE: f32 = 0.1;
/// A probe makes a new physics world, so the long tests probe only each tenth frame. Each frame
/// still has its height check.
const LONG_PROBE_EVERY: u32 = 10;
/// In the measurements, a character was at most 0.0003 m from its rest height.
const HEIGHT_TOLERANCE: f32 = 0.001;
/// In a measurement, the height after 60 s of pushing was not lower than after 10 s, and a
/// slide went at most 0.0001 m below the rest height.
const DRIFT: f32 = 0.0005;

/// Starts with no Glooms and a lantern that uses no oil, so the night does not end.
fn game_without_glooms_or_loss() -> Game {
    Game::start_with(|app| {
        set_property(app, "Night", "glooms", 0.into());
        set_property(app, "Night", "extraGloomsEachNight", 0.into());
        set_property(app, "Lantern", "oilPerSecond", 0.into());
    })
}

/// Starts with a lantern that has 100 times its oil, so the night does not end in 60 s.
fn game_with_glooms_and_no_loss() -> Game {
    Game::start_with(|app| {
        set_property(app, "Lantern", "capacity", 10_000.into());
        set_property(app, "Lantern", "oil", 10_000.into());
    })
}

/// Moves a character to a place on the ground, before the next move.
fn place(game: &mut Game, name: &str, x: f32, z: f32) {
    let entity = game.entity(name);
    let position = &mut game
        .app
        .world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .position;
    (position.x, position.z) = (x, z);
}

/// Walks the warden at a point on the ground, so it pushes against what is between.
fn steer_at(game: &mut Game, x: f32, z: f32) {
    let warden = game.position("Warden");
    let offset = Vec2::new(x - warden.x, z - warden.z);
    let direction = offset.normalize_or_zero();
    game.walk(direction.x, direction.y);
}

/// Asks the controller again from the place after the move, in a new physics world of the same
/// scene. Thus the game does not change, but this is not the flag that the script got from its
/// own move.
fn move_again(game: &Game, name: &str, velocity: Vec3) -> CharacterMovement3D {
    let entity = game.entity(name);
    let world = &game.app.world;
    let transform = world.get_component::<Transform3D>(entity).unwrap();
    let mut copy = PhysicsWorld3D::default();
    copy.prepare_queries(world);
    copy.move_and_slide(&CharacterMove3D {
        entity,
        position: transform.position,
        rotation: transform.rotation,
        velocity,
        settings: *world.get_component::<CharacterBody>(entity).unwrap(),
        fixed_dt: FRAME,
    })
    .unwrap()
}

/// Runs the game and gives the height of the character after each frame. `steer` sets the input
/// before each frame. The move of each `probe_every`-th frame must end on the ground.
fn heights_on_the_ground(
    game: &mut Game,
    name: &str,
    seconds: f32,
    probe_every: u32,
    mut steer: impl FnMut(&mut Game),
) -> Vec<f32> {
    let mut last = game.position(name);
    let mut heights = Vec::new();
    for frame in 0..frames(seconds) {
        steer(game);
        game.run(FRAME);
        let place = game.position(name);
        if frame % probe_every == 0 {
            let mut velocity = (place - last) / FRAME;
            velocity.y = -GRAVITY * FRAME;
            let movement = move_again(game, name, velocity);
            assert!(
                movement.floor_normal.is_some_and(|normal| normal.y > 0.999),
                "in frame {frame}, {name} at {place} with velocity {velocity} has no floor: {movement:?}"
            );
        }
        heights.push(place.y);
        last = place;
    }
    heights
}

/// Physics keeps the foot a safe margin above the ground. The band is smaller than the margin, so
/// the old fixed height of the scripts, with no gap, is not in it.
pub fn assert_on_the_ground(height: f32, half_height: f32, margin: f32, what: &str) {
    let rest = half_height + margin;
    assert!(
        (height - rest).abs() <= HEIGHT_TOLERANCE,
        "{what} is at a height of {height}, and the rest height is {rest}"
    );
}

/// The height stays near the rest height in each frame, and it does not drift down.
fn assert_stays_on_the_ground(heights: &[f32], half_height: f32, margin: f32, name: &str) {
    for (frame, &height) in heights.iter().enumerate() {
        assert_on_the_ground(
            height,
            half_height,
            margin,
            &format!("in frame {frame} {name}"),
        );
    }
    let after_10_seconds = heights[frames(10.0) as usize];
    let last = heights[heights.len() - 1];
    assert!(
        last >= after_10_seconds - DRIFT,
        "{name} went down from {after_10_seconds} after 10 s to {last}"
    );
}

#[test]
fn the_warden_stays_on_the_ground_while_it_pushes_against_the_north_wall_for_60_seconds() {
    let mut game = game_without_glooms_or_loss();
    let margin = safe_margin(&game, "Warden");
    game.walk(0.0, -1.0);
    game.run(SETTLE);

    let heights = heights_on_the_ground(&mut game, "Warden", 60.0, LONG_PROBE_EVERY, |_| {});

    assert!(
        game.position("Warden").z < -9.0,
        "the warden is not at the north wall"
    );
    assert_stays_on_the_ground(&heights, WARDEN_HALF_HEIGHT, margin, "the warden");
}

/// The warden starts at `start` and walks for 20 s at `target`, through the obstacle.
fn assert_stays_on_the_ground_at(obstacle: &str, start: Vec2, target: Vec2) {
    let mut game = game_without_glooms_or_loss();
    let margin = safe_margin(&game, "Warden");
    place(&mut game, "Warden", start.x, start.y);
    game.run(SETTLE);

    let heights = heights_on_the_ground(&mut game, "Warden", 20.0, LONG_PROBE_EVERY, |game| {
        steer_at(game, target.x, target.y);
    });

    let what = format!("the warden at {obstacle}");
    assert_stays_on_the_ground(&heights, WARDEN_HALF_HEIGHT, margin, &what);
}

#[test]
fn the_warden_stays_on_the_ground_while_it_pushes_against_the_hearth_for_20_seconds() {
    assert_stays_on_the_ground_at("the hearth", Vec2::new(0.0, 2.2), Vec2::new(0.0, 0.0));
}

#[test]
fn the_warden_stays_on_the_ground_while_it_pushes_against_the_base_of_a_lamp_for_20_seconds() {
    let (start, target) = (Vec2::new(-10.5, 4.5), Vec2::new(-10.5, 6.5));
    assert_stays_on_the_ground_at("the base of a lamp", start, target);
}

#[test]
fn the_warden_stays_on_the_ground_while_it_pushes_against_the_west_wall_for_20_seconds() {
    let (start, target) = (Vec2::new(-12.0, 1.0), Vec2::new(-16.0, 1.0));
    assert_stays_on_the_ground_at("the west wall", start, target);
}

#[test]
fn the_warden_stays_on_the_ground_while_it_pushes_into_a_corner_with_a_crate_for_20_seconds() {
    let (start, target) = (Vec2::new(-11.0, -8.6), Vec2::new(-13.3, -9.4));
    assert_stays_on_the_ground_at("a crate in a corner", start, target);
}

#[test]
fn the_warden_stays_on_the_ground_while_it_pushes_against_a_planter_for_20_seconds() {
    assert_stays_on_the_ground_at("a planter", Vec2::new(-5.0, 0.4), Vec2::new(-7.4, 0.0));
}

#[test]
fn a_gloom_stays_on_the_ground_while_it_hunts_the_warden_at_the_north_wall_for_20_seconds() {
    let mut game = game_with_glooms_and_no_loss();
    place(&mut game, "Warden", -11.0, -5.0);
    let margin = safe_margin(&game, "Gloom1");
    game.walk(-0.3, -1.0);
    game.run(SETTLE);

    let heights = heights_on_the_ground(&mut game, "Gloom1", 20.0, LONG_PROBE_EVERY, |_| {});

    assert!(
        game.oil() < 1.0,
        "no Gloom hit the warden, so the Gloom did not hunt it"
    );
    assert_stays_on_the_ground(&heights, GLOOM_HALF_HEIGHT, margin, "Gloom1");
}

/// A Gloom goes back to its gate when it cannot see the warden. The warden stands where no
/// gate of the first night can see it.
fn gloom_goes_home_from(x: f32, z: f32) -> (Game, Vec<f32>) {
    let mut game = game_with_glooms_and_no_loss();
    place(&mut game, "Warden", 3.0, -6.0);
    place(&mut game, "Gloom1", x, z);
    let heights = heights_on_the_ground(&mut game, "Gloom1", 10.0, 1, |_| {});
    let gloom = game.position("Gloom1");
    let gate = game.position("Gate1");
    assert!(
        Vec2::new(gloom.x - gate.x, gloom.z - gate.z).length() < 0.3,
        "Gloom1 is at {gloom}, not at its gate {gate}"
    );
    (game, heights)
}

#[test]
fn a_gloom_walks_around_a_planter_back_to_its_gate_on_the_ground() {
    // The planter is round, and the gate is behind it at z = 0. A walk at its exact middle has no
    // side, so a Gloom at z = 0 stays there, and this is correct.
    let (game, heights) = gloom_goes_home_from(-5.5, 0.001);
    let margin = safe_margin(&game, "Gloom1");
    for (frame, &height) in heights.iter().enumerate() {
        let what = format!("in frame {frame} Gloom1");
        assert_on_the_ground(height, GLOOM_HALF_HEIGHT, margin, &what);
    }
}

/// On the flat ground, the speed does not drop for a step, as it would at a seam or a false wall.
#[test]
fn the_warden_and_a_gloom_walk_on_the_ground_with_no_stop() {
    let mut game = game_without_glooms_or_loss();
    game.walk(1.0, 0.0);
    // The warden reaches its walk speed of 4.4 m/s in the first half second.
    game.run(0.5);
    let mut last = game.position("Warden");
    for frame in 0..frames(1.5) {
        game.run(FRAME);
        let place = game.position("Warden");
        let step = Vec2::new(place.x - last.x, place.z - last.z).length();
        assert!(
            (step - 4.4 * FRAME).abs() < 0.01 * 4.4 * FRAME,
            "in frame {frame} the warden moved {step} m at {place}"
        );
        let movement = move_again(&game, "Warden", Vec3::new(4.4, -GRAVITY * FRAME, 0.0));
        assert!(
            movement.wall_normal.is_none(),
            "in frame {frame} the free ground at {place} has a wall: {movement:?}"
        );
        last = place;
    }

    // A straight way back to the gate, with no obstacle on it.
    let mut game = game_with_glooms_and_no_loss();
    place(&mut game, "Warden", 3.0, -6.0);
    place(&mut game, "Gloom1", -8.5, 5.0);
    game.run(FRAME);
    let speed = {
        let first = game.position("Gloom1");
        game.run(FRAME);
        let second = game.position("Gloom1");
        Vec2::new(second.x - first.x, second.z - first.z).length() / FRAME
    };
    let mut last = game.position("Gloom1");
    for frame in 0..frames(1.0) {
        game.run(FRAME);
        let place = game.position("Gloom1");
        let step = Vec2::new(place.x - last.x, place.z - last.z).length();
        assert!(
            (step - speed * FRAME).abs() < 0.01 * speed * FRAME,
            "in frame {frame} Gloom1 moved {step} m at {place}, not {speed} m/s"
        );
        last = place;
    }
}

/// Moves a character up from its place, before the next move.
fn lift(game: &mut Game, name: &str, height: f32) {
    let entity = game.entity(name);
    let transform = game.app.world.get_component_mut::<Transform3D>(entity);
    transform.unwrap().position.y = height;
}

#[test]
fn the_warden_falls_to_the_ground_from_above() {
    let mut game = game_without_glooms_or_loss();
    lift(&mut game, "Warden", 1.5);

    game.run(1.0);

    let height = game.position("Warden").y;
    let margin = safe_margin(&game, "Warden");
    assert_on_the_ground(height, WARDEN_HALF_HEIGHT, margin, "the warden");
}

#[test]
fn a_gloom_falls_to_the_ground_from_above() {
    let mut game = game_with_glooms_and_no_loss();
    place(&mut game, "Warden", 3.0, -6.0);
    lift(&mut game, "Gloom1", 1.5);

    game.run(1.0);

    let height = game.position("Gloom1").y;
    let margin = safe_margin(&game, "Gloom1");
    assert_on_the_ground(height, GLOOM_HALF_HEIGHT, margin, "Gloom1");
}
