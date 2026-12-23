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
    body_3d::BodyInput,
    collider_3d::collider,
    dim_3d::{
        parent_space::{mirrored_rotation, scale_signs, signed_scale},
        rapier_math,
    },
};

pub(crate) struct ColliderPart<'a> {
    entity: Entity,
    data: &'a Collider3D,
    relative: Transform3D,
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
                .take_while(|&ancestor| world.get_component::<Transform3D>(ancestor).is_some())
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
            Transform3D::default().with_scale(signed_scale(stretch.affine, stretch.signs))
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

/// The affine stretch of a body in the frame of its rotation, and the signs of its axes.
#[derive(Clone, Copy)]
struct BodyStretch {
    affine: GlobalTransform3D,
    signs: Vec3,
}

/// Express a body's affine stretch in the body's unscaled rotation frame. The root rotation
/// and every translation cancel. For a local rotation R and scale S, the stretch advances as
/// M R^-1 M D R S, where M is the mirror matrix of the signs. If D stretches each axis by the
/// same length, then D is M times this length and the product is D S. So rigid movement cannot
/// change its bits.
fn body_stretch(world: &World, body: Entity) -> BodyStretch {
    let transform = |entity| world.get_component::<Transform3D>(entity).copied();
    let mut path = vec![transform(body).unwrap_or_default()];
    path.extend(ancestors(world, body).map_while(transform));
    let root = path.pop().expect("the path has the body");
    let mut stretch = scale_transform(root.scale);
    let mut uniform = equal_lengths(root.scale);
    let mut signs = scale_signs(root.scale);
    for local in path.into_iter().rev() {
        if let Some(factors) = uniform {
            let scale = local.scale * factors;
            stretch = scale_transform(scale);
            uniform = equal_lengths(scale);
        } else {
            let rotation =
                GlobalTransform3D::from(Transform3D::default().with_rotation(local.rotation));
            let inverse = mirrored_rotation(signs, local.rotation.inverse());
            let inverse = GlobalTransform3D::from(Transform3D::default().with_rotation(inverse));
            stretch = GlobalTransform3D(
                inverse.0 * stretch.0 * rotation.0 * scale_transform(local.scale).0,
            );
        }
        signs *= scale_signs(local.scale);
    }
    BodyStretch {
        affine: stretch,
        signs,
    }
}

/// The scale, if it stretches each axis by the same length. Its signs can be different. A scale
/// that comes from a matrix, for example of a model file or after a change of the parent, has
/// rounding errors, so a small difference is no stretch.
fn equal_lengths(scale: Vec3) -> Option<Vec3> {
    const ROUNDING: f32 = 1e-5;
    let lengths = scale.abs();
    let longest = lengths.max_element();
    (longest - lengths.min_element() <= ROUNDING * longest).then_some(scale)
}

fn scale_transform(scale: Vec3) -> GlobalTransform3D {
    GlobalTransform3D::from(Transform3D::default().with_scale(scale))
}

fn relative_transform(
    world: &World,
    entity: Entity,
    owner: Entity,
    stretch: BodyStretch,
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
    let (affine, rotation, signs) = path.into_iter().rev().fold(
        (stretch.affine.0, Quat::IDENTITY, stretch.signs),
        |(affine, rotation, signs), local| {
            (
                affine * GlobalTransform3D::from(local).0,
                rotation * mirrored_rotation(signs, local.rotation),
                signs * scale_signs(local.scale),
            )
        },
    );
    Transform3D {
        position: affine.translation.into(),
        rotation: rotation.normalize(),
        scale: signed_scale(GlobalTransform3D(affine), signs),
    }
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
