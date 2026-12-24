use phi_core::{Entity, Name, World};
use serde::Serialize;

/// An entity in the answer of a query. An entity with no name has no `name` field, as in `scene.list`.
#[derive(Serialize)]
pub(super) struct FoundEntity {
    id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

impl FoundEntity {
    pub(super) fn new(world: &World, entity: Entity) -> Self {
        Self {
            id: entity.to_u64(),
            name: world
                .get_component::<Name>(entity)
                .map(|name| name.0.clone()),
        }
    }
}
