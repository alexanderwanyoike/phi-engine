//! The arena wall of Neon Survivors. The player is a floating character, and the wall is a ring
//! of 48 rectangles.

use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use phi_core::{App, Entity, Name, Transform2D, Vec2};
use phi_engine::scene::{Children, Collider2D};
use phi_input::InputState;
use phi_script::ScriptRuntime;

use crate::{build, frames, set_player, wait_for_loads, FRAME, STRONG};

/// The distance from the center at which the player stops at a flat part of the wall.
const STOP: f32 = 17.2;

/// The farthest distance in a corner of the ring. The inner side of the ring is a polygon of 48
/// sides, so a circle gets to 17.2 / cos(3.75 degrees), about 17.24, in a corner.
const CORNER_STOP: f32 = 17.25;

/// The time between two dashes. The dash of the game is ready again after 1.1 s.
const DASH_EVERY: f32 = 1.2;

fn entity_named(app: &App, wanted: &str) -> Entity {
    let names = app.world.query::<Name>();
    let (entity, _) = names
        .into_iter()
        .find(|(_, name)| name.0 == wanted)
        .unwrap_or_else(|| panic!("no entity {wanted}"));
    entity
}

fn assert_no_script_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

/// The game with a player whose shield is never empty, after the arena check.
fn start_in_the_arena() -> App {
    let mut app = build();
    set_player(&mut app, STRONG);
    app.startup();
    let app = wait_for_loads(app);
    let arena = entity_named(&app, "Arena");
    let children = app.world.get_component::<Children>(arena).unwrap();
    let walls = children
        .as_slice()
        .iter()
        .filter(|&&child| app.world.get_component::<Collider2D>(child).is_some())
        .count();
    assert_eq!(walls, 48, "the arena wall has 48 parts");
    app
}

fn player_position(app: &App) -> Vec2 {
    let player = entity_named(app, "Player");
    app.world
        .get_component::<Transform2D>(player)
        .unwrap()
        .position
}

fn hold_move(app: &mut App, direction: Vec2) {
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_axis("move_x", direction.x);
    input.set_synthetic_axis("move_y", direction.y);
}

fn press_dash(app: &mut App, pressed: bool) {
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("dash", pressed);
}

/// Runs one frame, and dashes at each `DASH_EVERY` seconds.
fn step_with_dashes(app: &mut App, frame: u32) {
    let dash = frame.is_multiple_of(frames(DASH_EVERY));
    press_dash(app, dash);
    app.step_frames(1, FRAME);
}

#[test]
fn a_player_that_dashes_outward_slides_along_the_ring_for_a_full_turn() {
    let mut app = start_in_the_arena();
    let mut turn = 0.0_f32;
    let mut angle = 0.0_f32;
    let mut farthest = 0.0_f32;

    for frame in 0..frames(30.0) {
        let position = player_position(&app);
        let outward = position.try_normalize().unwrap_or(Vec2::X);
        let along = outward.perp();
        hold_move(&mut app, (outward + along) * FRAC_1_SQRT_2);
        step_with_dashes(&mut app, frame);

        let position = player_position(&app);
        farthest = farthest.max(position.length());
        if position.length() > STOP - 0.5 {
            let next = position.y.atan2(position.x);
            let change = (next - angle + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
            turn += change;
            angle = next;
        } else {
            angle = position.y.atan2(position.x);
        }
        if turn > TAU {
            break;
        }
    }

    assert_no_script_error(&app);
    assert!(
        farthest > STOP - 0.05 && farthest <= CORNER_STOP,
        "the player stopped {farthest} from the center"
    );
    assert!(
        turn > TAU,
        "the player turned only {turn} rad along the ring"
    );
}

#[test]
fn a_dash_straight_at_a_corner_of_the_ring_stops_in_the_corner() {
    let mut app = start_in_the_arena();
    // The parts of the ring meet at each 7.5 degrees, so straight right is a corner.
    hold_move(&mut app, Vec2::X);

    let mut farthest = 0.0_f32;
    for frame in 0..frames(6.0) {
        step_with_dashes(&mut app, frame);
        farthest = farthest.max(player_position(&app).length());
    }

    assert_no_script_error(&app);
    let position = player_position(&app);
    assert!(
        farthest <= CORNER_STOP,
        "the player got {farthest} from the center"
    );
    assert!(
        position.x > STOP - 0.05,
        "the player stopped at {position} before the corner"
    );
    assert!(
        position.y.abs() < 1e-3,
        "the player drifted along the wall to {position}"
    );
}
