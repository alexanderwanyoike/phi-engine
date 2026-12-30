use phi_core::Entity;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhysicsEventKind {
    TriggerEnter,
    TriggerExit,
    ContactEnter,
    ContactExit,
}

/// A collision event between two live entities, in index order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicsEvent {
    pub kind: PhysicsEventKind,
    pub first: Entity,
    pub second: Entity,
}

/// Events from the latest fixed step, in deterministic order. The physics plugin clears them in
/// `FixedUpdate`. A system that adds its own event must run after that and before the scripts.
#[derive(Debug, Default)]
pub struct PhysicsEvents(pub Vec<PhysicsEvent>);
