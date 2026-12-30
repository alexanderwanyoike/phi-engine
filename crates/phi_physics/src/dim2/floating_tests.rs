//! A floating 2D character slides along each wall as Godot's `_move_and_slide_floating` does. It
//! has no floor and no ceiling, and its velocity does not change.

use phi_core::{Entity, Vec2, World};
use phi_scene::{CharacterBody, ColliderShape2D, MotionMode};

use super::character_scene::{
    character_world, spawn_box, Side, CHARACTER_HALF_EXTENTS, FIXED_DT, START,
};
use crate::{CharacterMove2D, PhysicsWorld2D};

/// The floor is the bottom of the box, and the inside goes from -2 to 2 and from 0 to 4.
const INSIDE: f32 = 2.0;
const MARGIN: f32 = 0.01;
/// The centre of the character in the top right corner of the box.
const CORNER: Vec2 = Vec2::new(
    INSIDE - CHARACTER_HALF_EXTENTS.x - MARGIN,
    2.0 * INSIDE - CHARACTER_HALF_EXTENTS.y - MARGIN,
);

fn floating() -> CharacterBody {
    CharacterBody {
        motion_mode: MotionMode::Floating,
        ..CharacterBody::default()
    }
}

fn walls(world: &mut World) {
    for side in [Side::Right, Side::Left] {
        spawn_box(
            world,
            side,
            Vec2::new(INSIDE + 0.5, INSIDE),
            Vec2::new(0.5, INSIDE + 1.0),
            0.0,
        );
    }
    spawn_box(
        world,
        Side::Right,
        Vec2::new(0.0, 2.0 * INSIDE + 0.5),
        Vec2::new(INSIDE + 1.0, 0.5),
        0.0,
    );
}

struct Floating {
    physics: PhysicsWorld2D,
    character: Entity,
    position: Vec2,
}

/// The result of one floating move.
struct Move {
    position: Vec2,
    hits: Vec<Vec2>,
    on_wall: bool,
}

impl Floating {
    fn in_the_box(start: Vec2) -> Self {
        let shape = ColliderShape2D::Rectangle {
            half_extents: CHARACTER_HALF_EXTENTS,
        };
        let (world, character) = character_world(walls, shape);
        let mut physics = PhysicsWorld2D::default();
        physics.prepare_queries(&world);
        Self {
            physics,
            character,
            position: start,
        }
    }

    /// Moves one step, and checks the rules that apply to each floating move.
    fn step(&mut self, velocity: Vec2) -> Move {
        let movement = self
            .physics
            .move_and_slide(&CharacterMove2D {
                entity: self.character,
                position: self.position,
                rotation: 0.0,
                velocity,
                settings: floating(),
                fixed_dt: FIXED_DT,
            })
            .unwrap();
        let at = movement.position;
        assert_eq!(movement.velocity, velocity, "the velocity changed at {at}");
        assert_eq!(movement.floor_normal, None, "a floor at {at}");
        assert!(!movement.on_ceiling, "a ceiling at {at}");
        let hits: Vec<Vec2> = movement.collisions.iter().map(|hit| hit.normal).collect();
        assert_eq!(
            movement.wall_normal.is_some(),
            !hits.is_empty(),
            "isOnWall does not agree with the hits at {at}"
        );
        self.position = at;
        Move {
            position: at,
            hits,
            on_wall: movement.wall_normal.is_some(),
        }
    }
}

/// Each slant goes into one wall at about 27 degrees, so the character slides along it to the
/// next corner.
#[test]
fn a_floating_character_slides_along_the_four_walls_of_a_box() {
    let speed = Vec2::new(3.0, 1.5).length();
    let mut character = Floating::in_the_box(START);
    for (velocity, wall, corner) in [
        (Vec2::new(3.0, 1.5), Vec2::NEG_X, CORNER),
        (
            Vec2::new(-1.5, 3.0),
            Vec2::NEG_Y,
            Vec2::new(-CORNER.x, CORNER.y),
        ),
        (
            Vec2::new(-3.0, -1.5),
            Vec2::X,
            Vec2::new(-CORNER.x, START.y),
        ),
        (Vec2::new(1.5, -3.0), Vec2::Y, Vec2::new(CORNER.x, START.y)),
    ] {
        let mut touched = false;
        let mut before = character.position;
        for _ in 0..120 {
            let step = character.step(velocity);
            let on_this_wall = step.hits.iter().any(|normal| normal.dot(wall) > 0.99);
            // As in Godot, the first slide keeps the full length that is left.
            let far_from_corner = (step.position - corner).length() > 0.3;
            if touched && on_this_wall && far_from_corner {
                let slide = (step.position - before).length();
                assert!(
                    (slide - speed * FIXED_DT).abs() < 1e-3,
                    "the slide along {wall} is {slide} at {}",
                    step.position
                );
            }
            touched |= on_this_wall;
            before = step.position;
        }
        assert!(touched, "the character did not touch the wall {wall}");
        assert!(
            character.position.abs_diff_eq(corner, 0.01),
            "the slide along {wall} ends at {}, not at {corner}",
            character.position
        );
    }
}

#[test]
fn a_floating_character_does_not_snap_to_a_floor_below_it() {
    let start = START + Vec2::Y * 0.03;
    let mut character = Floating::in_the_box(start);
    for _ in 0..30 {
        let step = character.step(Vec2::new(1.0, 0.0));
        assert_eq!(
            step.position.y, start.y,
            "the character moved down to {}",
            step.position
        );
    }
}

/// The normal of a straight wall can lean a little, and the character must not drift along it.
#[test]
fn a_floating_character_that_walks_straight_into_a_wall_stops_without_a_drift() {
    let start = Vec2::new(0.0, INSIDE);
    let mut character = Floating::in_the_box(start);
    let mut last = None;
    for _ in 0..60 {
        last = Some(character.step(Vec2::new(3.0, 0.0)));
    }
    let last = last.unwrap();
    assert!(last.on_wall);
    assert!(
        (last.position.x - CORNER.x).abs() < 1e-3 && (last.position.y - start.y).abs() < 1e-4,
        "the character stops at {}",
        last.position
    );
}

/// Godot stops a move that hits a wall less than 15 degrees plus 0.01 rad from straight on.
#[test]
fn a_floating_character_slides_only_at_more_than_the_limit_angle() {
    for (degrees, slides) in [(14.0_f32, false), (15.3, false), (15.8, true), (17.0, true)] {
        let start = Vec2::new(0.0, 1.0);
        let mut character = Floating::in_the_box(start);
        let velocity = Vec2::from_angle(degrees.to_radians()) * 3.0;
        let mut trace = Vec::new();
        for _ in 0..60 {
            trace.push(character.step(velocity));
        }
        let [before, last] = [&trace[49], &trace[59]];
        assert!(
            last.on_wall,
            "{degrees} degrees: no wall at {}",
            last.position
        );
        let slide = last.position.y - before.position.y;
        let expected = if slides { 10.0 * 3.0 * FIXED_DT } else { 0.0 };
        assert!(
            (slide - expected).abs() < 1e-3,
            "{degrees} degrees: the last 10 steps move {slide} along the wall"
        );
    }
}

/// A move straight into a wall that is shorter than the margin is taken back. Godot has this rule
/// only in `CharacterBody3D`, and Phi uses it in both dimensions.
#[test]
fn a_floating_move_into_a_wall_that_is_shorter_than_the_margin_is_taken_back() {
    let start = Vec2::new(CORNER.x - 0.002, INSIDE);
    let mut character = Floating::in_the_box(start);
    for _ in 0..10 {
        let step = character.step(Vec2::new(0.3, 0.0));
        assert!(step.on_wall);
        assert_eq!(
            step.position, start,
            "the character moved to {}",
            step.position
        );
    }
}

#[test]
fn a_floating_character_with_no_velocity_on_a_floor_has_no_hit() {
    let mut character = Floating::in_the_box(START);
    let step = character.step(Vec2::ZERO);
    assert_eq!(step.position, START);
    assert!(step.hits.is_empty());
}

#[test]
fn a_floating_character_that_starts_inside_a_wall_comes_out_with_no_hit() {
    let start = Vec2::new(INSIDE - CHARACTER_HALF_EXTENTS.x + 0.05, INSIDE);
    let mut character = Floating::in_the_box(start);
    let step = character.step(Vec2::ZERO);
    assert!(step.hits.is_empty());
    assert!(
        step.position.x <= CORNER.x + 1e-3,
        "the character is still in the wall at {}",
        step.position
    );
}
