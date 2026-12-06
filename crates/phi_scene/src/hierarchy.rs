//! The tree of entities: a parent and its children.
//!
//! The design copies `ChildOf`, `Children` and the despawn of the children from Bevy 0.19
//! (`crates/bevy_ecs/src/hierarchy.rs`, MIT or Apache-2.0). Phi checks for a cycle, which Bevy
//! does not do, and walks the tree without recursion.

mod child_of;
mod children;
mod error;

pub use child_of::ChildOf;
pub use children::Children;
pub use error::HierarchyError;

use phi_core::{Entity, World};

/// Which transform of the child stays the same when its parent changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepTransform {
    /// The local transform stays, so the world transform follows the new parent.
    Local,
}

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
    match keep {
        KeepTransform::Local => link(world, child, parent),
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
    // Only a child with children can be an ancestor of the parent. This check keeps the build
    // of a deep tree from the root down linear.
    let has_children = world.get_component::<Children>(child).is_some();
    if parent == child || (has_children && ancestors(world, parent).any(|a| a == child)) {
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

fn live_parent(world: &World, entity: Entity) -> Option<Entity> {
    world
        .get_component::<ChildOf>(entity)
        .map(ChildOf::parent)
        .filter(|&parent| world.is_alive(parent))
}

fn live_children(world: &World, entity: Entity) -> impl DoubleEndedIterator<Item = Entity> + '_ {
    world
        .get_component::<Children>(entity)
        .map_or(&[][..], Children::as_slice)
        .iter()
        .copied()
        .filter(move |&child| world.is_alive(child))
}
