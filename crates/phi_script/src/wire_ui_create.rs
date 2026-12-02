use phi_ui::{ElementId, OwnerId};
use serde::Deserialize;
use serde_json::{Map, Value};

/// A new interface element from the scripts. The kind and the properties stay JSON until
/// Rust checks them, so that a wrong element does not stop the other commands of the step.
#[derive(Debug, Deserialize)]
pub struct WireUiCreate {
    pub id: ElementId,
    pub parent: Option<ElementId>,
    pub owner: OwnerId,
    pub kind: String,
    pub props: Map<String, Value>,
}
