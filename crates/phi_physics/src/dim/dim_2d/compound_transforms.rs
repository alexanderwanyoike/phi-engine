use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{ancestors, GlobalTransform2D};

use super::parent_space::{mirrored_angle, scale_signs, signed_scale};

/// The affine stretch of a body in the frame of its rotation, and the signs of its axes.
#[derive(Clone, Copy)]
pub(crate) struct BodyStretch {
    global: GlobalTransform2D,
    signs: Vec2,
}

/// Express a body's affine stretch in the body's unscaled rotation frame. The root rotation
/// and every translation cancel. For a local rotation R and scale S, the stretch advances as
/// R^-1 M R S. If M stretches both axes by the same length and with the same sign, then R^-1 M R is
/// M. So rigid movement cannot change its bits. With different signs M is a mirror, and it changes
/// with R.
pub(crate) fn body_stretch(world: &World, body: Entity) -> BodyStretch {
    let transform = |entity| world.get_component::<Transform2D>(entity).copied();
    let mut path = vec![transform(body).unwrap_or_default()];
    path.extend(ancestors(world, body).map_while(transform));
    let root = path.pop().expect("the path has the body");
    let mut stretch = scale_transform(root.scale);
    let mut uniform = equal_scale(root.scale);
    let mut signs = scale_signs(root.scale);
    for local in path.into_iter().rev() {
        if let Some(factors) = uniform {
            let scale = local.scale * factors;
            stretch = scale_transform(scale);
            uniform = equal_scale(scale);
        } else {
            let turn =
                |angle| GlobalTransform2D::from(Transform2D::default().with_rotation(angle)).affine;
            stretch.affine = turn(mirrored_angle(signs, -local.rotation))
                * stretch.affine
                * turn(local.rotation)
                * scale_transform(local.scale).affine;
        }
        signs *= scale_signs(local.scale);
    }
    BodyStretch {
        global: stretch,
        signs,
    }
}

/// The scale, if it stretches both axes by the same length and with the same sign. A scale that
/// comes from a matrix, for example after a change of the parent, has rounding errors, so a small
/// difference is no stretch.
fn equal_scale(scale: Vec2) -> Option<Vec2> {
    const ROUNDING: f32 = 1e-5;
    let longest = scale.abs().max_element();
    ((scale.x - scale.y).abs() <= ROUNDING * longest).then_some(scale)
}

fn scale_transform(scale: Vec2) -> GlobalTransform2D {
    GlobalTransform2D::from(Transform2D::default().with_scale(scale.x, scale.y))
}

/// The transform of the collider of the body itself. It has only the scale, because the body
/// has the position and the rotation.
pub(crate) fn own_transform(stretch: BodyStretch) -> Transform2D {
    Transform2D {
        scale: signed_scale(stretch.global, stretch.signs),
        ..Default::default()
    }
}

pub(crate) fn relative_transform(
    world: &World,
    entity: Entity,
    owner: Entity,
    stretch: BodyStretch,
) -> Transform2D {
    let mut path = vec![world
        .get_component::<Transform2D>(entity)
        .copied()
        .unwrap_or_default()];
    path.extend(
        ancestors(world, entity)
            .take_while(|&ancestor| ancestor != owner)
            .map(|ancestor| {
                *world
                    .get_component::<Transform2D>(ancestor)
                    .expect("the collider and owner share the 2D transform chain")
            }),
    );
    let BodyStretch {
        mut global,
        mut signs,
    } = stretch;
    let mut rotation = 0.0;
    for local in path.into_iter().rev() {
        global.affine *= GlobalTransform2D::from(local).affine;
        rotation += mirrored_angle(signs, local.rotation);
        signs *= scale_signs(local.scale);
    }
    Transform2D {
        position: global.affine.translation,
        rotation,
        scale: signed_scale(global, signs),
        ..Default::default()
    }
}
