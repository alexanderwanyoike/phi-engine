use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver};

use phi_core::{Entity, World};
use phi_scene::{PhysicsEvent, PhysicsEventKind};

use super::dim::rapier::geometry::{ColliderHandle, CollisionEvent};
use super::dim::rapier::pipeline::{ChannelEventCollector, PhysicsHooks};
use super::dim::RapierWorld;

pub(crate) struct TriggerCollector {
    handler: ChannelEventCollector,
    receiver: Receiver<CollisionEvent>,
    known: HashMap<ColliderHandle, Entity>,
}

impl Default for TriggerCollector {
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

impl TriggerCollector {
    pub fn has_known_colliders(&self) -> bool {
        !self.known.is_empty()
    }

    pub fn step(
        &mut self,
        physics: &mut RapierWorld,
        hooks: &dyn PhysicsHooks,
        world: &World,
    ) -> Vec<PhysicsEvent> {
        // Keep removed handles until Rapier emits the corresponding exit.
        self.known.extend(
            physics
                .colliders
                .iter()
                .map(|(handle, collider)| (handle, Entity::from_u64(collider.user_data as u64))),
        );
        physics.step_with_events(hooks, &self.handler);
        let events = self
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
                let trigger = PhysicsEvent {
                    kind,
                    first,
                    second,
                };
                Some((trigger, event.removed()))
            })
            .collect();
        let mut events = without_replaced_colliders(events);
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

/// An edit of a collider, for example a new size, makes it again. If it stays inside a sensor,
/// Rapier gives an exit for the old collider and an enter for the new one in the same step, but
/// for the entities nothing changed. Rapier marks only the exit of a removed collider. So a fast
/// body that crosses a thin sensor in one step keeps its enter and its exit.
fn without_replaced_colliders(events: Vec<(PhysicsEvent, bool)>) -> Vec<PhysicsEvent> {
    let pair = |event: &PhysicsEvent| (event.first, event.second);
    let mut entered = HashSet::new();
    let mut removed = HashSet::new();
    for (event, is_removed) in &events {
        if event.kind == PhysicsEventKind::TriggerEnter {
            entered.insert(pair(event));
        } else if *is_removed {
            removed.insert(pair(event));
        }
    }
    events
        .into_iter()
        .filter(|(event, is_removed)| match event.kind {
            PhysicsEventKind::TriggerEnter => !removed.contains(&pair(event)),
            PhysicsEventKind::TriggerExit => !(*is_removed && entered.contains(&pair(event))),
        })
        .map(|(event, _)| event)
        .collect()
}

fn entity_key(entity: Entity) -> (u32, u32) {
    (entity.index, entity.generation)
}
