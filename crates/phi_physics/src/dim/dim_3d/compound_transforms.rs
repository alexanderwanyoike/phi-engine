use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{ancestors, mirrored_rotation, GlobalTransform3D};

use super::parent_space::{scale_signs, signed_scale};

/// The affine stretch of a body in the frame of its rotation, and the signs of its axes.
#[derive(Clone, Copy)]
pub(crate) struct BodyStretch {
    affine: GlobalTransform3D,
    signs: Vec3,
}

impl BodyStretch {
    /// A point of the entity in the space of its body.
    pub(crate) fn point(self, point: Vec3) -> Vec3 {
        self.affine.0.transform_point3(point)
    }

    /// A direction of the entity in the space of its body, with the length after the stretch.
    pub(crate) fn direction(self, direction: Vec3) -> Vec3 {
        self.affine.0.transform_vector3(direction)
    }

    pub(crate) fn signs(self) -> Vec3 {
        self.signs
    }
}

/// Express a body's affine stretch in the body's unscaled rotation frame. The root rotation
/// and every translation cancel. For a local rotation R and scale S, the stretch advances as
/// M R^-1 M D R S, where M is the mirror matrix of the signs. If D stretches each axis by the
/// same length, then D is M times this length and the product is D S. So rigid movement cannot
/// change its bits.
pub(crate) fn body_stretch(world: &World, body: Entity) -> BodyStretch {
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

/// The transform of the collider of the body itself. It has only the scale, because the body
/// has the position and the rotation.
pub(crate) fn own_transform(stretch: BodyStretch) -> Transform3D {
    Transform3D::default().with_scale(signed_scale(stretch.affine, stretch.signs))
}

pub(crate) fn relative_transform(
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
    chain_end(stretch.affine, stretch.signs, path.into_iter().rev())
}

/// The world transform of the end of `path`, root first, as the physics world reads it for a
/// collider on its own body.
pub(crate) fn chain_transform(path: impl IntoIterator<Item = Transform3D>) -> Transform3D {
    chain_end(
        GlobalTransform3D::from(Transform3D::default()),
        Vec3::ONE,
        path,
    )
}

/// The transform of the end of `path`, root first, in a space with the affine `start` and the
/// mirror `signs`.
fn chain_end(
    start: GlobalTransform3D,
    signs: Vec3,
    path: impl IntoIterator<Item = Transform3D>,
) -> Transform3D {
    let (affine, rotation, signs) = path.into_iter().fold(
        (start.0, Quat::IDENTITY, signs),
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
