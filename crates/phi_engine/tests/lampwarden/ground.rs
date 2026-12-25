//! The warden and the Glooms stand on the ground of the courtyard. Gravity holds them on it, so
//! their height does not change when they push against an obstacle.

use phi_core::{Transform3D, Vec3};
use phi_physics::{CharacterMove3D, CharacterMovement3D, PhysicsWorld3D};
use phi_scene::CharacterBody;

use crate::game::{frames, Game, FRAME};
use crate::project::set_property;
use crate::safe_margin;

/// The gravity of the scripts.
const GRAVITY: f32 = 9.81;
/// The centre of the warden is this far above its foot.
pub const WARDEN_HALF_HEIGHT: f32 = 0.7;
/// The centre of a Gloom is this far above its foot.
pub const GLOOM_HALF_HEIGHT: f32 = 0.75;
/// The first moves put the warden on the ground, so the checks start after them.
const SETTLE: f32 = 0.1;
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
/// before each frame. Each move after the first ones must end on the ground.
fn heights_on_the_ground(
    game: &mut Game,
    name: &str,
    seconds: f32,
    mut steer: impl FnMut(&mut Game),
) -> Vec<f32> {
    let mut last = game.position(name);
    let mut heights = Vec::new();
    for frame in 0..frames(seconds) {
        steer(game);
        game.run(FRAME);
        let place = game.position(name);
        let mut velocity = (place - last) / FRAME;
        velocity.y = -GRAVITY * FRAME;
        let movement = move_again(game, name, velocity);
        assert!(
            movement.floor_normal.is_some_and(|normal| normal.y > 0.999),
            "in frame {frame}, {name} at {place} with velocity {velocity} has no floor: {movement:?}"
        );
        heights.push(place.y);
        last = place;
    }
    heights
}

/// Physics keeps the foot a safe margin above the ground. During a slide, the gap can become a
/// little smaller.
pub fn assert_on_the_ground(height: f32, half_height: f32, margin: f32, what: &str) {
    let rest = half_height + margin;
    assert!(
        (height - rest).abs() <= margin,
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
    let margin = safe_margin(&game);
    game.walk(0.0, -1.0);
    game.run(SETTLE);

    let heights = heights_on_the_ground(&mut game, "Warden", 60.0, |_| {});

    assert!(
        game.position("Warden").z < -9.0,
        "the warden is not at the north wall"
    );
    assert_stays_on_the_ground(&heights, WARDEN_HALF_HEIGHT + margin, margin, "the warden");
}
