//! `Hidden` takes an entity and the entities below it out of the picture, as `visible = false`
//! in Godot. Physics, scripts, animation and sound go on.

use phi_core::{Entity, Transform2D, Transform3D, World};

use crate::hierarchy::ancestors;

/// Takes this entity and each entity below it out of the picture. A child below it cannot show
/// itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hidden;

/// This entity or an entity above it has `Hidden`. Only `propagate_transforms` writes it, on the
/// entities with a transform, so no file, export or wire has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HiddenInTree;

/// Whether `entity` is in the picture, from the last `propagate_transforms`. An entity with no
/// transform has no marker, so its value comes from the tree now.
pub fn visible_in_tree(world: &World, entity: Entity) -> bool {
    if world.get_component::<Transform3D>(entity).is_none()
        && world.get_component::<Transform2D>(entity).is_none()
    {
        return visible_in_tree_now(world, entity);
    }
    world.get_component::<HiddenInTree>(entity).is_none()
}

/// Whether `entity` is in the picture now, from `Hidden` on it and on the entities above it.
pub fn visible_in_tree_now(world: &World, entity: Entity) -> bool {
    !any_hidden(world)
        || !std::iter::once(entity)
            .chain(ancestors(world, entity))
            .any(|entity| world.get_component::<Hidden>(entity).is_some())
}

/// Removes each `HiddenInTree`, and tells if the walk must write them again.
pub(crate) fn clear_hidden_markers(world: &mut World) -> bool {
    let marked: Vec<Entity> = world
        .components::<HiddenInTree>()
        .map(|markers| markers.keys().copied().collect())
        .unwrap_or_default();
    for entity in marked {
        world.remove_component::<HiddenInTree>(entity);
    }
    any_hidden(world)
}

fn any_hidden(world: &World) -> bool {
    world
        .components::<Hidden>()
        .is_some_and(|hidden| !hidden.is_empty())
}
