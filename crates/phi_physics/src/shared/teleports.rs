use phi_core::{Entity, World};
use phi_scene::ancestors;

use super::dim::PhysicsTeleport;

/// The entities that teleport before the next physics step.
pub(crate) struct Teleports<'a> {
    world: &'a World,
    entities: Vec<Entity>,
}

impl<'a> Teleports<'a> {
    pub fn read(world: &'a World) -> Self {
        let teleports = world.query::<PhysicsTeleport>().into_iter();
        Self {
            world,
            entities: teleports.map(|(entity, _)| entity).collect(),
        }
    }

    pub fn has(&self, entity: Entity) -> bool {
        self.entities.contains(&entity)
    }

    /// If the entity or one above it teleports.
    pub fn reach(&self, entity: Entity) -> bool {
        // Most steps have no teleport, so they do not look at the parents of each body.
        !self.entities.is_empty()
            && (self.has(entity) || ancestors(self.world, entity).any(|above| self.has(above)))
    }
}
