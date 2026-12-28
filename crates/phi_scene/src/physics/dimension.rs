use phi_core::{Entity, Transform2D, Transform3D, World};

use crate::{Body, CharacterBody, Collider2D, Collider3D};

/// The physics world that an entity is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicsDimension {
    Two,
    Three,
}

/// The components that select the physics world of an entity or of a node in a file.
pub(crate) trait DimensionParts {
    fn has_collider_2d(&self) -> bool;
    fn has_collider_3d(&self) -> bool;
    fn has_transform_2d(&self) -> bool;
    fn has_transform_3d(&self) -> bool;
    fn has_body(&self) -> bool;

    fn has_transform(&self, dimension: PhysicsDimension) -> bool {
        match dimension {
            PhysicsDimension::Two => self.has_transform_2d(),
            PhysicsDimension::Three => self.has_transform_3d(),
        }
    }

    // Physics calls this for each body in each step, so it reads a transform only when it needs it.
    fn dimension(&self) -> Option<PhysicsDimension> {
        match (self.has_collider_2d(), self.has_collider_3d()) {
            (true, true) => None,
            (true, false) => (self.has_transform_2d() || !self.has_transform_3d())
                .then_some(PhysicsDimension::Two),
            (false, true) => (self.has_transform_3d() || !self.has_transform_2d())
                .then_some(PhysicsDimension::Three),
            (false, false) if !self.has_body() => None,
            (false, false) if self.has_transform_3d() => Some(PhysicsDimension::Three),
            (false, false) => self.has_transform_2d().then_some(PhysicsDimension::Two),
        }
    }
}

pub(super) struct LiveEntity<'a> {
    pub world: &'a World,
    pub entity: Entity,
}

impl LiveEntity<'_> {
    fn has<T: 'static>(&self) -> bool {
        self.world.get_component::<T>(self.entity).is_some()
    }
}

impl DimensionParts for LiveEntity<'_> {
    fn has_collider_2d(&self) -> bool {
        self.has::<Collider2D>()
    }

    fn has_collider_3d(&self) -> bool {
        self.has::<Collider3D>()
    }

    fn has_transform_2d(&self) -> bool {
        self.has::<Transform2D>()
    }

    fn has_transform_3d(&self) -> bool {
        self.has::<Transform3D>()
    }

    fn has_body(&self) -> bool {
        self.has::<Body>() || self.has::<CharacterBody>()
    }
}

/// The one physics world of `entity`, or `None` when physics ignores the entity. The loader
/// refuses both colliders, and a collider with only a transform of the other dimension.
pub fn physics_dimension(world: &World, entity: Entity) -> Option<PhysicsDimension> {
    LiveEntity { world, entity }.dimension()
}

pub(crate) fn has_body(world: &World, entity: Entity) -> bool {
    LiveEntity { world, entity }.has_body()
}
