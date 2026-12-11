use std::collections::{BTreeMap, BTreeSet};

use phi_asset::{AssetError, AssetPath};

use crate::gltf_loader::invalid;
use crate::model_report::{display_scale, scales_differ};
use crate::{ModelSkinReport, MAX_JOINTS};

use super::nodes::SourceNodes;

pub(super) struct InspectedSkin {
    pub report: ModelSkinReport,
    pub root_joints: Vec<usize>,
}

pub(super) fn read(
    file: &gltf::Gltf,
    nodes: &SourceNodes,
    path: &AssetPath,
    warnings: &mut Vec<String>,
) -> Result<Vec<InspectedSkin>, AssetError> {
    let count = file.skins().count();
    if count > 1 {
        warnings.push(format!(
            "The file has {count} skins. Phi expects one skin for each model."
        ));
    }
    file.skins()
        .map(|skin| {
            let label = format!("Skin{}", skin.index());
            let labelled = path.with_label(&label).map_err(|error| invalid(path, error))?;
            let joints: Vec<_> = skin.joints().map(|node| node.index()).collect();
            let root = skin.skeleton().map(|node| node.index())
                .or_else(|| common_ancestor(nodes, &joints));
            let root_scale = root.map(|root| nodes.local_scale(root));
            let root_world_scale = root.map(|root| nodes.world_scale(root)).transpose()
                .map_err(|error| invalid(&labelled, error))?;
            if let (Some(root), Some(local), Some(world)) = (root, root_scale, root_world_scale) {
                if scales_differ(local, [1.0; 3]) {
                    warnings.push(format!(
                        "{label}: the skeleton root {} has a scale of {}. Phi expects metres and a scale of 1.",
                        nodes.reports[root].name, display_scale(local)
                    ));
                }
                if scales_differ(world, local) && scales_differ(world, [1.0; 3]) {
                    warnings.push(format!(
                        "{label}: the skeleton root {} has a world scale of {}. Phi expects metres and a scale of 1.",
                        nodes.reports[root].name, display_scale(world)
                    ));
                }
            }
            let mut names = BTreeMap::new();
            for &joint in &joints {
                *names.entry(nodes.reports[joint].name.as_str()).or_insert(0_usize) += 1;
            }
            for (name, count) in names {
                if count > 1 {
                    warnings.push(format!("{label}: {count} joints have the name {name}. Bone attachments select the first match."));
                }
            }
            let joint_set: BTreeSet<_> = joints.iter().copied().collect();
            let root_joints = joints.iter().copied().filter(|&joint| {
                !nodes.paths[joint].iter().take_while(|&&index| index != joint)
                    .any(|index| joint_set.contains(index))
            }).collect();
            Ok(InspectedSkin {
                report: ModelSkinReport {
                    label,
                    name: skin.name().map(str::to_owned),
                    joint_count: joints.len(),
                    joint_limit: MAX_JOINTS,
                    root: root.map(|index| nodes.reports[index].clone()),
                    root_scale,
                    root_world_scale,
                    joints: joints.into_iter().map(|index| nodes.reports[index].clone()).collect(),
                },
                root_joints,
            })
        })
        .collect()
}

fn common_ancestor(nodes: &SourceNodes, joints: &[usize]) -> Option<usize> {
    let first = nodes.paths.get(*joints.first()?)?;
    first
        .iter()
        .enumerate()
        .take_while(|(depth, index)| {
            joints
                .iter()
                .all(|&joint| nodes.paths[joint].get(*depth) == Some(*index))
        })
        .map(|(_, &index)| index)
        .last()
}
