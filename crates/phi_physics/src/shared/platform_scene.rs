//! A character on a kinematic platform, for the platform tests in 2D and 3D.

use phi_core::{Entity, World};
use phi_scene::{Body, BodyKind, CharacterBody};

use super::character_move::{CharacterMove, CharacterMovement};
use super::character_scene::{box_shape, FIXED_DT, GRAVITY};
use super::dim::{Collider, ColliderShape, Transform, Vect};
use super::physics_world::PhysicsWorld;
use crate::PhysicsSettings;

/// Half the height of the platform and of each character shape.
pub(super) const HALF_HEIGHT: f32 = 0.5;
pub(super) const MARGIN: f32 = 0.01;

/// When a script adds gravity to the velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Gravity {
    Never,
    InAir,
    Always,
}

pub(super) const EACH_GRAVITY: [Gravity; 3] = [Gravity::Never, Gravity::InAir, Gravity::Always];

/// One character, and the state of its script.
pub(super) struct Rider {
    pub(super) entity: Entity,
    pub(super) velocity: Vect,
    /// The script sets this horizontal speed in each step.
    pub(super) walk: Option<f32>,
    pub(super) gravity: Gravity,
    pub(super) settings: CharacterBody,
    pub(super) movement: CharacterMovement,
}

impl Rider {
    pub(super) fn is_on_floor(&self) -> bool {
        self.movement.floor_normal.is_some()
    }
}

pub(super) struct Ride {
    pub(super) world: World,
    pub(super) physics: PhysicsWorld,
    pub(super) platform: Entity,
    /// The time of one move. A step of the physics keeps the default time.
    pub(super) dt: f32,
}

impl Ride {
    /// A platform of 8 units with its center at the origin.
    pub(super) fn new() -> Self {
        let mut ride = Self::with_no_platform();
        ride.platform = ride.platform_at(Vect::ZERO);
        ride
    }

    pub(super) fn with_no_platform() -> Self {
        let mut world = World::new();
        world.insert_resource(PhysicsSettings {
            gravity: Default::default(),
            gravity_2d: Default::default(),
            ..Default::default()
        });
        Self {
            world,
            physics: PhysicsWorld::default(),
            platform: Entity::from_u64(0),
            dt: FIXED_DT,
        }
    }

    pub(super) fn platform_at(&mut self, position: Vect) -> Entity {
        let platform = self.wall(position, 4.0, HALF_HEIGHT);
        let kinematic = Body {
            kind: BodyKind::Kinematic,
            ..Default::default()
        };
        self.world.insert_component(platform, kinematic);
        platform
    }

    pub(super) fn wall(&mut self, position: Vect, half_width: f32, half_height: f32) -> Entity {
        self.collider(position, box_shape(half_width, half_height))
    }

    fn collider(&mut self, position: Vect, shape: ColliderShape) -> Entity {
        let entity = self.world.spawn();
        let transform = Transform {
            position,
            ..Default::default()
        };
        self.world.insert_component(entity, transform);
        let collider = Collider {
            shape,
            ..Default::default()
        };
        self.world.insert_component(entity, collider);
        entity
    }

    /// A character on the platform, at `x` from its center.
    pub(super) fn rider(&mut self, shape: &ColliderShape, gravity: Gravity, x: f32) -> Rider {
        let start = Vect::X * x + Vect::Y * (2.0 * HALF_HEIGHT + MARGIN);
        let entity = self.collider(start, shape.clone());
        self.world
            .insert_component(entity, CharacterBody::default());
        self.physics.prepare_queries(&self.world);
        Rider {
            entity,
            velocity: Vect::ZERO,
            walk: None,
            gravity,
            settings: CharacterBody::default(),
            movement: CharacterMovement {
                position: start,
                velocity: Vect::ZERO,
                floor_normal: None,
                wall_normal: None,
                on_ceiling: false,
                collisions: Vec::new(),
            },
        }
    }

    pub(super) fn transform(&mut self, entity: Entity) -> &mut Transform {
        self.world.get_component_mut::<Transform>(entity).unwrap()
    }

    /// The script of the character in one fixed step.
    pub(super) fn move_rider(&mut self, rider: &mut Rider) {
        let falls = rider.gravity == Gravity::Always
            || (rider.gravity == Gravity::InAir && !rider.is_on_floor());
        if falls {
            rider.velocity.y -= GRAVITY * self.dt;
        }
        if let Some(walk) = rider.walk {
            rider.velocity.x = walk;
        }
        let transform = *self.transform(rider.entity);
        rider.movement = self
            .physics
            .move_and_slide(&CharacterMove {
                entity: rider.entity,
                position: transform.position,
                rotation: transform.rotation,
                velocity: rider.velocity,
                settings: rider.settings,
                fixed_dt: self.dt,
            })
            .unwrap();
        rider.velocity = rider.movement.velocity;
        self.transform(rider.entity).position = rider.movement.position;
    }

    pub(super) fn end_step(&mut self) {
        self.physics.step(&mut self.world);
        self.physics.prepare_queries(&self.world);
    }

    /// One fixed step in which the script of the platform moves it at `speed`.
    pub(super) fn step(&mut self, rider: &mut Rider, speed: Vect) {
        self.move_rider(rider);
        self.transform(self.platform).position += speed * FIXED_DT;
        self.end_step();
    }

    pub(super) fn steps(&mut self, rider: &mut Rider, count: usize, speed: Vect) {
        for _ in 0..count {
            self.step(rider, speed);
        }
    }

    /// The center of the character, from the center of the top of the platform. The height is the
    /// gap below the character.
    pub(super) fn place(&mut self, rider: &Rider) -> Vect {
        let character = self.transform(rider.entity).position;
        let platform = self.transform(self.platform).position;
        character - platform - Vect::Y * 2.0 * HALF_HEIGHT
    }
}

pub(super) fn assert_near(value: Vect, expected: Vect, case: &str) {
    assert!(
        value.abs_diff_eq(expected, 0.001),
        "{case} gives {value} and not {expected}"
    );
}
