mod clips;
mod nodes;
mod skins;

use std::collections::BTreeSet;

use phi_asset::{AssetError, AssetKind, AssetPath, DependencyBytes};

use crate::{
    gltf_clip_names::duplicate_name_warnings, ModelMeshReport, ModelReport, ModelSceneReport,
};

use super::skins as load_skins;
use super::{
    animations, buffers, geometry, invalid, mesh_label, parse, tree, unsupported_warnings,
};

/// Inspects a GLB or self-contained glTF file without loading it into a game.
/// # Errors
/// Returns the same parse errors as the model loader. An external buffer requires
/// `inspect_gltf_with_reader`.
pub fn inspect_gltf(bytes: &[u8], path: &str) -> Result<ModelReport, AssetError> {
    let asset = AssetPath::new(path)
        .or_else(|_| {
            let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
            AssetPath::new(&format!("assets/{name}"))
        })
        .map_err(|error| AssetError::Parse {
            path: path.to_owned(),
            kind: AssetKind::Model,
            cause: error.to_string(),
        })?;
    let mut report = inspect_gltf_with_reader(bytes, &asset, |dependency| {
        Err(AssetError::Missing {
            path: dependency.to_string(),
        })
    })?;
    report.path = path.to_owned();
    Ok(report)
}

/// Inspects a glTF file and reads its external buffers with the supplied project reader.
/// Does not read image files or change the model.
/// # Errors
/// Returns a model parse error or an error reading a required buffer.
pub fn inspect_gltf_with_reader(
    bytes: &[u8],
    path: &AssetPath,
    mut read_buffer: impl FnMut(&AssetPath) -> Result<Vec<u8>, AssetError>,
) -> Result<ModelReport, AssetError> {
    if path.label().is_some() || path.kind() != Ok(AssetKind::Model) {
        return Err(invalid(
            path,
            "Inspect needs a .glb or .gltf file, not a labelled part",
        ));
    }
    let file = parse(bytes, path)?;
    let dependencies = buffers::buffer_dependencies(&file, path)?
        .into_iter()
        .map(|dependency| {
            let bytes = read_buffer(&dependency)?;
            Ok((dependency, bytes))
        })
        .collect::<Result<DependencyBytes, AssetError>>()?;
    let data = buffers::read(&file, &dependencies, path)?;
    let source_skins = load_skins::read(&file, &data, path)?;
    let mut warnings = unsupported_warnings(&file);
    warnings.extend(duplicate_name_warnings(&file));
    let source_nodes = nodes::SourceNodes::read(&file, path)?;
    let skins = skins::read(&file, &source_nodes, path, &mut warnings)?;
    let meshes = read_meshes(&file, &data, path, &source_skins, &mut warnings)?;
    let (scene, paths) = read_scenes(&file, path, &source_skins)?;
    let clips = clips::read(
        &file,
        &data,
        &paths,
        &source_nodes,
        &skins,
        path,
        &mut warnings,
    )?;
    let asset = &file.document.as_json().asset;
    Ok(ModelReport {
        path: path.to_string(),
        version: asset.version.clone(),
        generator: asset.generator.clone(),
        scene,
        bones: source_nodes.reports,
        skins: skins.into_iter().map(|skin| skin.report).collect(),
        meshes,
        clips,
        warnings,
    })
}

fn read_meshes(
    file: &gltf::Gltf,
    data: &[Vec<u8>],
    path: &AssetPath,
    source_skins: &[load_skins::SourceSkin],
    warnings: &mut Vec<String>,
) -> Result<Vec<ModelMeshReport>, AssetError> {
    let limits = load_skins::mesh_joint_limits(file, source_skins);
    let mut meshes = Vec::new();
    for mesh in file.meshes() {
        let skins: BTreeSet<_> = file
            .nodes()
            .filter_map(|node| {
                if node.mesh()?.index() == mesh.index() {
                    node.skin().map(|skin| skin.index())
                } else {
                    None
                }
            })
            .collect();
        let skins: Vec<_> = skins
            .into_iter()
            .map(|index| format!("Skin{index}"))
            .collect();
        for primitive in mesh.primitives() {
            let label = mesh_label(mesh.index(), primitive.index());
            let labelled = path
                .with_label(&label)
                .map_err(|error| invalid(path, error))?;
            let (geometry, changed_weights) =
                geometry::read(&primitive, data, limits.get(&mesh.index()).copied())
                    .map_err(|error| invalid(&labelled, error))?;
            if changed_weights > 0 {
                warnings.push(format!(
                    "{label}: scaled bone weights to a sum of 1. Vertex count: {changed_weights}."
                ));
            }
            let vertex_count = primitive
                .get(&gltf::mesh::Semantic::Positions)
                .map_or(0, |accessor| accessor.count());
            meshes.push(ModelMeshReport {
                label,
                name: mesh.name().map(str::to_owned),
                vertex_count,
                skins: skins.clone(),
                weights_per_vertex: if geometry.weights.is_some() { 4 } else { 0 },
                changed_weights,
            });
        }
    }
    Ok(meshes)
}

fn read_scenes(
    file: &gltf::Gltf,
    path: &AssetPath,
    source_skins: &[load_skins::SourceSkin],
) -> Result<(Option<ModelSceneReport>, animations::TargetPaths), AssetError> {
    let default = file
        .default_scene()
        .or_else(|| file.scenes().next())
        .map(|scene| scene.index());
    let mut paths = animations::TargetPaths::new();
    let mut report = None;
    for scene in file.scenes() {
        let index = scene.index();
        let (model, indices) = tree::read(scene, path)?;
        let mut skins = 0;
        for (source, skin) in source_skins.iter().enumerate() {
            let label = if Some(index) == default {
                format!("Skin{source}")
            } else {
                format!("Scene{index}/Skin{source}")
            };
            let labelled = path
                .with_label(&label)
                .map_err(|error| invalid(path, error))?;
            if skin
                .joints_in_scene(&model, source, &indices, &labelled)?
                .is_some()
            {
                skins += 1;
            }
        }
        if Some(index) == default {
            let meshes: BTreeSet<_> = file
                .nodes()
                .filter(|node| indices.contains_key(&node.index()))
                .filter_map(|node| node.mesh().map(|mesh| mesh.index()))
                .collect();
            report = Some(ModelSceneReport {
                label: format!("Scene{index}"),
                meshes: meshes.len(),
                skins,
                clips: file.animations().count(),
            });
        }
        animations::collect_paths(&model, &indices, &mut paths);
    }
    Ok((report, paths))
}
