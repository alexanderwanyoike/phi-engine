use std::collections::{BTreeMap, BTreeSet};

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    ancestors, Body, CharacterBody, Collider3D, CollisionLayerNames, GlobalTransform3D,
};
use rapier3d::{
    dynamics::RigidBodyHandle, geometry::ColliderHandle, math::Pose, pipeline::PhysicsWorld,
};

use crate::{body_3d::BodyInput, collider_3d::collider, rapier_math};

pub(crate) struct ColliderPart<'a> {
    entity: Entity,
    data: &'a Collider3D,
    relative: Transform3D,
}

impl ColliderPart<'_> {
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
    for (entity, input) in inputs.values() {
        let Some(data) = input.collider else { continue };
        let owner = if explicit_body(world, *entity) {
            None
        } else {
            ancestors(world, *entity).find_map(|ancestor| {
                inputs.get(&ancestor.index).filter(|(candidate, _)| {
                    *candidate == ancestor && explicit_body(world, ancestor)
                })
            })
        };
        let (owner, relative) = match owner {
            Some((owner, body)) => {
                joined.insert(entity.index);
                (
                    *owner,
                    relative_transform(world, *entity, *owner, input, body),
                )
            }
            None => (
                *entity,
                Transform3D::default().with_scale(input.world_transform.scale),
            ),
        };
        parts.entry(owner.index).or_default().push(ColliderPart {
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

fn relative_transform(
    world: &World,
    entity: Entity,
    owner: Entity,
    child: &BodyInput<'_>,
    body: &BodyInput<'_>,
) -> Transform3D {
    if body.is_transform_root() {
        if let Some(relative) = root_body_relative(world, entity, owner, body.world_transform.scale)
        {
            return relative;
        }
    }
    let inverse = body.world_transform.rotation.inverse();
    Transform3D {
        position: inverse * (child.world_transform.position - body.world_transform.position),
        rotation: (inverse * child.world_transform.rotation).normalize(),
        scale: child.world_transform.scale,
    }
}

/// Compose the local path before world rotation or translation. Thus a moving root does not
/// change the bits of its unchanged parts. The root scale still affects all offsets and shapes.
fn root_body_relative(
    world: &World,
    entity: Entity,
    owner: Entity,
    owner_scale: Vec3,
) -> Option<Transform3D> {
    let mut path = vec![world
        .get_component::<Transform3D>(entity)
        .copied()
        .unwrap_or_default()];
    for ancestor in ancestors(world, entity) {
        if ancestor == owner {
            let (affine, rotation) = path.into_iter().rev().fold(
                (
                    GlobalTransform3D::from(Transform3D::default().with_scale(owner_scale)).0,
                    Quat::IDENTITY,
                ),
                |(affine, rotation), local| {
                    (
                        affine * GlobalTransform3D::from(local).0,
                        rotation * local.rotation,
                    )
                },
            );
            let mut scale = Vec3::new(
                affine.matrix3.x_axis.length(),
                affine.matrix3.y_axis.length(),
                affine.matrix3.z_axis.length(),
            );
            if affine.matrix3.determinant() < 0.0 {
                scale.x = -scale.x;
            }
            return Some(Transform3D {
                position: affine.translation.into(),
                rotation: rotation.normalize(),
                scale,
            });
        }
        path.push(*world.get_component::<Transform3D>(ancestor)?);
    }
    None
}

struct BoundCollider {
    entity: Entity,
    handle: ColliderHandle,
    data: Collider3D,
    relative: Transform3D,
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
    ) {
        let was_empty = self.0.is_empty();
        self.0.retain(|_, bound| {
            let keep = parts.iter().any(|part| part.entity == bound.entity);
            if !keep {
                rapier.remove_collider(bound.handle);
            }
            keep
        });
        for part in parts {
            if let Some(bound) = self.0.get_mut(&part.entity.index) {
                if &bound.data == part.data && bound.relative.scale == part.relative.scale {
                    if bound.relative != part.relative {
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
            let builder =
                collider(part.entity, part.data, part.relative.scale, layers).position(part.pose());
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
    }

    pub fn handle(&self, entity: Entity) -> Option<ColliderHandle> {
        self.0
            .get(&entity.index)
            .filter(|bound| bound.entity == entity)
            .map(|bound| bound.handle)
    }
}
