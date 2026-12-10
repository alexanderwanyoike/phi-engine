use std::collections::{BTreeMap, BTreeSet};

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    ancestors, Body, CharacterBody, Collider3D, CollisionLayerNames, GlobalTransform3D,
};
use rapier3d::{
    dynamics::RigidBodyHandle,
    geometry::{ColliderBuilder, ColliderHandle},
    math::Pose,
    pipeline::PhysicsWorld,
};

use crate::{
    body_3d::BodyInput, collider_3d::collider, parent_space_3d::signed_scale, rapier_math,
};

pub(crate) struct ColliderPart<'a> {
    pub(crate) entity: Entity,
    pub(crate) data: &'a Collider3D,
    pub(crate) relative: Transform3D,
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
///
/// Only allocates an entry in the returned map for compound bodies (bodies that received at
/// least one child collider). Non-compound bodies use their own collider directly without
/// allocating a `Vec`.
pub(crate) fn collect_compound_parts<'a>(
    world: &World,
    inputs: &mut BTreeMap<u32, (Entity, BodyInput<'a>)>,
) -> BTreeMap<u32, Vec<ColliderPart<'a>>> {
    let mut parts = BTreeMap::<u32, Vec<ColliderPart<'a>>>::new();
    let mut joined = BTreeSet::new();
    let mut stretches = BTreeMap::new();
    for (entity, input) in inputs.values() {
        let Some(data) = input.collider else { continue };
        // Only entities with a parent transform chain can attach to an explicit ancestor body.
        if input.parent.is_none() || explicit_body(world, *entity) {
            continue;
        }
        let owner = ancestors(world, *entity)
            .take_while(|&ancestor| world.get_component::<Transform3D>(ancestor).is_some())
            .find(|&ancestor| {
                inputs.get(&ancestor.index).is_some_and(|(candidate, _)| {
                    *candidate == ancestor && explicit_body(world, ancestor)
                })
            });
        let Some(owner) = owner else { continue };
        joined.insert(entity.index);
        let stretch = *stretches
            .entry(owner.index)
            .or_insert_with(|| body_stretch(world, owner));
        let relative = relative_transform(world, *entity, owner, stretch);
        let entry = parts.entry(owner.index).or_insert_with(|| {
            let mut list = Vec::with_capacity(2);
            if let Some((owner_entity, owner_input)) = inputs.get(&owner.index) {
                if let Some(owner_collider) = owner_input.collider {
                    list.push(ColliderPart {
                        entity: *owner_entity,
                        data: owner_collider,
                        relative: Transform3D::default()
                            .with_scale(owner_input.world_transform.scale),
                    });
                }
            }
            list
        });
        entry.push(ColliderPart {
            entity: *entity,
            data,
            relative,
        });
    }
    if !joined.is_empty() {
        inputs.retain(|index, _| !joined.contains(index));
    }
    parts
}

fn explicit_body(world: &World, entity: Entity) -> bool {
    world.get_component::<Body>(entity).is_some()
        || world.get_component::<CharacterBody>(entity).is_some()
}

/// Express a body's affine stretch in the body's unscaled rotation frame. The root rotation
/// and every translation cancel. For a local rotation R and scale S, the stretch advances as
/// R^-1 D R S. Uniform D commutes with R, so rigid movement cannot change its bits.
fn body_stretch(world: &World, owner: Entity) -> GlobalTransform3D {
    let mut path: Vec<_> = std::iter::once(owner)
        .chain(ancestors(world, owner))
        .map_while(|entity| world.get_component::<Transform3D>(entity).copied())
        .collect();
    let root = path.pop().expect("a compound owner has a 3D transform");
    let mut stretch = scale_transform(root.scale);
    let mut uniform = uniform_scale(root.scale);
    for local in path.into_iter().rev() {
        if let Some(factor) = uniform {
            let scale = local.scale * factor;
            stretch = scale_transform(scale);
            uniform = uniform_scale(scale);
        } else {
            let rotation =
                GlobalTransform3D::from(Transform3D::default().with_rotation(local.rotation));
            let inverse = GlobalTransform3D::from(
                Transform3D::default().with_rotation(local.rotation.inverse()),
            );
            stretch = GlobalTransform3D(
                inverse.0 * stretch.0 * rotation.0 * scale_transform(local.scale).0,
            );
        }
    }
    stretch
}

fn uniform_scale(scale: Vec3) -> Option<f32> {
    (scale.x == scale.y && scale.y == scale.z).then_some(scale.x)
}

fn scale_transform(scale: Vec3) -> GlobalTransform3D {
    GlobalTransform3D::from(Transform3D::default().with_scale(scale))
}

fn relative_transform(
    world: &World,
    entity: Entity,
    owner: Entity,
    stretch: GlobalTransform3D,
) -> Transform3D {
    let mut path = vec![world
        .get_component::<Transform3D>(entity)
        .copied()
        .unwrap_or_default()];
    path.extend(
        ancestors(world, entity)
            .take_while(|&ancestor| ancestor != owner)
            .map(|ancestor| {
                *world
                    .get_component::<Transform3D>(ancestor)
                    .expect("the collider and owner share the 3D transform chain")
            }),
    );
    let (affine, rotation) =
        path.into_iter()
            .rev()
            .fold((stretch.0, Quat::IDENTITY), |(affine, rotation), local| {
                (
                    affine * GlobalTransform3D::from(local).0,
                    rotation * local.rotation,
                )
            });
    Transform3D {
        position: affine.translation.into(),
        rotation: rotation.normalize(),
        scale: signed_scale(GlobalTransform3D(affine)),
    }
}

struct BoundCollider {
    entity: Entity,
    handle: ColliderHandle,
    data: Collider3D,
    relative: Transform3D,
}

#[derive(Default)]
pub(crate) struct ColliderBindings(Vec<BoundCollider>);

impl ColliderBindings {
    pub fn sync(
        &mut self,
        rapier: &mut PhysicsWorld,
        body: RigidBodyHandle,
        layers: &CollisionLayerNames,
        parts: &[ColliderPart<'_>],
    ) -> bool {
        let was_empty = self.0.is_empty();
        let mut changed = false;
        // Fast path for the common single-collider body when the entity matches.
        if self.0.len() == 1 && parts.len() == 1 && self.0[0].entity == parts[0].entity {
            let bound = &mut self.0[0];
            let part = &parts[0];
            if &bound.data == part.data && bound.relative.scale == part.relative.scale {
                if bound.relative != part.relative {
                    let local = part.pose();
                    let world = *rapier.bodies[body].position() * local;
                    let collider = &mut rapier.colliders[bound.handle];
                    collider.set_position_wrt_parent(local);
                    collider.set_position(world);
                    bound.relative = part.relative;
                    changed = true;
                }
                return changed;
            }
            rapier.remove_collider(bound.handle);
            let builder = part.builder(layers);
            let handle = rapier.insert_collider(builder, Some(body));
            bound.handle = handle;
            bound.data = part.data.clone();
            bound.relative = part.relative;
            return true;
        }

        self.0.retain(|bound| {
            let keep = parts.iter().any(|part| part.entity == bound.entity);
            if !keep {
                rapier.remove_collider(bound.handle);
                changed = true;
            }
            keep
        });
        for part in parts {
            if let Some(pos) = self.0.iter().position(|b| b.entity == part.entity) {
                let bound = &mut self.0[pos];
                if &bound.data == part.data && bound.relative.scale == part.relative.scale {
                    if bound.relative != part.relative {
                        let local = part.pose();
                        let world = *rapier.bodies[body].position() * local;
                        let collider = &mut rapier.colliders[bound.handle];
                        collider.set_position_wrt_parent(local);
                        // The query BVH can be rebuilt before Rapier processes its change flags.
                        collider.set_position(world);
                        bound.relative = part.relative;
                        changed = true;
                    }
                    continue;
                }
                rapier.remove_collider(bound.handle);
                self.0.swap_remove(pos);
            }
            let builder = part.builder(layers);
            let handle = rapier.insert_collider(builder, Some(body));
            self.0.push(BoundCollider {
                entity: part.entity,
                handle,
                data: part.data.clone(),
                relative: part.relative,
            });
            changed = true;
        }
        if was_empty != self.0.is_empty() {
            rapier.bodies[body]
                .set_additional_mass(if self.0.is_empty() { 1.0 } else { 0.0 }, true);
            changed = true;
        }
        changed
    }

    pub fn handle(&self, entity: Entity) -> Option<ColliderHandle> {
        self.0
            .iter()
            .find(|bound| bound.entity == entity)
            .map(|bound| bound.handle)
    }

    pub fn matches_single(&self, entity: Entity, data: &Collider3D, scale: Vec3) -> bool {
        self.0.len() == 1
            && self.0[0].entity == entity
            && self.0[0].data == *data
            && self.0[0].relative == Transform3D::default().with_scale(scale)
    }
}
