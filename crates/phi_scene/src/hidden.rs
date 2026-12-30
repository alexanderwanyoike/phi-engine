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
pub(crate) struct HiddenInTree;

/// Adds or removes the `Hidden` of `entity`.
pub fn set_hidden(world: &mut World, entity: Entity, hidden: bool) {
    if hidden {
        world.insert_component(entity, Hidden);
    } else {
        world.remove_component::<Hidden>(entity);
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{propagate_transforms, set_parent, KeepTransform};

    fn parent_and_child(world: &mut World) -> Entity {
        let [parent, child] = [world.spawn(), world.spawn()];
        world.insert_component(parent, Transform3D::default());
        world.insert_component(child, Transform3D::default());
        set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
        parent
    }

    fn markers(world: &World) -> usize {
        world
            .components::<HiddenInTree>()
            .map_or(0, |markers| markers.len())
    }

    #[test]
    fn the_markers_go_in_the_walk_after_the_last_hidden_goes() {
        let mut world = World::new();
        let parent = parent_and_child(&mut world);
        world.insert_component(parent, Hidden);
        propagate_transforms(&mut world);
        assert_eq!(markers(&world), 2);
        world.remove_component::<Hidden>(parent);
        propagate_transforms(&mut world);
        assert_eq!(markers(&world), 0);
    }

    #[test]
    fn a_world_with_no_hidden_has_no_markers() {
        let mut world = World::new();
        parent_and_child(&mut world);
        propagate_transforms(&mut world);
        assert_eq!(markers(&world), 0);
    }
}
