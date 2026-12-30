use std::collections::HashMap;

use phi_core::{Mat4, Vec3};

use crate::model_placement_node::ModelPlacementNode;
use crate::physics::rig_field;
use crate::rig_check::find_bone;
use crate::{ModelInstanceNode, PhysicsRigFile, ScenePhysicsError};

/// Below this distance in the rest pose, two bones of a piece give an edge with no direction.
const SAME_PLACE: f32 = 1.0e-6;

/// Checks the bones of each piece of cloth with the model. `parts` maps the node of each part
/// to its index in `parts`.
pub(crate) fn check_cloth_bones(
    instance: &ModelInstanceNode,
    rig: &PhysicsRigFile,
    nodes: &[ModelPlacementNode],
    parts: &HashMap<usize, usize>,
    path: &str,
) -> Result<(), ScenePhysicsError> {
    let mut used: HashMap<usize, String> = HashMap::new();
    let rest = rest_positions(nodes);
    for (piece_index, piece) in rig.cloth.iter().enumerate() {
        let field = |index: usize| rig_field(format_args!("cloth[{piece_index}].bones[{index}]"));
        let mut bones = Vec::with_capacity(piece.bones.len());
        for (index, name) in piece.bones.iter().enumerate() {
            let bone = find_bone(instance, nodes, name, path, &field(index))?;
            let place = format!("cloth[{piece_index}].bones[{index}]");
            if let Some(other) = used.insert(bone, place) {
                let message = format!("{name} is already in {other}");
                return Err(ScenePhysicsError::new(path, field(index), message));
            }
            if let Some(part) = parts.get(&bone) {
                let message = format!(
                    "{name} has the part parts[{part}]. A bone of cloth cannot have a part."
                );
                return Err(ScenePhysicsError::new(path, field(index), message));
            }
            bones.push(bone);
        }
        let pinned = piece.pinned_rows as usize * piece.columns as usize;
        let free = &bones[pinned..];
        for (index, &bone) in bones[..pinned].iter().enumerate() {
            let mut above = nodes[bone].parent_index;
            while let Some(node) = above {
                if let Some(position) = free.iter().position(|&free_bone| free_bone == node) {
                    let message = format!(
                        "{} is a pinned bone below {}, a free bone of the same cloth",
                        piece.bones[index],
                        piece.bones[pinned + position]
                    );
                    return Err(ScenePhysicsError::new(path, field(index), message));
                }
                above = nodes[node].parent_index;
            }
        }
        for (index, &bone) in bones.iter().enumerate() {
            let other = bones[..index]
                .iter()
                .position(|&other| rest[other].distance(rest[bone]) < SAME_PLACE);
            if let Some(other) = other {
                let message = format!(
                    "{} is at the same place as {} in the rest pose of the model",
                    piece.bones[index], piece.bones[other]
                );
                return Err(ScenePhysicsError::new(path, field(index), message));
            }
        }
    }
    Ok(())
}

/// The place of each node in the rest pose, in the space of the model root.
fn rest_positions(nodes: &[ModelPlacementNode]) -> Vec<Vec3> {
    let mut matrices: Vec<Mat4> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let matrix = match node.parent_index {
            Some(parent) => matrices[parent] * node.transform.matrix(),
            None => Mat4::IDENTITY,
        };
        matrices.push(matrix);
    }
    matrices
        .iter()
        .map(|matrix| matrix.transform_point3(Vec3::ZERO))
        .collect()
}
