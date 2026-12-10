use std::collections::BTreeMap;

use glam::Mat4;
use gltf::accessor::{DataType, Dimensions};
use phi_asset::{AssetError, AssetPath, LoadContext};

use crate::{Model, Skin, MAX_JOINTS};

use super::{accessors, invalid};

pub(super) struct SourceSkin {
    inverse_binds: Vec<Mat4>,
    joint_nodes: Vec<usize>,
}

impl SourceSkin {
    pub(super) fn joints_in_scene(
        &self,
        model: &Model,
        source_index: usize,
        node_indices: &BTreeMap<usize, usize>,
        labelled: &AssetPath,
    ) -> Result<Option<Vec<usize>>, AssetError> {
        let joints = self
            .joint_nodes
            .iter()
            .map(|node| node_indices.get(node).copied())
            .collect::<Option<Vec<_>>>();
        if joints.is_none()
            && model
                .nodes()
                .iter()
                .any(|node| node.skin == Some(source_index))
        {
            return Err(invalid(
                labelled,
                "A skinned mesh joint is not in the scene",
            ));
        }
        Ok(joints)
    }
}

pub(super) fn read(
    file: &gltf::Gltf,
    buffers: &[Vec<u8>],
    path: &AssetPath,
) -> Result<Vec<SourceSkin>, AssetError> {
    file.skins()
        .map(|skin| {
            let label = path
                .with_label(&format!("Skin{}", skin.index()))
                .map_err(|error| invalid(path, error))?;
            let joint_nodes: Vec<_> = skin.joints().map(|joint| joint.index()).collect();
            if joint_nodes.len() > MAX_JOINTS {
                return Err(invalid(
                    &label,
                    format!(
                        "Skin has {} joints. Phi draws at most {MAX_JOINTS} joints in one skin.",
                        joint_nodes.len()
                    ),
                ));
            }
            let inverse_binds = read_inverse_binds(&skin, buffers, joint_nodes.len())
                .map_err(|error| invalid(&label, error))?;
            Ok(SourceSkin {
                inverse_binds,
                joint_nodes,
            })
        })
        .collect()
}

// Bevy's glTF loader uses identity matrices when inverse binds are absent.
fn read_inverse_binds(
    skin: &gltf::Skin<'_>,
    buffers: &[Vec<u8>],
    joint_count: usize,
) -> Result<Vec<Mat4>, String> {
    let Some(accessor) = skin.inverse_bind_matrices() else {
        return Ok(vec![Mat4::IDENTITY; joint_count]);
    };
    accessors::check_format(&accessor, Dimensions::Mat4, &[DataType::F32])?;
    accessors::check_storage(&accessor, buffers)?;
    let reader = skin.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
    let matrices = reader
        .read_inverse_bind_matrices()
        .ok_or("Cannot read inverse bind matrices")?
        // glTF permits more inverse bind matrices than the skin uses.
        .take(joint_count)
        .map(|matrix| Mat4::from_cols_array_2d(&matrix))
        .collect::<Vec<_>>();
    if matrices.len() != joint_count || matrices.iter().any(|matrix| !matrix.is_finite()) {
        return Err("Inverse bind matrices must be finite, with one matrix per joint".into());
    }
    Ok(matrices)
}

pub(super) fn mesh_joint_limits(file: &gltf::Gltf, skins: &[SourceSkin]) -> BTreeMap<usize, usize> {
    let mut limits = BTreeMap::<usize, usize>::new();
    for node in file.nodes() {
        if let (Some(mesh), Some(skin)) = (node.mesh(), node.skin()) {
            let count = skins[skin.index()].joint_nodes.len();
            limits
                .entry(mesh.index())
                .and_modify(|limit| *limit = (*limit).min(count))
                .or_insert(count);
        }
    }
    limits
}

pub(super) fn bind_scene(
    model: &mut Model,
    scene: usize,
    default_scene: bool,
    source_skins: &[SourceSkin],
    node_indices: &BTreeMap<usize, usize>,
    context: &mut LoadContext,
) -> Result<(), AssetError> {
    let path = context.path().clone();
    let mut skin_indices = BTreeMap::new();
    let mut path_counts = BTreeMap::new();
    for node in model.nodes() {
        *path_counts.entry(node.bone_path).or_insert(0_usize) += 1;
    }
    for (source_index, skin) in source_skins.iter().enumerate() {
        let label = if default_scene {
            format!("Skin{source_index}")
        } else {
            format!("Scene{scene}/Skin{source_index}")
        };
        let labelled = path
            .with_label(&label)
            .map_err(|error| invalid(&path, error))?;
        let Some(joints) = skin.joints_in_scene(model, source_index, node_indices, &labelled)?
        else {
            continue;
        };
        let joint_paths: Vec<_> = joints
            .iter()
            .map(|&index| model.nodes()[index].bone_path)
            .collect();
        let joint_paths_are_unique = joint_paths.iter().all(|path| path_counts[path] == 1);
        skin_indices.insert(source_index, model.skins.len());
        model.skins.push(labelled);
        context
            .add_label(
                &label,
                Skin {
                    inverse_binds: skin.inverse_binds.clone(),
                    joints,
                    joint_paths,
                    joint_paths_are_unique,
                },
            )
            .map_err(|error| invalid(&path, error))?;
    }
    for node in &mut model.nodes {
        node.skin = node.skin.map(|source_index| skin_indices[&source_index]);
    }
    Ok(())
}
