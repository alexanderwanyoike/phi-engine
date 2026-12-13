use phi_asset::Assets;
use phi_core::{Entity, Mat4, World};
use phi_scene::{GlobalTransform3D, Mesh, Skin, SkinnedMesh3D, MAX_JOINTS};

use crate::{mesh_instance_desc::transform_box, SkinDesc};

pub(crate) fn append_skin(
    world: &World,
    component: &SkinnedMesh3D,
    mesh: &Mesh,
    skins: &Assets<Skin>,
    transform: fn(&World, Entity) -> Option<GlobalTransform3D>,
    matrices: &mut Vec<Mat4>,
) -> Option<SkinDesc> {
    let skin = skins.get(component.skin)?;
    if !component.binding_matches(world, skin) {
        return None;
    }
    let count = component.joints.len();
    if count == 0
        || count > MAX_JOINTS
        || count != skin.inverse_binds.len()
        || mesh.joints.is_none()
        || mesh.weights.is_none()
    {
        return None;
    }

    // As in Bevy 0.20.0 extract_joints_for_skin, world-space skin matrices already include
    // the model placement. Applying the mesh transform again would move the pose twice.
    let posed: Vec<_> = component
        .joints
        .iter()
        .zip(&skin.inverse_binds)
        .map(|(&joint, &inverse_bind)| {
            let GlobalTransform3D(affine) = transform(world, joint)?;
            let mut matrix = Mat4::from(affine) * inverse_bind;
            if let Some(delta) = crate::fabric::offset(world, joint) {
                matrix.w_axis += delta.extend(0.0);
            }
            matrix.is_finite().then_some(matrix)
        })
        .collect::<Option<_>>()?;

    let mut boxes = mesh
        .joint_boxes
        .iter()
        .map(|&(joint, bounds)| Some(transform_box(bounds, *posed.get(usize::from(joint))?)));
    let (mut min, mut max) = boxes.next()??;
    for bounds in boxes {
        let (joint_min, joint_max) = bounds?;
        min = min.min(joint_min);
        max = max.max(joint_max);
    }
    let first_joint = u32::try_from(matrices.len()).ok()?;
    let joint_count = u32::try_from(count).ok()?;
    let GlobalTransform3D(root) = transform(world, component.model_root)?;
    let mirrored = root.matrix3.determinant() < 0.0;
    matrices.extend(posed);
    Some(SkinDesc {
        first_joint,
        joint_count,
        world_box: (min, max),
        mirrored,
    })
}
