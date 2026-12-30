use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver};

use phi_core::{Entity, World};
use phi_scene::{PhysicsEvent, PhysicsEventKind};

use super::dim::rapier::geometry::{ColliderHandle, CollisionEvent};
use super::dim::rapier::pipeline::{ChannelEventCollector, PhysicsHooks};
use super::dim::RapierWorld;

pub(crate) struct EventCollector {
    handler: ChannelEventCollector,
    receiver: Receiver<CollisionEvent>,
    known: HashMap<ColliderHandle, Entity>,
}

impl Default for EventCollector {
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

impl EventCollector {
    pub fn has_known_colliders(&self) -> bool {
        !self.known.is_empty()
    }

    pub fn step(
        &mut self,
        physics: &mut RapierWorld,
        hooks: &dyn PhysicsHooks,
        world: &World,
    ) -> Vec<PhysicsEvent> {
        // Keep removed handles until Rapier emits the corresponding exit. The surface of a soft
        // body is not known, so cloth gives no events.
        self.known.extend(
            physics
                .colliders
                .iter()
                .filter(|(_, collider)| collider.deformable_mesh_ref().is_none())
                .map(|(handle, collider)| (handle, Entity::from_u64(collider.user_data as u64))),
        );
        physics.step_with_events(hooks, &self.handler);
        let changes = self.receiver.try_iter().filter_map(|event| {
            let mut first = *self.known.get(&event.collider1())?;
            let mut second = *self.known.get(&event.collider2())?;
            if !world.is_alive(first) || !world.is_alive(second) {
                return None;
            }
            if entity_key(first) > entity_key(second) {
                std::mem::swap(&mut first, &mut second);
            }
            Some(Change {
                pair: Pair {
                    sensor: event.sensor(),
                    first,
                    second,
                },
                started: event.started(),
                removed: event.removed(),
            })
        });
        let mut events: Vec<_> = without_replaced_colliders(changes.collect())
            .into_iter()
            .map(Change::event)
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

/// The entities of two colliders, in index order.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Pair {
    /// One of the colliders is a sensor, so the event is a trigger event and not a contact event.
    sensor: bool,
    first: Entity,
    second: Entity,
}

struct Change {
    pair: Pair,
    started: bool,
    /// Rapier stopped the pair because one of its colliders is gone.
    removed: bool,
}

impl Change {
    fn event(self) -> PhysicsEvent {
        PhysicsEvent {
            kind: match (self.pair.sensor, self.started) {
                (true, true) => PhysicsEventKind::TriggerEnter,
                (true, false) => PhysicsEventKind::TriggerExit,
                (false, true) => PhysicsEventKind::ContactEnter,
                (false, false) => PhysicsEventKind::ContactExit,
            },
            first: self.pair.first,
            second: self.pair.second,
        }
    }
}

/// An edit of a collider, for example a new size, makes it again. If it still touches the other
/// one, Rapier gives an exit for the old collider and an enter for the new one in the same step,
/// but for the entities nothing changed. Rapier marks only the exit of a removed collider. So a
/// fast body that crosses a thin sensor in one step keeps its enter and its exit.
fn without_replaced_colliders(mut changes: Vec<Change>) -> Vec<Change> {
    let pairs = |keep: fn(&Change) -> bool| -> HashSet<Pair> {
        let kept = changes.iter().filter(|change| keep(change));
        kept.map(|change| change.pair).collect()
    };
    let entered = pairs(|change| change.started);
    let removed = pairs(|change| change.removed);
    changes.retain(|change| {
        if change.started {
            !removed.contains(&change.pair)
        } else {
            !(change.removed && entered.contains(&change.pair))
        }
    });
    changes
}

fn entity_key(entity: Entity) -> (u32, u32) {
    (entity.index, entity.generation)
}
