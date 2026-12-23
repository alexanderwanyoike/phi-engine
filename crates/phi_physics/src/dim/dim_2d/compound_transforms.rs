use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{ancestors, GlobalTransform2D};

/// Express a body's affine stretch in the body's unscaled rotation frame. The root rotation
/// and every translation cancel. For a local rotation R and scale S, the stretch advances as
/// R^-1 M R S. If M stretches both axes by the same length and with the same sign, then R^-1 M R is
/// M. So rigid movement cannot change its bits. With different signs M is a mirror, and it changes
/// with R.
pub(crate) fn body_stretch(world: &World, body: Entity) -> GlobalTransform2D {
    let transform = |entity| world.get_component::<Transform2D>(entity).copied();
    let mut path = vec![transform(body).unwrap_or_default()];
    path.extend(ancestors(world, body).map_while(transform));
    let root = path.pop().expect("the path has the body");
    let mut stretch = scale_transform(root.scale);
    let mut uniform = equal_scale(root.scale);
    for local in path.into_iter().rev() {
        if let Some(factors) = uniform {
            let scale = local.scale * factors;
            stretch = scale_transform(scale);
            uniform = equal_scale(scale);
        } else {
            let turn =
                |angle| GlobalTransform2D::from(Transform2D::default().with_rotation(angle)).affine;
            stretch.affine = turn(-local.rotation)
                * stretch.affine
                * turn(local.rotation)
                * scale_transform(local.scale).affine;
        }
    }
    stretch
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

fn axis_lengths(global: GlobalTransform2D) -> Vec2 {
    let matrix = global.affine.matrix2;
    Vec2::new(matrix.x_axis.length(), matrix.y_axis.length())
}

/// The transform of the collider of the body itself. It has only the scale, because the body
/// has the position and the rotation.
pub(crate) fn own_transform(stretch: GlobalTransform2D) -> Transform2D {
    Transform2D {
        scale: axis_lengths(stretch),
        ..Default::default()
    }
}

pub(crate) fn relative_transform(
    world: &World,
    entity: Entity,
    owner: Entity,
    stretch: GlobalTransform2D,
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
    let mut global = stretch;
    let mut rotation = 0.0;
    for local in path.into_iter().rev() {
        global.affine *= GlobalTransform2D::from(local).affine;
        rotation += local.rotation;
    }
    Transform2D {
        position: global.affine.translation,
        rotation,
        scale: axis_lengths(global),
        ..Default::default()
    }
}
