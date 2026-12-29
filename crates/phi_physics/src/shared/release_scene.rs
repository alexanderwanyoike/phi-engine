//! A hand that carries a kinematic body, for the tests of a body that becomes dynamic.

use phi_core::{Entity, World};
use phi_scene::{set_parent, Body, BodyKind, CharacterBody, KeepTransform};

use super::character_move::CharacterMove;
use super::character_scene::{box_shape, tilt, FIXED_DT};
use super::dim::rapier::dynamics::RigidBody;
use super::dim::{Collider, PhysicsTeleport, Transform, Vect};
use super::physics_world::PhysicsWorld;
use crate::PhysicsSettings;

pub(super) const SPEED: f32 = 3.0;
pub(super) const ONE_STEP: f32 = SPEED * FIXED_DT;

pub(super) struct Throw {
    pub(super) world: World,
    physics: PhysicsWorld,
    pub(super) hand: Entity,
    pub(super) object: Entity,
}

impl Throw {
    /// The object is 1 unit to the right of the hand and has gravity in no test. The hand has a
    /// kinematic body, because an entity without a moving body cannot teleport.
    pub(super) fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(PhysicsSettings {
            gravity: Default::default(),
            gravity_2d: Default::default(),
            ..Default::default()
        });
        let [hand, object] = [Vect::ZERO, Vect::X].map(|position| {
            let entity = world.spawn();
            let transform = Transform {
                position,
                ..Default::default()
            };
            world.insert_component(entity, transform);
            entity
        });
        let collider = Collider {
            shape: box_shape(0.25, 0.25),
            ..Default::default()
        };
        world.insert_component(object, collider);
        for entity in [hand, object] {
            let kinematic = Body {
                kind: BodyKind::Kinematic,
                ..Default::default()
            };
            world.insert_component(entity, kinematic);
        }
        let mut throw = Self {
            world,
            physics: PhysicsWorld::default(),
            hand,
            object,
        };
        throw.set_parent(Some(hand));
        throw
    }

    /// The hand moved to the right in 3 fixed steps.
    pub(super) fn in_motion() -> Self {
        let mut throw = Self::new();
        for _ in 0..3 {
            throw.step(|_| (), |throw| throw.move_hand(Vect::X * ONE_STEP));
        }
        throw
    }

    /// One frame with the edits of `onUpdate`, and then of `onFixedUpdate`.
    pub(super) fn step(&mut self, update: impl FnOnce(&mut Self), fixed: impl FnOnce(&mut Self)) {
        update(self);
        self.physics.prepare_step(&mut self.world);
        fixed(self);
        self.physics.step(&mut self.world);
    }

    pub(super) fn set_parent(&mut self, parent: Option<Entity>) {
        set_parent(&mut self.world, self.object, parent, KeepTransform::World).unwrap();
    }

    pub(super) fn set_kind(&mut self, kind: BodyKind) {
        let body = self.world.get_component_mut::<Body>(self.object);
        body.unwrap().kind = kind;
    }

    pub(super) fn release(&mut self) {
        self.set_kind(BodyKind::Dynamic);
    }

    pub(super) fn transform(&mut self, entity: Entity) -> &mut Transform {
        self.world.get_component_mut::<Transform>(entity).unwrap()
    }

    pub(super) fn move_hand(&mut self, motion: Vect) {
        self.transform(self.hand).position += motion;
    }

    pub(super) fn turn_hand(&mut self, angle: f32) {
        self.transform(self.hand).rotation = tilt(angle);
    }

    /// `Physics.resetPhysicsInterpolation()` of the entity.
    pub(super) fn reset(&mut self, entity: Entity) {
        self.world.insert_component(entity, PhysicsTeleport);
    }

    /// Changes the object into a character.
    pub(super) fn make_character(&mut self) {
        self.world.remove_component::<Body>(self.object);
        self.world
            .insert_component(self.object, CharacterBody::default());
    }

    /// `moveAndSlide()` of the object, which is a character.
    pub(super) fn walk(&mut self, velocity: Vect) {
        let Transform {
            position, rotation, ..
        } = *self.transform(self.object);
        let movement = self
            .physics
            .move_and_slide(&CharacterMove {
                entity: self.object,
                position,
                rotation,
                velocity,
                settings: CharacterBody::default(),
                fixed_dt: FIXED_DT,
            })
            .unwrap();
        self.transform(self.object).position = movement.position;
    }

    pub(super) fn body(&self) -> &RigidBody {
        self.physics.body(self.object).unwrap()
    }

    /// The position in the world and the velocity of the object.
    pub(super) fn motion(&self) -> (Vect, Vect) {
        let body = self.body();
        (
            Vect::from_array(body.translation().to_array()),
            Vect::from_array(body.linvel().to_array()),
        )
    }
}

pub(super) fn assert_motion(throw: &Throw, position: Vect, velocity: Vect) {
    let (found_position, found_velocity) = throw.motion();
    assert!(
        found_position.abs_diff_eq(position, 1e-4) && found_velocity.abs_diff_eq(velocity, 1e-3),
        "the object is at {found_position} with {found_velocity}, and not at {position} with \
         {velocity}"
    );
}
