use phi_core::{Entity, World};

use crate::rest_shape::RestShape;

/// The rest shape of each piece of a model, in the order of its `RigCloth`. It is calculated one
/// time, in the first `FixedUpdate` after the placement.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClothRest(pub Vec<RestShape>);

impl ClothRest {
    pub(crate) fn of(world: &World, model: Entity) -> Option<Self> {
        let cloth = world.get_component::<phi_scene::RigCloth>(model)?;
        Some(Self(
            cloth
                .pieces
                .iter()
                .map(|piece| RestShape::of(world, piece))
                .collect(),
        ))
    }
}
