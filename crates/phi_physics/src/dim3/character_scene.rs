//! The scenes of the 3D character tests. A scene is made for +X, and a turn about Y moves it to
//! the other directions.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6, PI};

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{CharacterBody, Collider3D, ColliderShape3D};

use crate::{CharacterMove3D, PhysicsSettings, PhysicsWorld3D};

pub(super) const FIXED_DT: f32 = 1.0 / 60.0;
pub(super) const GRAVITY: f32 = 15.0;
pub(super) const WALK_SPEED: f32 = 3.0;
pub(super) const JUMP_SPEED: f32 = 6.0;
pub(super) const CHARACTER_HALF_EXTENTS: Vec3 = Vec3::new(0.25, 0.5, 0.25);
/// The character starts on the floor, with the default gap of 0.01 below it.
pub(super) const START: Vec3 = Vec3::new(0.0, 0.51, 0.0);
/// The near edge of each step and slope.
pub(super) const EDGE: f32 = 1.0;
pub(super) const SLOPE_30: f32 = FRAC_PI_6;
pub(super) const SLOPE_60: f32 = FRAC_PI_3;
/// A step that is higher than each jump is a wall.
pub(super) const WALL_HEIGHT: f32 = 4.0;
/// The results in two directions differ by less than this, because a turned box gives contact
/// points with a small error.
const TURN_TOLERANCE: f32 = 0.01;

/// The turns about Y from +X to the four directions.
pub(super) const DIRECTIONS: [f32; 4] = [0.0, PI, FRAC_PI_2, -FRAC_PI_2];

pub(super) fn spawn_box(
    world: &mut World,
    turn: Quat,
    center: Vec3,
    half_extents: Vec3,
    angle: f32,
) {
    let entity = world.spawn();
    let transform = Transform3D {
        position: turn * center,
        rotation: turn * Quat::from_rotation_z(angle),
        scale: Vec3::ONE,
    };
    world.insert_component(entity, transform);
    world.insert_component(
        entity,
        Collider3D {
            shape: ColliderShape3D::Box { half_extents },
            ..Default::default()
        },
    );
}

/// A flat floor with its top at 0.
fn floor(world: &mut World) {
    let half_extents = Vec3::new(20.0, 0.5, 20.0);
    spawn_box(
        world,
        Quat::IDENTITY,
        Vec3::new(0.0, -0.5, 0.0),
        half_extents,
        0.0,
    );
}

/// A step of `height` from the edge.
pub(super) fn step(world: &mut World, turn: Quat, height: f32) {
    let half_extents = Vec3::new(2.0, height / 2.0, 4.0);
    let center = Vec3::new(EDGE + 2.0, height / 2.0, 0.0);
    spawn_box(world, turn, center, half_extents, 0.0);
}

/// A vertical wall whose face goes through `point`, with the normal `-X` turned by `angle` about
/// Y. The center of the face is at `along` from `point` along the face.
pub(super) fn turned_wall(
    world: &mut World,
    turn: Quat,
    angle: f32,
    point: Vec3,
    half_length: f32,
    along: f32,
) {
    let wall_turn = Quat::from_rotation_y(angle);
    let half_extents = Vec3::new(0.5, WALL_HEIGHT / 2.0, half_length);
    let normal = wall_turn * -Vec3::X;
    let center =
        point + Vec3::Y * half_extents.y - normal * half_extents.x + wall_turn * Vec3::Z * along;
    spawn_box(
        world,
        turn * wall_turn,
        wall_turn.inverse() * center,
        half_extents,
        0.0,
    );
}

/// Two vertical walls at 90 degrees, with the corner at `point` and the open side to -X.
pub(super) fn corner_of_two_walls(world: &mut World, turn: Quat, point: Vec3) {
    turned_wall(world, turn, FRAC_PI_4, point, 2.0, -2.0);
    turned_wall(world, turn, -FRAC_PI_4, point, 2.0, 2.0);
}

/// A surface that goes up at `angle` from `start`.
pub(super) fn slope(world: &mut World, turn: Quat, start: Vec3, angle: f32) {
    let half_extents = Vec3::new(4.0, 0.5, 4.0);
    let corner = Quat::from_rotation_z(angle) * Vec3::new(-half_extents.x, half_extents.y, 0.0);
    spawn_box(world, turn, start - corner, half_extents, angle);
}

/// The height of the surface of a slope from the edge, at `x`.
pub(super) fn slope_height(x: f32, angle: f32) -> f32 {
    (x - EDGE) * angle.tan()
}

/// A capsule with the size of the box character.
pub(super) const CAPSULE: ColliderShape3D = ColliderShape3D::Capsule {
    radius: 0.25,
    height: 1.0,
};

/// A box for the tests that 2D and 3D share.
pub(super) fn box_shape(half_width: f32, half_height: f32) -> ColliderShape3D {
    let half_extents = Vec3::new(half_width, half_height, 4.0);
    ColliderShape3D::Box { half_extents }
}

/// A turn in the plane of X and Y, for the tests that 2D and 3D share.
pub(super) fn tilt(angle: f32) -> Quat {
    Quat::from_rotation_z(angle)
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
    pub(super) shape: ColliderShape3D,
    /// The start for +X.
    pub(super) start: Vec3,
    /// The horizontal speed in the direction of the turn in each step.
    pub(super) walk: f32,
    /// The vertical speed at the start.
    pub(super) jump: f32,
    /// A script can add gravity in each step, also on the floor.
    pub(super) gravity_on_floor: bool,
    pub(super) fixed_dt: f32,
    pub(super) steps: usize,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            settings: CharacterBody::default(),
            shape: ColliderShape3D::Box {
                half_extents: CHARACTER_HALF_EXTENTS,
            },
            start: START,
            walk: 0.0,
            jump: 0.0,
            gravity_on_floor: false,
            fixed_dt: FIXED_DT,
            steps: 90,
        }
    }
}

/// The state of the character after one step, in the frame of the scene for +X.
pub(super) struct Step {
    pub(super) position: Vec3,
    pub(super) velocity: Vec3,
    pub(super) on_floor: bool,
    pub(super) on_wall: bool,
}

pub(super) fn character_world(
    scene: impl FnOnce(&mut World),
    shape: ColliderShape3D,
) -> (World, Entity) {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    floor(&mut world);
    scene(&mut world);
    let character = world.spawn();
    world.insert_component(character, Transform3D::from_xyz(START.x, START.y, START.z));
    world.insert_component(character, CharacterBody::default());
    world.insert_component(
        character,
        Collider3D {
            shape,
            ..Default::default()
        },
    );
    (world, character)
}

/// Moves the character as a platformer does, and gives the state after each step. Gravity
/// applies only when the last move had no floor, or in each step if the run says so.
pub(super) fn simulate(scene: impl FnOnce(&mut World), turn: Quat, run: Run) -> Vec<Step> {
    let (world, character) = character_world(scene, run.shape);
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let mut position = turn * run.start;
    let mut velocity = Vec3::Y * run.jump;
    let mut on_floor = false;
    let mut trace = Vec::with_capacity(run.steps);
    for _ in 0..run.steps {
        if !on_floor || run.gravity_on_floor {
            velocity.y -= GRAVITY * run.fixed_dt;
        }
        let horizontal = turn * Vec3::new(run.walk, 0.0, 0.0);
        velocity.x = horizontal.x;
        velocity.z = horizontal.z;
        let movement = physics
            .move_and_slide(&CharacterMove3D {
                entity: character,
                position,
                rotation: Quat::IDENTITY,
                velocity,
                settings: run.settings,
                fixed_dt: run.fixed_dt,
            })
            .unwrap();
        position = movement.position;
        velocity = movement.velocity;
        on_floor = movement.floor_normal.is_some();
        trace.push(Step {
            position: turn.inverse() * position,
            velocity: turn.inverse() * velocity,
            on_floor,
            on_wall: movement.wall_normal.is_some(),
        });
    }
    trace
}

/// The last position of a run, in the frame of the scene for +X.
pub(super) fn last_position(scene: impl FnOnce(&mut World), turn: Quat, run: Run) -> Vec3 {
    simulate(scene, turn, run)
        .last()
        .expect("a run has steps")
        .position
}

pub(super) fn turns() -> impl Iterator<Item = Quat> {
    DIRECTIONS.into_iter().map(Quat::from_rotation_y)
}

/// Runs a scene in each direction, checks that all results agree, and gives the result for +X.
pub(super) fn in_each_direction(run: impl Fn(Quat) -> Vec3) -> Vec3 {
    let results = DIRECTIONS.map(|angle| run(Quat::from_rotation_y(angle)));
    for (angle, result) in DIRECTIONS.iter().zip(results) {
        assert_same_result(result, results[0], *angle);
    }
    results[0]
}

pub(super) fn assert_same_result(result: Vec3, first: Vec3, angle: f32) {
    assert!(
        result.abs_diff_eq(first, TURN_TOLERANCE),
        "the result {result} after a turn of {angle} is not the result {first} for +X"
    );
}

/// The positions of a run until the first step with the floor.
pub(super) fn until_the_floor(trace: Vec<Step>) -> Vec<Vec3> {
    trace
        .into_iter()
        .take_while(|step| !step.on_floor)
        .map(|step| step.position)
        .collect()
}

pub(super) fn assert_at_the_foot(position: Vec3) {
    let touch = EDGE - CHARACTER_HALF_EXTENTS.x;
    assert!(
        position.x < touch + 0.01,
        "the character passed the edge: {position}"
    );
    assert!(
        position.y < START.y + 0.02,
        "the character went up: {position}"
    );
}
