mod accessors;
mod animations;
mod buffers;
mod geometry;
mod inspection;
pub use inspection::{inspect_gltf, inspect_gltf_with_reader};
mod material;
mod node_transform;
mod skinning;
mod skins;
mod tangents;
mod texture;
mod tree;

use phi_asset::{AssetError, AssetKind, AssetLoader, AssetPath, DependencyBytes, LoadContext};

use crate::{gltf_clip_names::duplicate_name_warnings, Model};

/// Loads glTF without the filesystem import feature of the gltf crate.
#[derive(Debug, Default)]
pub struct GltfLoader;

impl AssetLoader for GltfLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["glb", "gltf"]
    }

    fn dependencies(&self, bytes: &[u8], path: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        let file = parse(bytes, path)?;
        buffers::dependencies(&file, path)
    }

    fn load(
        &self,
        bytes: &[u8],
        dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let path = context.path().clone();
        let file = parse(bytes, &path)?;
        let data = buffers::read(&file, dependencies, &path)?;
        for warning in unsupported_warnings(&file)
            .into_iter()
            .chain(duplicate_name_warnings(&file))
        {
            context.warn(warning);
        }
        let source_skins = skins::read(&file, &data, &path)?;
        let mesh_joint_limits = skins::mesh_joint_limits(&file, &source_skins);
        for (index, material) in file.materials().enumerate() {
            let label = format!("Material{index}");
            let labelled = path
                .with_label(&label)
                .map_err(|error| invalid(&path, error))?;
            let value =
                material::read(&material, &path).map_err(|error| invalid(&labelled, error))?;
            context
                .add_label(&label, value)
                .map_err(|error| invalid(&path, error))?;
        }
        for texture in file.textures() {
            let label = format!("Texture{}", texture.index());
            let labelled = path
                .with_label(&label)
                .map_err(|error| invalid(&path, error))?;
            let image = texture::read(texture, &data, dependencies, &labelled)?;
            context
                .add_label(&label, image)
                .map_err(|error| invalid(&path, error))?;
        }
        let mut changed_vertices = 0;
        for mesh in file.meshes() {
            for primitive in mesh.primitives() {
                let label = mesh_label(mesh.index(), primitive.index());
                let labelled = path
                    .with_label(&label)
                    .map_err(|error| invalid(&path, error))?;
                let joint_count = mesh_joint_limits.get(&mesh.index()).copied();
                let (geometry, changed) = geometry::read(&primitive, &data, joint_count)
                    .map_err(|error| invalid(&labelled, error))?;
                changed_vertices += changed;
                context
                    .add_label(&label, geometry)
                    .map_err(|error| invalid(&path, error))?;
            }
        }
        if changed_vertices > 0 {
            context.warn(format!(
                "Scaled bone weights to a sum of 1. Vertex count: {changed_vertices}."
            ));
        }
        let default_scene = file
            .default_scene()
            .or_else(|| file.scenes().next())
            .map(|scene| scene.index());
        let mut model = Model::default();
        let mut scenes = Vec::new();
        let mut target_paths = animations::TargetPaths::new();
        let has_animations = file.animations().next().is_some();
        for scene in file.scenes() {
            let label = format!("Scene{}", scene.index());
            let (mut nodes, node_indices) = tree::read(scene.clone(), &path)?;
            let is_default = default_scene == Some(scene.index());
            skins::bind_scene(
                &mut nodes,
                scene.index(),
                is_default,
                &source_skins,
                &node_indices,
                context,
            )?;
            if has_animations {
                animations::collect_paths(&nodes, &node_indices, &mut target_paths);
            }
            scenes.push((label, nodes, is_default));
        }
        let clips = animations::read(&file, &data, &target_paths, context)?;
        for (label, mut nodes, is_default) in scenes {
            nodes.clips = clips.clone();
            if is_default {
                model = nodes.clone();
            }
            context
                .add_label(&label, nodes)
                .map_err(|error| invalid(&path, error))?;
        }
        model.clips = clips;
        context.set_asset(model);
        Ok(())
    }
}

fn parse(bytes: &[u8], path: &AssetPath) -> Result<gltf::Gltf, AssetError> {
    crate::gltf_clip_names::check_glb_header(bytes).map_err(|error| invalid(path, error))?;
    let mut file =
        gltf::Gltf::from_slice_without_validation(bytes).map_err(|error| invalid(path, error))?;
    for extension in file.extensions_required() {
        if !supported(extension) {
            return Err(AssetError::UnsupportedExtension {
                path: path.to_string(),
                extension: extension.to_owned(),
            });
        }
    }
    file.document = gltf::Document::from_json(file.document.into_json())
        .map_err(|error| invalid(path, error))?;
    Ok(file)
}

fn supported(extension: &str) -> bool {
    matches!(
        extension,
        "KHR_materials_emissive_strength" | "KHR_materials_unlit"
    )
}

fn unsupported_warnings(file: &gltf::Gltf) -> Vec<String> {
    let mut warnings = Vec::new();
    if file.cameras().next().is_some() {
        warnings.push("glTF cameras are not supported.".to_owned());
    }
    if file.meshes().any(|mesh| {
        mesh.primitives()
            .any(|primitive| primitive.morph_targets().next().is_some())
    }) || file.animations().any(|animation| {
        animation.channels().any(|channel| {
            channel.target().property() == gltf::animation::Property::MorphTargetWeights
        })
    }) {
        warnings.push("glTF morph targets are not supported.".to_owned());
    }
    for (index, material) in file.materials().enumerate() {
        warnings.extend(material::texture_coordinate_warnings(index, &material));
    }
    for extension in file
        .extensions_used()
        .filter(|extension| !supported(extension))
    {
        warnings.push(format!("glTF extension {extension} is not supported."));
    }
    warnings
}

// Label names follow Bevy's GltfAssetLabel (MIT or Apache-2.0).
fn mesh_label(mesh: usize, primitive: usize) -> String {
    format!("Mesh{mesh}/Primitive{primitive}")
}

fn invalid(path: &AssetPath, cause: impl std::fmt::Display) -> AssetError {
    AssetError::Parse {
        path: path.to_string(),
        kind: AssetKind::Model,
        cause: cause.to_string(),
    }
}
