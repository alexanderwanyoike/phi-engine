//! The tree of entities, with a parent and its children.
//!
//! The design copies `ChildOf`, `Children` and the despawn of the children from Bevy 0.19.0
//! (`crates/bevy_ecs/src/hierarchy.rs`, MIT or Apache 2.0). Phi checks for a cycle, which Bevy
//! does not do, and walks the tree without recursion.

mod child_of;
mod children;
mod error;
mod keep_transform;
mod transform_kind;

pub use child_of::ChildOf;
pub use children::Children;
pub use error::HierarchyError;
pub use keep_transform::KeepTransform;
pub use transform_kind::TransformKind;

use phi_core::{Entity, World};

use crate::world_transform::keep_world_transform;
use crate::{InterpolatedPose2D, InterpolatedPose3D};

/// Makes `parent` the parent of `child`, or makes `child` a root when `parent` is `None`.
/// The child goes at the end of the children of its new parent, also when the parent is the
/// same as before.
pub fn set_parent(
    world: &mut World,
    child: Entity,
    parent: Option<Entity>,
    keep: KeepTransform,
) -> Result<(), HierarchyError> {
    check_parent(world, child, parent)?;
    let parent_changed = world.get_component::<ChildOf>(child).map(ChildOf::parent) != parent;
    match keep {
        KeepTransform::Local => link(world, child, parent),
        KeepTransform::World => {
            keep_world_transform(world, child, parent, |world| link(world, child, parent))?;
        }
    }
    if parent_changed {
        // The previous pose belongs to the old parent coordinate system.
        world.remove_component::<InterpolatedPose2D>(child);
        world.remove_component::<InterpolatedPose3D>(child);
    }
    Ok(())
}

/// Removes `entity`, all its descendants and the link from its parent. Each child goes before
/// its parent, so no child points to a removed parent. Gives `false` when `entity` is not alive.
pub fn despawn_tree(world: &mut World, entity: Entity) -> bool {
    if !world.is_alive(entity) {
        return false;
    }
    link(world, entity, None);
    for descendant in descendants(world, entity).into_iter().rev() {
        world.despawn(descendant);
    }
    world.despawn(entity)
}

/// The parent of `entity`, then the parent of that parent, up to the root. The walk stops at
/// a parent that is not alive.
pub fn ancestors(world: &World, entity: Entity) -> impl Iterator<Item = Entity> + '_ {
    std::iter::successors(live_parent(world, entity), move |&ancestor| {
        live_parent(world, ancestor)
    })
}

/// All the descendants of `entity`, depth-first in child order. A child that is not alive is
/// not in the list.
pub fn descendants(world: &World, entity: Entity) -> Vec<Entity> {
    let mut found = Vec::new();
    let mut stack: Vec<Entity> = live_children(world, entity).rev().collect();
    while let Some(next) = stack.pop() {
        found.push(next);
        stack.extend(live_children(world, next).rev());
    }
    found
}

fn check_parent(
    world: &World,
    child: Entity,
    parent: Option<Entity>,
) -> Result<(), HierarchyError> {
    if !world.is_alive(child) {
        return Err(HierarchyError::EntityNotFound(child.to_u64()));
    }
    let Some(parent) = parent else {
        return Ok(());
    };
    if !world.is_alive(parent) {
        return Err(HierarchyError::ParentNotFound(parent.to_u64()));
    }
    if parent == child || ancestors(world, parent).any(|a| a == child) {
        return Err(HierarchyError::Cycle {
            child: child.to_u64(),
            parent: parent.to_u64(),
        });
    }
    Ok(())
}

fn link(world: &mut World, child: Entity, parent: Option<Entity>) {
    unlink(world, child);
    let Some(parent) = parent else {
        return;
    };
    world.insert_component(child, ChildOf::new(parent));
    match world.get_component_mut::<Children>(parent) {
        Some(children) => children.push(child),
        None => {
            world.insert_component(parent, Children::new(child));
        }
    }
}

fn unlink(world: &mut World, child: Entity) {
    let Some(old) = world.remove_component::<ChildOf>(child) else {
        return;
    };
    let old_parent = old.parent();
    let Some(children) = world.get_component_mut::<Children>(old_parent) else {
        return;
    };
    children.remove(child);
    if children.is_empty() {
        world.remove_component::<Children>(old_parent);
    }
}

pub(crate) fn live_parent(world: &World, entity: Entity) -> Option<Entity> {
    world
        .get_component::<ChildOf>(entity)
        .map(ChildOf::parent)
        .filter(|&parent| world.is_alive(parent))
}

pub(crate) fn live_children(
    world: &World,
    entity: Entity,
) -> impl DoubleEndedIterator<Item = Entity> + '_ {
    world
        .get_component::<Children>(entity)
        .map_or(&[][..], Children::as_slice)
        .iter()
        .copied()
        .filter(move |&child| world.is_alive(child))
}
