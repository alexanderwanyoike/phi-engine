use phi_core::{Entity, Mat4, Vec3, World};
use phi_scene::{ancestors, rest_transform, Collider3D, HangingPart, Joint, RigPart};

/// A chain hangs if the line from its joint to its centre of mass points more than 30 degrees
/// below the level.
const HANGING_Y: f32 = -0.5;

/// Marks each part of `model` whose chain hangs in the rest pose of the model. The weight turn of
/// a drive holds a chain in its clip pose, and a swinging leg in its clip pose moves the weight of
/// the body further than a sagging leg, so the hips and the spine lean more. A rule from the rest
/// pose needs no bone names and never makes a target jump.
pub(crate) fn mark_hanging_parts(world: &mut World, model: Entity) {
    let parts: Vec<(Entity, f32, Mat4, Vec3)> = world
        .query::<RigPart>()
        .into_iter()
        .filter(|(_, part)| part.model == model)
        .filter_map(|(entity, part)| {
            let pose = model_space(world, entity, model)?;
            let offset = world.get_component::<Collider3D>(entity)?.offset;
            Some((entity, part.mass, pose, pose.transform_point3(offset)))
        })
        .collect();
    let hanging: Vec<Entity> = parts
        .iter()
        .filter(|(part, _, pose, _)| {
            let Some(joint) = world.get_component::<Joint>(*part) else {
                return false;
            };
            let chain = parts.iter().filter(|(other, ..)| {
                other == part || ancestors(world, *other).any(|a| a == *part)
            });
            let (mass, weighted) = chain.fold((0.0, Vec3::ZERO), |(mass, weighted), other| {
                (mass + other.1, weighted + other.3 * other.1)
            });
            let direction =
                (weighted / mass - pose.transform_point3(joint.anchor)).normalize_or_zero();
            direction.y < HANGING_Y
        })
        .map(|(part, ..)| *part)
        .collect();
    for part in hanging {
        world.insert_component(part, HangingPart);
    }
}

/// The rest pose of `entity` in the space of `model`.
fn model_space(world: &World, entity: Entity, model: Entity) -> Option<Mat4> {
    let mut matrix = Mat4::IDENTITY;
    for node in std::iter::once(entity).chain(ancestors(world, entity)) {
        if node == model {
            return Some(matrix);
        }
        let rest = rest_transform(world, node)?;
        matrix = Mat4::from_scale_rotation_translation(rest.scale, rest.rotation, rest.position)
            * matrix;
    }
    None
}
