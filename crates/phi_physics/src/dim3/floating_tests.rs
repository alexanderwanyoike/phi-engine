//! A floating 3D character slides along each wall as Godot's `_move_and_slide_floating` does. It
//! has no floor and no ceiling, and its velocity does not change.

use phi_core::{Entity, Quat, Vec3, World};
use phi_scene::{CharacterBody, ColliderShape3D, MotionMode};

use super::character_scene::{character_world, spawn_box, CHARACTER_HALF_EXTENTS, FIXED_DT, START};
use crate::{CharacterMove3D, PhysicsWorld3D};

/// The inside of the box goes from -2 to 2 on X and on Z. The character stands on the floor.
const INSIDE: f32 = 2.0;
const MARGIN: f32 = 0.01;
/// The distance of the centre of the character from the centre of the box at a wall.
const AT_WALL: f32 = INSIDE - CHARACTER_HALF_EXTENTS.x - MARGIN;

fn walls(world: &mut World) {
    for turn in [0.0, 0.5, 1.0, 1.5] {
        spawn_box(
            world,
            Quat::from_rotation_y(turn * std::f32::consts::PI),
            Vec3::new(INSIDE + 0.5, INSIDE, 0.0),
            Vec3::new(0.5, INSIDE, INSIDE + 1.0),
            0.0,
        );
    }
}

struct Floating {
    physics: PhysicsWorld3D,
    character: Entity,
    position: Vec3,
}

impl Floating {
    fn in_the_box(start: Vec3) -> Self {
        let shape = ColliderShape3D::Box {
            half_extents: CHARACTER_HALF_EXTENTS,
        };
        let (world, character) = character_world(walls, shape);
        let mut physics = PhysicsWorld3D::default();
        physics.prepare_queries(&world);
        Self {
            physics,
            character,
            position: start,
        }
    }

    /// Moves one step, checks the rules that apply to each floating move, and gives the normals of
    /// the hits.
    fn step(&mut self, velocity: Vec3) -> Vec<Vec3> {
        let movement = self
            .physics
            .move_and_slide(&CharacterMove3D {
                entity: self.character,
                position: self.position,
                rotation: Quat::IDENTITY,
                velocity,
                settings: CharacterBody {
                    motion_mode: MotionMode::Floating,
                    ..CharacterBody::default()
                },
                fixed_dt: FIXED_DT,
            })
            .unwrap();
        let at = movement.position;
        assert_eq!(movement.velocity, velocity, "the velocity changed at {at}");
        assert_eq!(movement.floor_normal, None, "a floor at {at}");
        assert!(!movement.on_ceiling, "a ceiling at {at}");
        let hits: Vec<Vec3> = movement.collisions.iter().map(|hit| hit.normal).collect();
        assert_eq!(
            movement.wall_normal.is_some(),
            !hits.is_empty(),
            "isOnWall does not agree with the hits at {at}"
        );
        assert!(
            (at.y - START.y).abs() < 1e-3,
            "the character left the floor height at {at}"
        );
        self.position = at;
        hits
    }
}

/// Each slant goes into one wall at about 27 degrees, so the character slides along it to the
/// next corner. The character stands on the floor at the margin, but a floating character has
/// no floor.
#[test]
fn a_floating_character_slides_along_the_four_walls_of_a_box() {
    let speed = Vec3::new(3.0, 0.0, 1.5).length();
    let mut character = Floating::in_the_box(START);
    for (velocity, wall, corner) in [
        (
            Vec3::new(3.0, 0.0, 1.5),
            Vec3::NEG_X,
            Vec3::new(AT_WALL, START.y, AT_WALL),
        ),
        (
            Vec3::new(-1.5, 0.0, 3.0),
            Vec3::NEG_Z,
            Vec3::new(-AT_WALL, START.y, AT_WALL),
        ),
        (
            Vec3::new(-3.0, 0.0, -1.5),
            Vec3::X,
            Vec3::new(-AT_WALL, START.y, -AT_WALL),
        ),
        (
            Vec3::new(1.5, 0.0, -3.0),
            Vec3::Z,
            Vec3::new(AT_WALL, START.y, -AT_WALL),
        ),
    ] {
        let mut touched = false;
        let mut before = character.position;
        for _ in 0..120 {
            let hits = character.step(velocity);
            let on_this_wall = hits.iter().any(|normal| normal.dot(wall) > 0.99);
            // As in Godot, the first slide keeps the full length that is left.
            let far_from_corner = (character.position - corner).length() > 0.3;
            if touched && on_this_wall && far_from_corner {
                let slide = (character.position - before).length();
                assert!(
                    (slide - speed * FIXED_DT).abs() < 1e-3,
                    "the slide along {wall} is {slide} at {}",
                    character.position
                );
            }
            touched |= on_this_wall;
            before = character.position;
        }
        assert!(touched, "the character did not touch the wall {wall}");
        assert!(
            character.position.abs_diff_eq(corner, 0.01),
            "the slide along {wall} ends at {}, not at {corner}",
            character.position
        );
    }
}

/// A move straight into a wall that is shorter than the margin is taken back, as in Godot.
#[test]
fn a_floating_move_into_a_wall_that_is_shorter_than_the_margin_is_taken_back() {
    let start = Vec3::new(AT_WALL - 0.002, START.y, 0.0);
    let mut character = Floating::in_the_box(start);
    for _ in 0..10 {
        let hits = character.step(Vec3::new(0.3, 0.0, 0.0));
        assert!(!hits.is_empty());
        assert_eq!(character.position, start);
    }
}
