//! The scenes of the 2D character tests. A scene is made for the right side, and the left side
//! is its mirror.

use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{CharacterBody, Collider2D, ColliderShape2D};

use super::scene::weightless_world;
use crate::{CharacterMove2D, PhysicsWorld2D};

pub(super) const FIXED_DT: f32 = 1.0 / 60.0;
pub(super) const GRAVITY: f32 = 15.0;
pub(super) const WALK_SPEED: f32 = 3.0;
pub(super) const JUMP_SPEED: f32 = 6.0;
pub(super) const CHARACTER_HALF_EXTENTS: Vec2 = Vec2::new(0.25, 0.5);
/// The character starts on the floor, with the default gap of 0.01 below it.
pub(super) const START: Vec2 = Vec2::new(0.0, 0.51);
/// The near edge of each step and slope.
pub(super) const EDGE: f32 = 1.0;
pub(super) const SLOPE_30: f32 = std::f32::consts::FRAC_PI_6;
pub(super) const SLOPE_60: f32 = std::f32::consts::FRAC_PI_3;
/// A step that is higher than each jump is a wall.
pub(super) const WALL_HEIGHT: f32 = 4.0;
/// The two results of a scene and its mirror differ by less than this. The shape cast of parry2d
/// gives about 0.5 mm of difference at the first contact of a shape and of its mirror, and this
/// grows during a slide.
const MIRROR_TOLERANCE: f32 = 0.05;

pub(super) const SIDES: [Side; 2] = [Side::Right, Side::Left];

/// The direction of a scene.
#[derive(Clone, Copy)]
pub(super) enum Side {
    Left,
    Right,
}

impl Side {
    pub(super) fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }

    pub(super) fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn point(self, point: Vec2) -> Vec2 {
        Vec2::new(self.sign() * point.x, point.y)
    }
}

pub(super) fn spawn_box(
    world: &mut World,
    side: Side,
    center: Vec2,
    half_extents: Vec2,
    angle: f32,
) {
    let entity = world.spawn();
    let transform =
        Transform2D::from_xy(side.sign() * center.x, center.y).with_rotation(side.sign() * angle);
    world.insert_component(entity, transform);
    world.insert_component(
        entity,
        Collider2D {
            shape: ColliderShape2D::Rectangle { half_extents },
            ..Default::default()
        },
    );
}

/// A flat floor with its top at 0.
fn floor(world: &mut World) {
    spawn_box(
        world,
        Side::Right,
        Vec2::new(0.0, -0.5),
        Vec2::new(20.0, 0.5),
        0.0,
    );
}

/// A step of `height` from the edge.
pub(super) fn step(world: &mut World, side: Side, height: f32) {
    let half_extents = Vec2::new(2.0, height / 2.0);
    spawn_box(
        world,
        side,
        Vec2::new(EDGE + 2.0, height / 2.0),
        half_extents,
        0.0,
    );
}

/// A surface that goes up at `angle` from `start`.
pub(super) fn slope(world: &mut World, side: Side, start: Vec2, angle: f32) {
    let half_extents = Vec2::new(4.0, 0.5);
    let corner = Vec2::from_angle(angle).rotate(Vec2::new(-half_extents.x, half_extents.y));
    spawn_box(world, side, start - corner, half_extents, angle);
}

/// The height of the surface of a slope from the edge, at `x`.
pub(super) fn slope_height(x: f32, angle: f32) -> f32 {
    (x - EDGE) * angle.tan()
}

/// A capsule with the size of the box character.
pub(super) const CAPSULE: ColliderShape2D = ColliderShape2D::Capsule {
    radius: 0.25,
    height: 1.0,
};

/// A rectangle for the tests that 2D and 3D share.
pub(super) fn box_shape(half_width: f32, half_height: f32) -> ColliderShape2D {
    let half_extents = Vec2::new(half_width, half_height);
    ColliderShape2D::Rectangle { half_extents }
}

/// A turn in the plane of X and Y, for the tests that 2D and 3D share.
pub(super) fn tilt(angle: f32) -> f32 {
    angle
}

/// A character that can take steps up to 0.5.
pub(super) fn high_steps() -> CharacterBody {
    CharacterBody {
        max_step_height: 0.5,
        ..CharacterBody::default()
    }
}

/// How a character moves in a scene.
pub(super) struct Run {
    pub(super) settings: CharacterBody,
    pub(super) shape: ColliderShape2D,
    /// The start for the right side.
    pub(super) start: Vec2,
    /// The horizontal speed to the side in each step.
    pub(super) walk: f32,
    /// The vertical speed at the start.
    pub(super) jump: f32,
    /// A script can add gravity in each step, also on the floor.
    pub(super) gravity_on_floor: bool,
    pub(super) steps: usize,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            settings: CharacterBody::default(),
            shape: ColliderShape2D::Rectangle {
                half_extents: CHARACTER_HALF_EXTENTS,
            },
            start: START,
            walk: 0.0,
            jump: 0.0,
            gravity_on_floor: false,
            steps: 90,
        }
    }
}

/// The state of the character after one step.
pub(super) struct Step {
    pub(super) position: Vec2,
    pub(super) velocity: Vec2,
    pub(super) on_floor: bool,
    pub(super) on_wall: bool,
}

pub(super) fn character_world(
    scene: impl FnOnce(&mut World),
    shape: ColliderShape2D,
) -> (World, Entity) {
    let mut world = weightless_world();
    floor(&mut world);
    scene(&mut world);
    let character = world.spawn();
    world.insert_component(character, Transform2D::from_xy(START.x, START.y));
    world.insert_component(character, CharacterBody::default());
    world.insert_component(
        character,
        Collider2D {
            shape,
            ..Default::default()
        },
    );
    (world, character)
}

/// Moves the character as a platformer does, and gives the state after each step. Gravity
/// applies only when the last move had no floor, or in each step if the run says so.
pub(super) fn simulate(scene: impl FnOnce(&mut World), side: Side, run: Run) -> Vec<Step> {
    let (world, character) = character_world(scene, run.shape);
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let mut position = side.point(run.start);
    let mut velocity = Vec2::Y * run.jump;
    let mut on_floor = false;
    let mut trace = Vec::with_capacity(run.steps);
    for _ in 0..run.steps {
        if !on_floor || run.gravity_on_floor {
            velocity.y -= GRAVITY * FIXED_DT;
        }
        velocity.x = side.sign() * run.walk;
        let movement = physics
            .move_and_slide(&CharacterMove2D {
                entity: character,
                position,
                rotation: 0.0,
                velocity,
                settings: run.settings,
                fixed_dt: FIXED_DT,
            })
            .unwrap();
        position = movement.position;
        velocity = movement.velocity;
        on_floor = movement.floor_normal.is_some();
        trace.push(Step {
            position,
            velocity,
            on_floor,
            on_wall: movement.wall_normal.is_some(),
        });
    }
    trace
}

/// The last position of a run.
pub(super) fn last_position(scene: impl FnOnce(&mut World), side: Side, run: Run) -> Vec2 {
    simulate(scene, side, run)
        .last()
        .expect("a run has steps")
        .position
}

/// Runs a scene to each side, and checks that the left result is the mirror of the right result.
pub(super) fn mirrored(run: impl Fn(Side) -> Vec2) -> (Vec2, Vec2) {
    let right = run(Side::Right);
    let left = run(Side::Left);
    assert_mirror(left, right);
    (left, right)
}

pub(super) fn assert_mirror(left: Vec2, right: Vec2) {
    let mirror = Vec2::new(-right.x, right.y);
    assert!(
        left.abs_diff_eq(mirror, MIRROR_TOLERANCE),
        "the left result {left} is not the mirror of the right result {right}"
    );
}

/// The positions of a run until the first step with the floor.
pub(super) fn until_the_floor(trace: Vec<Step>) -> Vec<Vec2> {
    trace
        .into_iter()
        .take_while(|step| !step.on_floor)
        .map(|step| step.position)
        .collect()
}

pub(super) fn assert_at_the_foot(position: Vec2) {
    let touch = EDGE - CHARACTER_HALF_EXTENTS.x;
    assert!(
        position.x.abs() < touch + 0.01,
        "the character passed the edge: {position}"
    );
    assert!(
        position.y < START.y + 0.02,
        "the character went up: {position}"
    );
}
