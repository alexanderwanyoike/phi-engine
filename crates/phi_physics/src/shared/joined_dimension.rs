use phi_core::{Entity, Name, World};
use phi_scene::{ancestors, Collider3D, PhysicsDimension};

use super::dim;

/// A collider without its own body, whose nearest body above it is in the other physics world.
/// Physics passes over that body. A script or a tool can make this tree in a running game.
pub(crate) struct BlockedJoin {
    pub collider: Entity,
    pub body: Entity,
}

impl BlockedJoin {
    pub(crate) fn warning(&self, world: &World) -> String {
        let (this, other, advice) = match dim::DIMENSION {
            // Without its transform3d, a body with a collider3d is in no physics world.
            PhysicsDimension::Two if world.get_component::<Collider3D>(self.body).is_some() => (
                "2D",
                "3D",
                "remove transform3d from the 3D body and change its collider3d to a collider2d",
            ),
            PhysicsDimension::Two => ("2D", "3D", "remove transform3d from the 3D body"),
            PhysicsDimension::Three => ("3D", "2D", "move it below a 3D body"),
        };
        format!(
            "The {this} collider \"{}\" (entity {}) cannot join the {other} body {}(entity {}) \
             above it, so physics passes over that body. Give the collider its own body, or \
             {advice}",
            entity_path(world, self.collider),
            self.collider.to_u64(),
            world
                .get_component::<Name>(self.body)
                .map_or_else(String::new, |name| format!("\"{}\" ", name.0)),
            self.body.to_u64(),
        )
    }
}

/// The names of the entity and its ancestors, from the root, for a warning.
pub(crate) fn entity_path(world: &World, entity: Entity) -> String {
    let mut path: Vec<_> = ancestors(world, entity)
        .map(|ancestor| segment(world, ancestor))
        .collect();
    path.reverse();
    path.push(segment(world, entity));
    path.join("/")
}

fn segment(world: &World, entity: Entity) -> String {
    world.get_component::<Name>(entity).map_or_else(
        || format!("entity {}", entity.to_u64()),
        |name| name.0.clone(),
    )
}

pub(crate) fn other_dimension() -> PhysicsDimension {
    match dim::DIMENSION {
        PhysicsDimension::Two => PhysicsDimension::Three,
        PhysicsDimension::Three => PhysicsDimension::Two,
    }
}
