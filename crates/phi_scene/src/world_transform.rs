//! The world transform of each entity, from the local transforms on its path from the root.
//!
//! The design copies the affine `GlobalTransform`, its calculation in `PostUpdate` and
//! `TransformHelper::compute_global_transform` from Bevy 0.19.0 (`crates/bevy_transform/src/
//! components/global_transform.rs`, `systems.rs`, `plugins.rs` and `helper.rs`, MIT or
//! Apache 2.0). Phi calculates all entities in each call, without change detection, and walks
//! the tree without recursion.

mod global_transform_2d;
mod global_transform_3d;
mod local_transform;
mod world_position;

pub use global_transform_2d::GlobalTransform2D;
pub use global_transform_3d::GlobalTransform3D;
pub use world_position::{set_world_position_2d, set_world_position_3d, WorldPosition};

use local_transform::LocalTransform;
use phi_core::{Entity, Transform2D, Transform3D, World};

use crate::hierarchy::{ancestors, live_children, live_parent, HierarchyError};

/// Writes the `GlobalTransform3D` of each entity with a `Transform3D` and the
/// `GlobalTransform2D` of each entity with a `Transform2D`. The chain of an entity stops at
/// the first ancestor without a transform of the same kind, or that is not alive.
pub fn propagate_transforms(world: &mut World) {
    propagate::<Transform3D>(world);
    propagate::<Transform2D>(world);
}

/// The world transform of `entity` now, from its local transform and those of its ancestors.
/// Use it where the world changed after the last `propagate_transforms`.
pub fn world_transform_3d(world: &World, entity: Entity) -> Option<GlobalTransform3D> {
    world_transform_now::<Transform3D>(world, entity)
}

/// The world transform of `entity` now, from its local transform and those of its ancestors.
/// Use it where the world changed after the last `propagate_transforms`.
pub fn world_transform_2d(world: &World, entity: Entity) -> Option<GlobalTransform2D> {
    world_transform_now::<Transform2D>(world, entity)
}

/// Reports whether a local scale collapses the area of the 2D world transform.
pub fn has_zero_scale_in_2d_chain(world: &World, entity: Entity) -> bool {
    std::iter::once(entity)
        .chain(ancestors(world, entity))
        .map_while(|entity| world.get_component::<Transform2D>(entity))
        .any(|local| local.scale.x == 0.0 || local.scale.y == 0.0)
}

/// Runs `link`, which gives `entity` the parent `parent`, then gives `entity` the local
/// transforms that keep its world transforms. Both world transforms are calculated now, because
/// a tool or an earlier command can change the world after the last `propagate_transforms`.
/// The parent's world transform does not depend on the link, because the parent is not in the
/// tree of `entity`. Nothing changes when a world transform cannot be inverted.
pub(crate) fn keep_world_transform(
    world: &mut World,
    entity: Entity,
    parent: Option<Entity>,
    link: impl FnOnce(&mut World),
) -> Result<(), HierarchyError> {
    let local_3d = local_keeping_world::<Transform3D>(world, entity, parent)?;
    let local_2d = local_keeping_world::<Transform2D>(world, entity, parent)?;
    link(world);
    if let Some(local) = local_3d {
        world.insert_component(entity, local);
    }
    if let Some(local) = local_2d {
        world.insert_component(entity, local);
    }
    Ok(())
}

fn local_keeping_world<L: LocalTransform>(
    world: &World,
    entity: Entity,
    parent: Option<Entity>,
) -> Result<Option<L>, HierarchyError> {
    let Some(kept) = world_transform_now::<L>(world, entity) else {
        return Ok(None);
    };
    let parent = parent.and_then(|parent| world_transform_now::<L>(world, parent));
    L::local_for(&kept, parent.as_ref())
        .map(Some)
        .ok_or(HierarchyError::SingularTransform(entity.to_u64()))
}

fn propagate<L: LocalTransform>(world: &mut World) {
    let stale: Vec<_> = world
        .query::<L::Global>()
        .into_iter()
        .filter_map(|(entity, _)| world.get_component::<L>(entity).is_none().then_some(entity))
        .collect();
    for entity in stale {
        world.remove_component::<L::Global>(entity);
    }

    // The query has no fixed order. The result does not change with it, because each entity has
    // one path from its root, and one root walk calculates it.
    let roots: Vec<(Entity, L)> = world
        .query::<L>()
        .into_iter()
        .filter(|&(entity, _)| parent_local::<L>(world, entity).is_none())
        .map(|(entity, &local)| (entity, local))
        .collect();
    let mut stack = Vec::new();
    for (root, local) in roots {
        stack.push((root, L::Global::from(local)));
        while let Some((entity, global)) = stack.pop() {
            world.insert_component(entity, global);
            stack.extend(live_children(world, entity).filter_map(|child| {
                let local = world.get_component::<L>(child)?;
                Some((child, local.under(&global)))
            }));
        }
    }
}

fn world_transform_now<L: LocalTransform>(world: &World, entity: Entity) -> Option<L::Global> {
    let local = *world.get_component::<L>(entity)?;
    let mut path = vec![local];
    path.extend(ancestors(world, entity).map_while(|a| world.get_component::<L>(a).copied()));
    // From the root down, so that the products come in the same order as in `propagate`, and
    // the result has the same bits.
    let mut path = path.into_iter().rev();
    let root = path.next().map(L::Global::from)?;
    Some(path.fold(root, |parent, local| local.under(&parent)))
}

fn parent_local<L: LocalTransform>(world: &World, entity: Entity) -> Option<&L> {
    live_parent(world, entity).and_then(|parent| world.get_component::<L>(parent))
}
