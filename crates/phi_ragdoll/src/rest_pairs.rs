use phi_core::{Entity, Transform3D, World};
use phi_physics::colliders_overlap_3d;
use phi_scene::{ancestors, rest_transform, Collider3D, CollisionExceptions, NewRig, RigPart};

use crate::hanging_parts::mark_hanging_parts;

/// Gives each new rig a `CollisionExceptions` for its parts that overlap in the rest pose of the
/// model, and its `HangingPart` marks, before the first physics step of the rig. The rule is the one of
/// `RagdollSettings::DisableParentChildCollisions` of Jolt Physics (MIT), with the rest pose of the
/// model in place of the joint matrices.
pub(crate) fn except_rest_pairs(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<NewRig>()
        .into_iter()
        .map(|(model, _)| model)
        .collect();
    for model in models {
        world.remove_component::<NewRig>(model);
        mark_hanging_parts(world, model);
        let parts: Vec<(Entity, Collider3D, Vec<Transform3D>)> = world
            .query::<RigPart>()
            .into_iter()
            .filter(|(_, part)| part.model == model)
            .filter_map(|(entity, _)| {
                let collider = world.get_component::<Collider3D>(entity)?.clone();
                Some((entity, collider, rest_chain(world, entity, model)))
            })
            .collect();
        for (index, (first, collider, chain)) in parts.iter().enumerate() {
            let others = parts[index + 1..].iter().filter(|(_, other, other_chain)| {
                colliders_overlap_3d((collider, chain), (other, other_chain))
            });
            let others: Vec<Entity> = others.map(|(other, _, _)| *other).collect();
            if !others.is_empty() {
                world.insert_component(*first, CollisionExceptions(others));
            }
        }
    }
}

/// The local transforms from the root of the world to the part, root first. A clip can move the
/// bones before the first step of the rig, so each node of the model below its root has the rest
/// pose of the model file.
fn rest_chain(world: &World, part: Entity, model: Entity) -> Vec<Transform3D> {
    let mut chain = Vec::new();
    let mut below_model = true;
    for entity in std::iter::once(part).chain(ancestors(world, part)) {
        below_model &= entity != model;
        let transform = if below_model {
            rest_transform(world, entity)
        } else {
            world.get_component::<Transform3D>(entity).copied()
        };
        let Some(transform) = transform else {
            break;
        };
        chain.push(transform);
    }
    chain.reverse();
    chain
}
