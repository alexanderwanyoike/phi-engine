//! Boxes of one unit that can touch, for the tests of the contact events.

use phi_core::Entity;
use phi_scene::{Body, BodyKind, PhysicsEventKind, PhysicsEvents};

use super::character_scene::box_shape;
use super::dim::{Collider, Vect};
use super::platform_scene::Ride;

pub(super) type Event = (PhysicsEventKind, Entity, Entity);

pub(super) fn enter(first: Entity, second: Entity) -> Event {
    (PhysicsEventKind::ContactEnter, first, second)
}

pub(super) fn exit(first: Entity, second: Entity) -> Event {
    (PhysicsEventKind::ContactExit, first, second)
}

/// A world with no gravity. A box touches the next one when their centers are 1 unit apart.
pub(super) struct ContactScene {
    pub(super) ride: Ride,
}

impl ContactScene {
    pub(super) fn new() -> Self {
        Self {
            ride: Ride::with_no_platform(),
        }
    }

    /// A box with contact events and with its own body.
    pub(super) fn body(&mut self, position: Vect, kind: BodyKind) -> Entity {
        let entity = self.part(position);
        self.set_body(entity, kind);
        entity
    }

    /// A box with contact events and with no body.
    pub(super) fn part(&mut self, position: Vect) -> Entity {
        let entity = self.ride.wall(position, 0.5, 0.5);
        self.collider(entity).contact_events = true;
        entity
    }

    /// A dynamic box that touches a static one. Only the static box asks for the events.
    pub(super) fn touching_pair(&mut self) -> [Entity; 2] {
        let wall = self.body(Vect::ZERO, BodyKind::Static);
        let body = self.body(Vect::X, BodyKind::Dynamic);
        self.collider(body).contact_events = false;
        [wall, body]
    }

    pub(super) fn set_body(&mut self, entity: Entity, kind: BodyKind) {
        let body = Body {
            kind,
            ..Default::default()
        };
        self.ride.world.insert_component(entity, body);
    }

    pub(super) fn collider(&mut self, entity: Entity) -> &mut Collider {
        self.ride.world.get_component_mut(entity).unwrap()
    }

    pub(super) fn resize(&mut self, entity: Entity, half_width: f32, half_height: f32) {
        self.collider(entity).shape = box_shape(half_width, half_height);
    }

    pub(super) fn step(&mut self) -> Vec<Event> {
        let Ride { world, physics, .. } = &mut self.ride;
        physics.prepare_step(world);
        physics.step(world);
        let events = &world.get_resource::<PhysicsEvents>().unwrap().0;
        events
            .iter()
            .map(|event| (event.kind, event.first, event.second))
            .collect()
    }

    pub(super) fn steps(&mut self, count: usize) -> Vec<Event> {
        (0..count).flat_map(|_| self.step()).collect()
    }
}
