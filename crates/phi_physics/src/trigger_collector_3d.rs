use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};

use phi_core::{Entity, World};
use phi_scene::{PhysicsEvent, PhysicsEventKind};

use crate::dim::rapier::geometry::{ColliderHandle, CollisionEvent};
use crate::dim::rapier::pipeline::ChannelEventCollector;
use crate::dim::RapierWorld;

pub(crate) struct TriggerCollector3D {
    handler: ChannelEventCollector,
    receiver: Receiver<CollisionEvent>,
    known: HashMap<ColliderHandle, Entity>,
}

impl Default for TriggerCollector3D {
    fn default() -> Self {
        let (sender, receiver) = mpsc::channel();
        let (force_sender, _) = mpsc::channel();
        let (tear_sender, _) = mpsc::channel();
        Self {
            handler: ChannelEventCollector::new(sender, force_sender, tear_sender),
            receiver,
            known: HashMap::new(),
        }
    }
}

impl TriggerCollector3D {
    pub fn has_known_colliders(&self) -> bool {
        !self.known.is_empty()
    }

    pub fn step(&mut self, physics: &mut RapierWorld, world: &World) -> Vec<PhysicsEvent> {
        // Keep removed handles until Rapier emits the corresponding exit.
        self.known.extend(
            physics
                .colliders
                .iter()
                .map(|(handle, collider)| (handle, Entity::from_u64(collider.user_data as u64))),
        );
        physics.step_with_events(&(), &self.handler);
        let mut events: Vec<PhysicsEvent> = self
            .receiver
            .try_iter()
            .filter_map(|event| {
                if !event.sensor() {
                    return None;
                }
                let mut first = *self.known.get(&event.collider1())?;
                let mut second = *self.known.get(&event.collider2())?;
                if !world.is_alive(first) || !world.is_alive(second) {
                    return None;
                }
                if entity_key(first) > entity_key(second) {
                    std::mem::swap(&mut first, &mut second);
                }
                let kind = if event.started() {
                    PhysicsEventKind::TriggerEnter
                } else {
                    PhysicsEventKind::TriggerExit
                };
                Some(PhysicsEvent {
                    kind,
                    first,
                    second,
                })
            })
            .collect();
        events.sort_unstable_by_key(|event| {
            (
                event.kind,
                entity_key(event.first),
                entity_key(event.second),
            )
        });
        self.known
            .retain(|handle, _| physics.colliders.contains(*handle));
        events
    }
}

fn entity_key(entity: Entity) -> (u32, u32) {
    (entity.index, entity.generation)
}
