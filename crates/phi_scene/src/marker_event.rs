use std::sync::Arc;

use phi_core::Entity;

use crate::ModelPath;

/// A marker that the clock of a main clip passed in the last fixed step.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerEvent {
    pub entity: Entity,
    /// None for the base.
    pub layer: Option<String>,
    pub clip: String,
    pub file: ModelPath,
    pub name: Arc<str>,
    pub time: f32,
    /// The main clip weight times the layer weight, from 0 to 1.
    pub weight: f32,
}

/// The markers that the last fixed step passed, by entity index and then in clock order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarkerEvents(pub Vec<MarkerEvent>);
