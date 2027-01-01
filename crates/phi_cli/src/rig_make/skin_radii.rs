use std::collections::BTreeMap;
use std::iter::successors;
use std::sync::Arc;

use phi_engine::core::{Mat4, Vec3};
use phi_engine::scene::{Mesh, ModelNode, Skin};

use super::part_shape::rest_volume_scale;

/// The corners of a box. Fewer vertices do not show the shape of a limb.
const FEWEST_VERTICES: u32 = 8;

/// The radius of the skin around +Y of each part, in the space of its bone.
pub(super) struct SkinRadii<'a> {
    nodes: &'a [ModelNode],
    /// By the node of the part. A part with too few vertices is not in the map.
    radii: BTreeMap<usize, f32>,
}

impl<'a> SkinRadii<'a> {
    /// Each vertex belongs to the bone with its largest weight, or to the nearest bone above it
    /// that has a part. The radius is the mean distance of the vertices from +Y.
    pub fn new(
        nodes: &'a [ModelNode],
        bones: &[usize],
        skinned: &[(Arc<Mesh>, Arc<Skin>)],
    ) -> Self {
        let mut sums = BTreeMap::<usize, (f32, u32)>::new();
        for (mesh, skin) in skinned {
            let owners = owners(nodes, bones, skin);
            for (position, joint) in main_joints(mesh) {
                let Some((part, to_part)) = owners[joint] else {
                    continue;
                };
                let point = to_part.transform_point3(position);
                let (sum, count) = sums.entry(part).or_default();
                *sum += point.x.hypot(point.z);
                *count += 1;
            }
        }
        let radii = sums
            .into_iter()
            .filter(|(_, (_, count))| *count >= FEWEST_VERTICES)
            .map(|(part, (sum, count))| (part, sum / count as f32))
            .collect();
        Self { nodes, radii }
    }

    /// The radius of the part on `bone`. A part with too few vertices gets the radius of the
    /// nearest part above it, or of the first part below it. A model with no skin gives none.
    pub fn of(&self, bone: usize) -> Option<f32> {
        let from = nodes_up(self.nodes, bone)
            .find(|node| self.radii.contains_key(node))
            .or_else(|| {
                let mut parts = self.radii.keys().copied();
                parts.find(|&part| nodes_up(self.nodes, part).any(|node| node == bone))
            })?;
        let volume_scale =
            rest_volume_scale(self.nodes, from) / rest_volume_scale(self.nodes, bone);
        Some(self.radii[&from] * volume_scale.cbrt())
    }
}

/// For each joint of the skin, the part that gets its vertices, and the matrix from the mesh to the
/// bone of that part.
fn owners(nodes: &[ModelNode], bones: &[usize], skin: &Skin) -> Vec<Option<(usize, Mat4)>> {
    skin.joints
        .iter()
        .zip(&skin.inverse_binds)
        .map(|(&joint, &inverse_bind)| {
            let mut to_node = inverse_bind;
            for node in nodes_up(nodes, joint) {
                if bones.contains(&node) {
                    return Some((node, to_node));
                }
                to_node = nodes[node].transform.matrix() * to_node;
            }
            None
        })
        .collect()
}

/// Each vertex with the joint of its largest weight.
fn main_joints(mesh: &Mesh) -> impl Iterator<Item = (Vec3, usize)> + '_ {
    let joints = mesh.joints.iter().flatten();
    let weights = mesh.weights.iter().flatten();
    let positions = mesh.positions.iter().copied().map(Vec3::from_array);
    positions
        .zip(joints.zip(weights))
        .map(|(position, (joints, weights))| {
            let largest = (0..weights.len())
                .max_by(|&first, &second| weights[first].total_cmp(&weights[second]))
                .expect("a vertex has four weights");
            (position, usize::from(joints[largest]))
        })
}

/// The node and each node above it.
fn nodes_up(nodes: &[ModelNode], node: usize) -> impl Iterator<Item = usize> + '_ {
    successors(Some(node), |&node| nodes[node].parent)
}
