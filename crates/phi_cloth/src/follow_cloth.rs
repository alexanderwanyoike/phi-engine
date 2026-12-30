use glam::Affine3A;
use phi_core::{Entity, Quat, Transform3D, World};
use phi_scene::{
    ancestors, ClothBody, ClothBodyPiece, InterpolatedPose3D, PhysicsInterpolationEnabled,
    RigCloth, RigClothPiece,
};

use crate::cloth_rest::ClothRest;
use crate::free_bone_rest::FreeBoneRest;
use crate::grid_frame::grid_frame;
use crate::rest_shape::RestShape;

/// Puts each free bone at its particle after the physics step, turned with the frame of its
/// neighbours, and adds the pose to its history.
pub(crate) fn follow_cloth(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<ClothBody>()
        .into_iter()
        .map(|(model, _)| model)
        .collect();
    let blends = world
        .get_resource::<PhysicsInterpolationEnabled>()
        .is_none_or(|enabled| enabled.0);
    for model in models {
        // The pass takes the three components out for its run, as a clone of the bone names and
        // the particles in each step costs more.
        let cloth = world.remove_component::<RigCloth>(model);
        let rest = world.remove_component::<ClothRest>(model);
        let body = world.remove_component::<ClothBody>(model);
        if let (Some(cloth), Some(rest), Some(body)) = (&cloth, &rest, &body) {
            follow_model(world, cloth, rest, body, blends);
        }
        if let Some(cloth) = cloth {
            world.insert_component(model, cloth);
        }
        if let Some(rest) = rest {
            world.insert_component(model, rest);
        }
        if let Some(body) = body {
            world.insert_component(model, body);
        }
    }
}

fn follow_model(
    world: &mut World,
    cloth: &RigCloth,
    rest: &ClothRest,
    body: &ClothBody,
    blends: bool,
) {
    for entry in &body.pieces {
        let Some(index) = cloth
            .pieces
            .iter()
            .position(|piece| piece.file.name == entry.name)
        else {
            continue;
        };
        let (piece, shape) = (&cloth.pieces[index], &rest.shapes[index]);
        // A command in a trigger callback can change the piece after the step.
        let stepped = rest.builds[index].is_some_and(|built| built.build == entry.build)
            && entry.positions.len() == piece.bones.len();
        let Some(anchor) = entry.anchor_at_step_end.filter(|_| stepped) else {
            continue;
        };
        for free in &shape.free {
            let bone = piece.bones[free.index];
            let Some(&last) = world.get_component::<Transform3D>(bone) else {
                continue;
            };
            // A skipped bone stays at its last pose, so its blend stops there too.
            let mut history = InterpolatedPose3D::new(last);
            if let Some(pose) = free_pose(world, piece, shape, entry, anchor.0, free, last) {
                if let Some(&old) = world.get_component::<InterpolatedPose3D>(bone) {
                    history = old;
                }
                history.advance(pose, blends);
                world.insert_component(bone, pose);
            }
            world.insert_component(bone, history);
        }
    }
}

/// The new local pose of a free bone, with `last` its pose now. `None` if a script despawned an
/// entity above it or gave it a new parent, or if a value is not finite.
fn free_pose(
    world: &World,
    piece: &RigClothPiece,
    shape: &RestShape,
    entry: &ClothBodyPiece,
    anchor: Affine3A,
    free: &FreeBoneRest,
    last: Transform3D,
) -> Option<Transform3D> {
    if ancestors(world, piece.bones[free.index]).next() != Some(free.parent) {
        return None;
    }
    let parent = parent_at_step_end(world, free.parent, shape.anchor, anchor)?;
    if parent.matrix3.determinant() == 0.0 {
        return None;
    }
    let into_parent = parent.inverse();
    let place = |index: usize| into_parent.transform_point3(entry.positions[index]);
    let columns = piece.file.columns as usize;
    let frame = grid_frame(free.index, columns, entry.positions.len(), place);
    let rotation = match (frame, free.frame) {
        (Some(frame), Some(rest)) => {
            (Quat::from_mat3(&(frame * rest.transpose())) * free.rotation).normalize()
        }
        _ => last.rotation,
    };
    let pose = Transform3D {
        position: place(free.index),
        rotation,
        scale: last.scale,
    };
    (pose.position.is_finite() && pose.rotation.is_finite()).then_some(pose)
}

/// The world transform of `parent` at the end of the step, from the anchor at the end of the step
/// and the local transforms below it. The live world transform can be newer, because a trigger
/// callback can move the character after the step.
fn parent_at_step_end(
    world: &World,
    parent: Entity,
    anchor: Entity,
    anchor_at_step_end: Affine3A,
) -> Option<Affine3A> {
    let mut below = Affine3A::IDENTITY;
    for entity in std::iter::once(parent).chain(ancestors(world, parent)) {
        if entity == anchor {
            return Some(anchor_at_step_end * below);
        }
        let local = world.get_component::<Transform3D>(entity)?;
        below =
            Affine3A::from_scale_rotation_translation(local.scale, local.rotation, local.position)
                * below;
    }
    None
}
