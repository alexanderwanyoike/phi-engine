use phi_core::{Entity, Mat4, Transform3D, World};
use phi_scene::{ancestors, InterpolatedPose3D, PhysicsInterpolationEnabled};

use crate::blend_back::{matrix, FirstBlendSteps};

/// In the first blend step, the hips change from a world pose to a pose below their parent bone.
/// A game often moves the character to the hips in this step, so the local pose jumps. The pose
/// history then starts at the place where the last picture showed the hips, below the parent as
/// the next picture shows it at the start of the frame.
pub(crate) fn smooth_first_blend_step(world: &mut World) {
    let Some(FirstBlendSteps(steps)) = world.remove_resource::<FirstBlendSteps>() else {
        return;
    };
    let enabled = world
        .get_resource::<PhysicsInterpolationEnabled>()
        .is_none_or(|enabled| enabled.0);
    if !enabled {
        return;
    }
    for (part, shown) in steps {
        let Some(mut history) = world.get_component::<InterpolatedPose3D>(part).copied() else {
            continue;
        };
        let parent = ancestors(world, part)
            .next()
            .map_or(Mat4::IDENTITY, |parent| shown_before(world, parent));
        let (_, rotation, position) =
            (parent.inverse() * matrix(shown)).to_scale_rotation_translation();
        history.previous_position = position;
        history.previous_rotation = rotation.normalize();
        world.insert_component(part, history);
    }
}

/// The world pose of `entity` in the picture at the start of the frame, from the first pose of
/// each pose history above it.
fn shown_before(world: &World, entity: Entity) -> Mat4 {
    let mut shown = Mat4::IDENTITY;
    for node in std::iter::once(entity).chain(ancestors(world, entity)) {
        let local = world
            .get_component::<Transform3D>(node)
            .copied()
            .unwrap_or_default();
        let pose = world
            .get_component::<InterpolatedPose3D>(node)
            .map_or(local, |history| history.transform(0.0, local.scale));
        shown = matrix(pose) * shown;
    }
    shown
}
