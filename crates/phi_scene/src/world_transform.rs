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
mod mirror;
mod world_position;

pub use global_transform_2d::{GlobalTransform2D, SingularParentTransform2D};
pub use global_transform_3d::{GlobalTransform3D, SingularParentTransform3D};
pub use mirror::{mirrored_angle, mirrored_rotation};
pub use world_position::{set_world_position_2d, set_world_position_3d, WorldPosition};

use local_transform::LocalTransform;
use phi_core::{Entity, Time, Transform2D, Transform3D, World};

use crate::hierarchy::{ancestors, live_children, live_parent, HierarchyError};

/// Writes the `GlobalTransform3D` of each entity with a `Transform3D` and the
/// `GlobalTransform2D` of each entity with a `Transform2D`. The cached transforms use the
/// render poses of interpolated bodies. For simulation reads, use `world_transform_3d` or
/// `world_transform_2d`. The chain of an entity stops at
/// the first ancestor without a transform of the same kind, or that is not alive.
pub fn propagate_transforms(world: &mut World) {
    let fraction = render_fraction(world);
    propagate::<Transform3D>(world, fraction);
    propagate::<Transform2D>(world, fraction);
}

/// The authoritative world transform of `entity` now, from its local transform and those of
/// its ancestors. This ignores the render interpolation.
pub fn world_transform_3d(world: &World, entity: Entity) -> Option<GlobalTransform3D> {
    world_transform_now::<Transform3D>(world, entity)
}

/// The current 3D parent space if the immediate parent has a transform.
///
/// # Errors
/// Returns the parent entity when its world transform cannot be inverted.
pub fn invertible_parent_transform_3d(
    world: &World,
    entity: Entity,
) -> Result<Option<(Entity, GlobalTransform3D)>, SingularParentTransform3D> {
    invertible_parent::<Transform3D>(world, entity, |global| global.0.matrix3.determinant())
        .map_err(|parent| SingularParentTransform3D { parent })
}

/// The current 2D parent space if the immediate parent has a transform.
///
/// # Errors
/// Returns the parent entity when its world transform cannot be inverted.
pub fn invertible_parent_transform_2d(
    world: &World,
    entity: Entity,
) -> Result<Option<(Entity, GlobalTransform2D)>, SingularParentTransform2D> {
    invertible_parent::<Transform2D>(world, entity, |global| global.affine.matrix2.determinant())
        .map_err(|parent| SingularParentTransform2D { parent })
}

fn invertible_parent<L: LocalTransform>(
    world: &World,
    entity: Entity,
    determinant: fn(&L::Global) -> f32,
) -> Result<Option<(Entity, L::Global)>, Entity> {
    let Some(parent) = live_parent(world, entity) else {
        return Ok(None);
    };
    let Some(global) = world_transform_now::<L>(world, parent) else {
        return Ok(None);
    };
    if !local_transform::invertible(determinant(&global)) {
        return Err(parent);
    }
    Ok(Some((parent, global)))
}

/// The authoritative world transform of `entity` now, from its local transform and those of
/// its ancestors. This ignores the render interpolation.
pub fn world_transform_2d(world: &World, entity: Entity) -> Option<GlobalTransform2D> {
    world_transform_now::<Transform2D>(world, entity)
}

/// Reads the rendered world transform now, without updating the cached transform.
pub fn render_world_transform_3d(world: &World, entity: Entity) -> Option<GlobalTransform3D> {
    render_world_transform::<Transform3D>(world, entity)
}

/// Reads the rendered world transform now, without updating the cached transform.
pub fn render_world_transform_2d(world: &World, entity: Entity) -> Option<GlobalTransform2D> {
    render_world_transform::<Transform2D>(world, entity)
}

/// The local render rotation is also needed by a spot light, whose direction ignores its scale.
pub fn render_local_transform_3d(world: &World, entity: Entity) -> Option<Transform3D> {
    Some(world.get_component::<Transform3D>(entity)?.for_render(
        world,
        entity,
        render_fraction(world),
    ))
}

fn render_fraction(world: &World) -> f32 {
    world
        .get_resource::<Time>()
        .map_or(0.0, Time::fixed_fraction)
}

fn render_world_transform<L: LocalTransform>(world: &World, entity: Entity) -> Option<L::Global> {
    let fraction = render_fraction(world);
    world_transform_with::<L>(world, entity, |entity, local| {
        local.for_render(world, entity, fraction)
    })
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
    // A matrix shows only if the number of its mirrors is odd, so the signs come from the chains,
    // as the physics does. The product of the signs of a chain is the sign of its determinant,
    // so the signs always agree with the relative matrix.
    let signs = world_signs::<L>(world, entity)
        * parent.map_or(L::NO_MIRROR, |parent| world_signs::<L>(world, parent));
    let parent = parent.and_then(|parent| world_transform_now::<L>(world, parent));
    L::local_for(&kept, parent.as_ref(), signs)
        .map(Some)
        .ok_or(HierarchyError::SingularTransform(entity.to_u64()))
}

/// The product of the scale signs from `entity` to the root of its chain.
fn world_signs<L: LocalTransform>(world: &World, entity: Entity) -> L::Signs {
    std::iter::once(entity)
        .chain(ancestors(world, entity))
        .map_while(|entity| world.get_component::<L>(entity))
        .fold(L::NO_MIRROR, |signs, local| signs * local.scale_signs())
}

fn propagate<L: LocalTransform>(world: &mut World, fraction: f32) {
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
        .map(|(entity, &local)| (entity, local.for_render(world, entity, fraction)))
        .collect();
    let mut stack = Vec::new();
    for (root, local) in roots {
        stack.push((root, L::Global::from(local)));
        while let Some((entity, global)) = stack.pop() {
            world.insert_component(entity, global);
            stack.extend(live_children(world, entity).filter_map(|child| {
                let local = world.get_component::<L>(child)?;
                Some((
                    child,
                    local.for_render(world, child, fraction).under(&global),
                ))
            }));
        }
    }
}

/// The transform of `entity` in the space of `ancestor`, as if the entity were its direct child.
/// `None` if a scale between them is zero. The path must have a transform on each entity.
pub(crate) fn transform_below_3d(
    world: &World,
    entity: Entity,
    ancestor: Entity,
) -> Option<Transform3D> {
    transform_below(world, entity, ancestor)
}

/// The 2D form of `transform_below_3d`.
pub(crate) fn transform_below_2d(
    world: &World,
    entity: Entity,
    ancestor: Entity,
) -> Option<Transform2D> {
    transform_below(world, entity, ancestor)
}

fn transform_below<L: LocalTransform>(
    world: &World,
    entity: Entity,
    ancestor: Entity,
) -> Option<L> {
    let local = *world.get_component::<L>(entity)?;
    let mut signs = local.scale_signs();
    let mut path = vec![local];
    for between in ancestors(world, entity).take_while(|&above| above != ancestor) {
        let local = *world.get_component::<L>(between)?;
        signs = signs * local.scale_signs();
        path.push(local);
    }
    if path.len() == 1 {
        // The matrix form can change the last bits.
        return Some(local);
    }
    let mut path = path.into_iter().rev();
    let top = path.next().map(L::Global::from)?;
    let relative = path.fold(top, |parent, local| local.under(&parent));
    L::local_for(&relative, None, signs)
}

fn world_transform_now<L: LocalTransform>(world: &World, entity: Entity) -> Option<L::Global> {
    world_transform_with::<L>(world, entity, |_, local| local)
}

fn world_transform_with<L: LocalTransform>(
    world: &World,
    entity: Entity,
    local_pose: impl Fn(Entity, L) -> L,
) -> Option<L::Global> {
    let local = *world.get_component::<L>(entity)?;
    let mut path = vec![local_pose(entity, local)];
    path.extend(
        ancestors(world, entity)
            .map_while(|ancestor| Some(local_pose(ancestor, *world.get_component::<L>(ancestor)?))),
    );
    // From the root down, so that the products come in the same order as in `propagate`, and
    // the result has the same bits.
    let mut path = path.into_iter().rev();
    let root = path.next().map(L::Global::from)?;
    Some(path.fold(root, |parent, local| local.under(&parent)))
}

fn parent_local<L: LocalTransform>(world: &World, entity: Entity) -> Option<&L> {
    live_parent(world, entity).and_then(|parent| world.get_component::<L>(parent))
}
