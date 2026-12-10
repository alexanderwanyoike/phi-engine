use std::collections::BTreeMap;

use glam::Vec3;
use gltf::mesh::Semantic;

use crate::Mesh;

pub(super) struct SkinAttributes {
    pub joints: Option<Vec<[u16; 4]>>,
    pub weights: Option<Vec<[f32; 4]>>,
    pub changed_vertices: usize,
}

pub(super) fn read(
    primitive: &gltf::Primitive<'_>,
    buffers: &[Vec<u8>],
    count: usize,
) -> Result<SkinAttributes, String> {
    let last_set = primitive
        .attributes()
        .filter_map(|(semantic, _)| match semantic {
            Semantic::Joints(set) | Semantic::Weights(set) => Some(set),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    if last_set > 0 {
        let count = (u64::from(last_set) + 1) * 4;
        return Err(format!("The mesh has {count} bone weights for each vertex. Phi uses at most 4. Export with 4 bone influences."));
    }
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
    let (joints, mut weights) = match (reader.read_joints(0), reader.read_weights(0)) {
        (Some(joints), Some(weights)) => (
            joints.into_u16().collect::<Vec<_>>(),
            weights.into_f32().collect::<Vec<_>>(),
        ),
        (None, None)
            if primitive.get(&Semantic::Joints(0)).is_none()
                && primitive.get(&Semantic::Weights(0)).is_none() =>
        {
            return Ok(SkinAttributes {
                joints: None,
                weights: None,
                changed_vertices: 0,
            });
        }
        _ => return Err("JOINTS_0 and WEIGHTS_0 must both be present and readable".into()),
    };
    if joints.len() != count || weights.len() != count {
        return Err("JOINTS_0 and WEIGHTS_0 must have one value per vertex".into());
    }
    if weights.iter().flatten().any(|weight| !weight.is_finite()) {
        return Err("WEIGHTS_0 must be finite".into());
    }
    let changed_vertices = normalize_weights(&mut weights);
    Ok(SkinAttributes {
        joints: Some(joints),
        weights: Some(weights),
        changed_vertices,
    })
}

// Bevy's normalize_joint_weights sets negative weights to zero and assigns
// all-zero vertices to their first joint (MIT or Apache-2.0).
fn normalize_weights(weights: &mut [[f32; 4]]) -> usize {
    let mut changed = 0;
    for weights in weights {
        let has_negative = weights.iter().any(|&weight| weight < 0.0);
        *weights = weights.map(|weight| weight.max(0.0));
        let sum: f64 = weights.iter().map(|&weight| f64::from(weight)).sum();
        if sum == 0.0 {
            weights[0] = 1.0;
        } else {
            *weights = weights.map(|weight| (f64::from(weight) / sum) as f32);
        }
        // Quantized weights and f32 sums can differ from one by rounding alone.
        changed += usize::from(has_negative || (sum - 1.0).abs() > 1e-5);
    }
    changed
}

// As in Bevy's SkinnedMeshBounds::from_mesh, only vertices with nonzero
// influence contribute to a joint's model-space box.
pub(super) fn joint_boxes(mesh: &Mesh) -> Vec<(u16, (Vec3, Vec3))> {
    let (Some(joints), Some(weights)) = (&mesh.joints, &mesh.weights) else {
        return Vec::new();
    };
    let mut boxes = BTreeMap::<u16, (Vec3, Vec3)>::new();
    for ((position, joints), weights) in mesh.positions.iter().zip(joints).zip(weights) {
        let point = Vec3::from_array(*position);
        for (&joint, &weight) in joints.iter().zip(weights) {
            if weight > 0.0 {
                let (min, max) = boxes.entry(joint).or_insert((point, point));
                *min = min.min(point);
                *max = max.max(point);
            }
        }
    }
    boxes.into_iter().collect()
}

pub(super) fn validate_skin(mesh: &Mesh, joint_count: usize) -> Result<(), String> {
    let joints = mesh
        .joints
        .as_ref()
        .ok_or("Skinned mesh is missing JOINTS_0")?;
    if let Some(&joint) = joints
        .iter()
        .flatten()
        .find(|&&joint| usize::from(joint) >= joint_count)
    {
        return Err(format!(
            "Vertex joint index {joint} is outside the skin with {joint_count} joints"
        ));
    }
    Ok(())
}
