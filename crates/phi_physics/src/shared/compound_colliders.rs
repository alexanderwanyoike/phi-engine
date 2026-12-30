use std::collections::{BTreeMap, BTreeSet, HashSet};

use phi_core::{Entity, World};
use phi_scene::{ancestors, physics_dimension, Body, CharacterBody, CollisionLayerNames};

use super::body::BodyInput;
use super::collider::collider;
use super::dim::rapier::dynamics::RigidBodyHandle;
use super::dim::rapier::geometry::{ColliderBuilder, ColliderHandle};
use super::dim::rapier::math::Pose;
use super::dim::{
    body_stretch, own_transform, rapier_math, relative_transform, rotate, same_shape, Collider,
    RapierWorld, Transform, Vect,
};
use super::joined_dimension::{other_dimension, BlockedJoin};

pub(crate) struct ColliderPart<'a> {
    entity: Entity,
    data: &'a Collider,
    mass: Option<f32>,
    relative: Transform,
}

impl ColliderPart<'_> {
    pub(crate) fn builder(&self, layers: &CollisionLayerNames) -> Option<ColliderBuilder> {
        let builder = collider(
            self.entity,
            self.data,
            self.mass,
            self.relative.scale,
            layers,
        )?;
        Some(builder.position(collider_pose(self.relative, self.data)))
    }
}

/// The pose of a collider with the transform `relative` of its entity. The offset has its scale.
pub(crate) fn collider_pose(mut relative: Transform, data: &Collider) -> Pose {
    relative.position += rotate(relative.rotation, data.offset * relative.scale);
    rapier_math::pose(relative)
}

/// Bodyless colliders use the first rigid body on their ancestor path, as in bevy_rapier
/// (Apache 2.0). A collider on an explicit body always belongs to that body. The second value
/// holds the colliders whose nearest body is in the other physics world.
pub(crate) fn collect_parts<'a>(
    world: &World,
    inputs: &mut BTreeMap<u32, (Entity, BodyInput<'a>)>,
) -> (BTreeMap<u32, Vec<ColliderPart<'a>>>, Vec<BlockedJoin>) {
    let mut parts = BTreeMap::<_, Vec<_>>::new();
    let mut blocked = Vec::new();
    let mut joined = BTreeSet::new();
    let mut stretches = BTreeMap::new();
    for (entity, input) in inputs.values() {
        let Some(data) = input.collider else { continue };
        let owner = if explicit_body(world, *entity) {
            None
        } else {
            let mut bodies = ancestors(world, *entity)
                .take_while(|&ancestor| world.get_component::<Transform>(ancestor).is_some())
                .filter(|&ancestor| explicit_body(world, ancestor))
                .peekable();
            let nearest = bodies.peek().copied();
            let owner = bodies.find(|&ancestor| {
                inputs
                    .get(&ancestor.index)
                    .is_some_and(|(candidate, _)| *candidate == ancestor)
            });
            if let Some(nearest) = nearest.filter(|&nearest| {
                owner != Some(nearest)
                    && physics_dimension(world, nearest) == Some(other_dimension())
            }) {
                blocked.push(BlockedJoin {
                    collider: *entity,
                    body: nearest,
                });
            }
            owner
        };
        let body = owner.unwrap_or(*entity);
        let stretch = *stretches
            .entry(body.index)
            .or_insert_with(|| body_stretch(world, body));
        let relative = if owner.is_some() {
            joined.insert(entity.index);
            relative_transform(world, *entity, body, stretch)
        } else {
            own_transform(stretch)
        };
        parts.entry(body.index).or_default().push(ColliderPart {
            entity: *entity,
            data,
            mass: input.mass,
            relative,
        });
    }
    inputs.retain(|index, _| !joined.contains(index));
    (parts, blocked)
}

pub(crate) fn explicit_body(world: &World, entity: Entity) -> bool {
    world.get_component::<Body>(entity).is_some()
        || world.get_component::<CharacterBody>(entity).is_some()
}

struct BoundCollider {
    entity: Entity,
    handle: ColliderHandle,
    data: Collider,
    /// The scale that made the collider. Small changes that keep the collider cannot add up.
    made_scale: Vect,
    relative: Transform,
}

#[derive(Default)]
pub(crate) struct ColliderBindings {
    bound: BTreeMap<u32, BoundCollider>,
    /// The parts without a shape in the last sync, so that each logs once.
    absent: HashSet<Entity>,
}

impl ColliderBindings {
    pub fn sync(
        &mut self,
        rapier: &mut RapierWorld,
        body: RigidBodyHandle,
        layers: &CollisionLayerNames,
        parts: &[ColliderPart<'_>],
    ) -> bool {
        let mut changed = false;
        let was_empty = self.bound.is_empty();
        self.bound.retain(|_, bound| {
            let keep = parts.iter().any(|part| part.entity == bound.entity);
            if !keep {
                changed = true;
                rapier.remove_collider(bound.handle);
            }
            keep
        });
        self.absent
            .retain(|entity| parts.iter().any(|part| part.entity == *entity));
        for part in parts {
            if let Some(bound) = self.bound.get_mut(&part.entity.index) {
                if &bound.data == part.data
                    && same_shape(&part.data.shape, bound.made_scale, part.relative.scale)
                {
                    if bound.relative != part.relative {
                        changed = true;
                        let local = collider_pose(part.relative, part.data);
                        let world = *rapier.bodies[body].position() * local;
                        let collider = &mut rapier.colliders[bound.handle];
                        collider.set_position_wrt_parent(local);
                        // The query BVH can be rebuilt before Rapier processes its change flags.
                        collider.set_position(world);
                        bound.relative = part.relative;
                    }
                    continue;
                }
                changed = true;
                rapier.remove_collider(bound.handle);
                self.bound.remove(&part.entity.index);
            }
            let Some(builder) = part.builder(layers) else {
                if self.absent.insert(part.entity) {
                    tracing::warn!(
                        entity = ?part.entity,
                        "A collider does not exist, because physics cannot make its shape"
                    );
                }
                continue;
            };
            self.absent.remove(&part.entity);
            changed = true;
            let handle = rapier.insert_collider(builder, Some(body));
            self.bound.insert(
                part.entity.index,
                BoundCollider {
                    entity: part.entity,
                    handle,
                    data: part.data.clone(),
                    made_scale: part.relative.scale,
                    relative: part.relative,
                },
            );
        }
        if was_empty != self.bound.is_empty() {
            rapier.bodies[body]
                .set_additional_mass(if self.bound.is_empty() { 1.0 } else { 0.0 }, true);
        }
        changed
    }

    pub fn handle(&self, entity: Entity) -> Option<ColliderHandle> {
        self.bound
            .get(&entity.index)
            .filter(|bound| bound.entity == entity)
            .map(|bound| bound.handle)
    }
}
