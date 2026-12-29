use phi_core::{Entity, World};
use phi_scene::{ancestors, joined_body, Body, BodyKind, CharacterBody, Joint};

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

    /// If an entity above the dynamic `entity` teleports and leaves it where it is in the world.
    pub fn leaves(&self, entity: Entity) -> bool {
        self.body_kind(entity) == Some(BodyKind::Dynamic)
            && !self.has(entity)
            && self.reach(entity)
            && !self.takes_joined(entity)
    }

    /// If the character `entity` teleports together with an entity above it. Its place below that
    /// entity is then its new place. In each other case, the character does not go with its parent.
    pub fn takes_character(&self, entity: Entity) -> bool {
        if !self.has(entity) {
            return false;
        }
        for above in ancestors(self.world, entity) {
            if self.has(above) {
                return true;
            }
            // These bodies also do not go with their parent, so the character stays with them.
            if self.is_character(above) {
                return false;
            }
            if self.body_kind(above) == Some(BodyKind::Dynamic) {
                return self.takes_joined(above);
            }
        }
        false
    }

    fn is_character(&self, entity: Entity) -> bool {
        self.world.get_component::<CharacterBody>(entity).is_some()
    }

    fn body_kind(&self, entity: Entity) -> Option<BodyKind> {
        let body = self.world.get_component::<Body>(entity);
        body.map(|body| body.kind)
    }

    /// If a teleport takes the body of `entity` with the body that its enabled joint joins. A chain
    /// of joints counts, so a panel on a panel of a drone goes with the drone. Without this, the
    /// joint pulls the body to the new place at a very high speed.
    pub fn takes_joined(&self, entity: Entity) -> bool {
        if self.entities.is_empty() {
            return false;
        }
        let mut current = entity;
        loop {
            let enabled = self
                .world
                .get_component::<Joint>(current)
                .is_some_and(|joint| joint.enabled);
            let Some(other) = joined_body(self.world, current).filter(|_| enabled) else {
                return false;
            };
            if self.has(other) {
                return true;
            }
            if self.is_character(other) {
                // A character does not go with its parent.
                return false;
            }
            match self.body_kind(other) {
                Some(BodyKind::Dynamic) => current = other,
                Some(BodyKind::Kinematic | BodyKind::Static) => return self.reach(other),
                None => return false,
            }
        }
    }
}
