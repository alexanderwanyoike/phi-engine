use std::collections::HashMap;

use phi_core::{Entity, World};
use phi_scene::{PhysicsEventKind, PhysicsEvents};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WirePhysicsEvent {
    pub kind: PhysicsEventKind,
    pub first: i64,
    pub second: i64,
}

pub(crate) fn read_physics_events(
    world: &World,
    ids: &HashMap<Entity, i64>,
) -> Vec<WirePhysicsEvent> {
    let Some(events) = world.get_resource::<PhysicsEvents>() else {
        return Vec::new();
    };
    events
        .0
        .iter()
        .filter_map(|event| {
            if !world.is_alive(event.first) || !world.is_alive(event.second) {
                return None;
            }
            Some(WirePhysicsEvent {
                kind: event.kind,
                first: *ids.get(&event.first)?,
                second: *ids.get(&event.second)?,
            })
        })
        .collect()
}
