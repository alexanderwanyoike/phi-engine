use std::collections::{BTreeMap, BTreeSet};

use phi_core::{Entity, World};
use phi_scene::{ancestors, Body, CharacterBody, CollisionLayerNames};

use crate::dim::rapier::{
    dynamics::RigidBodyHandle,
    geometry::{ColliderBuilder, ColliderHandle},
    math::Pose,
    pipeline::PhysicsWorld,
};
use crate::dim::{Collider, Transform};
use crate::{
    body_3d::BodyInput,
    collider_3d::collider,
    dim::{
        compound_transforms::{body_stretch, own_transform, relative_transform},
        rapier_math,
    },
};

pub(crate) struct ColliderPart<'a> {
    entity: Entity,
    data: &'a Collider,
    relative: Transform,
}

impl ColliderPart<'_> {
    pub(crate) fn builder(&self, layers: &CollisionLayerNames) -> ColliderBuilder {
        collider(self.entity, self.data, self.relative.scale, layers).position(self.pose())
    }

    fn pose(&self) -> Pose {
        let mut local = self.relative;
        local.position += local.rotation * (self.data.offset * local.scale);
        rapier_math::pose(local)
    }
}

/// Bodyless colliders use the first rigid body on their ancestor path, as in bevy_rapier
/// (Apache 2.0). A collider on an explicit body always belongs to that body.
pub(crate) fn collect_parts<'a>(
    world: &World,
    inputs: &mut BTreeMap<u32, (Entity, BodyInput<'a>)>,
) -> BTreeMap<u32, Vec<ColliderPart<'a>>> {
    let mut parts = BTreeMap::<_, Vec<_>>::new();
    let mut joined = BTreeSet::new();
    let mut stretches = BTreeMap::new();
    for (entity, input) in inputs.values() {
        let Some(data) = input.collider else { continue };
        let owner = if explicit_body(world, *entity) {
            None
        } else {
            ancestors(world, *entity)
                .take_while(|&ancestor| world.get_component::<Transform>(ancestor).is_some())
                .find(|&ancestor| {
                    inputs.get(&ancestor.index).is_some_and(|(candidate, _)| {
                        *candidate == ancestor && explicit_body(world, ancestor)
                    })
                })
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
            relative,
        });
    }
    inputs.retain(|index, _| !joined.contains(index));
    parts
}

fn explicit_body(world: &World, entity: Entity) -> bool {
    world.get_component::<Body>(entity).is_some()
        || world.get_component::<CharacterBody>(entity).is_some()
}

struct BoundCollider {
    entity: Entity,
    handle: ColliderHandle,
    data: Collider,
    relative: Transform,
}

#[derive(Default)]
pub(crate) struct ColliderBindings(BTreeMap<u32, BoundCollider>);

impl ColliderBindings {
    pub fn sync(
        &mut self,
        rapier: &mut PhysicsWorld,
        body: RigidBodyHandle,
        layers: &CollisionLayerNames,
        parts: &[ColliderPart<'_>],
    ) -> bool {
        let mut changed = false;
        let was_empty = self.0.is_empty();
        self.0.retain(|_, bound| {
            let keep = parts.iter().any(|part| part.entity == bound.entity);
            if !keep {
                changed = true;
                rapier.remove_collider(bound.handle);
            }
            keep
        });
        for part in parts {
            if let Some(bound) = self.0.get_mut(&part.entity.index) {
                if &bound.data == part.data && bound.relative.scale == part.relative.scale {
                    if bound.relative != part.relative {
                        changed = true;
                        let local = part.pose();
                        let world = *rapier.bodies[body].position() * local;
                        let collider = &mut rapier.colliders[bound.handle];
                        collider.set_position_wrt_parent(local);
                        // The query BVH can be rebuilt before Rapier processes its change flags.
                        collider.set_position(world);
                        bound.relative = part.relative;
                    }
                    continue;
                }
                rapier.remove_collider(bound.handle);
            }
            changed = true;
            let builder = part.builder(layers);
            let handle = rapier.insert_collider(builder, Some(body));
            self.0.insert(
                part.entity.index,
                BoundCollider {
                    entity: part.entity,
                    handle,
                    data: part.data.clone(),
                    relative: part.relative,
                },
            );
        }
        if was_empty != self.0.is_empty() {
            rapier.bodies[body]
                .set_additional_mass(if self.0.is_empty() { 1.0 } else { 0.0 }, true);
        }
        changed
    }

    pub fn handle(&self, entity: Entity) -> Option<ColliderHandle> {
        self.0
            .get(&entity.index)
            .filter(|bound| bound.entity == entity)
            .map(|bound| bound.handle)
    }
}
