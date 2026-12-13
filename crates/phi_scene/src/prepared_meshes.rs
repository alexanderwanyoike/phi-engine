use std::collections::{btree_map::Entry, BTreeMap};

use phi_asset::{AssetPath, AssetServer, Handle, LoadState};
use phi_core::World;

use crate::prepared_images::PreparedImages;

use crate::{
    GameMaterial, MaterialPath, Mesh, Mesh3D, MeshFile, MeshFileSource, MeshMaterialParams,
    MeshPath, MeshSource3D, RenderTextures, SceneError,
};

/// Resolve the file paths before the scene replaces any entities.
#[derive(Default)]
pub(crate) struct PreparedMeshes {
    handles: BTreeMap<AssetPath, Handle<Mesh>>,
    materials: BTreeMap<AssetPath, Handle<GameMaterial>>,
}

impl PreparedMeshes {
    pub(crate) fn new(
        world: &mut World,
        paths: impl IntoIterator<Item = AssetPath>,
    ) -> Result<Self, SceneError> {
        let mut handles = BTreeMap::new();
        let mut materials = BTreeMap::new();
        for path in paths {
            if let Ok(material) = MaterialPath::new(&path.to_string()) {
                if let Entry::Vacant(entry) = materials.entry(path) {
                    entry.insert(material.resolve(world)?);
                }
                continue;
            }
            let Ok(mesh) = MeshPath::new(&path.to_string()) else {
                continue;
            };
            if handles.contains_key(&path) {
                continue;
            }
            let MeshSource3D::Asset(handle) = MeshFileSource::Asset(mesh).resolve(world)? else {
                unreachable!("the source is a file path");
            };
            handles.insert(path, handle);
        }
        Ok(Self { handles, materials })
    }

    pub(crate) fn check_materials<'a>(
        &self,
        world: &World,
        meshes: impl Iterator<Item = &'a MeshFile>,
    ) -> Result<(), SceneError> {
        let default = world.get_resource::<crate::DefaultMaterial>();
        if self.materials.is_empty() && default.is_none() {
            return Ok(());
        }
        let Some(server) = world.get_resource::<AssetServer>() else {
            return Ok(());
        };
        let assets = server.assets::<GameMaterial>();
        for mesh in meshes {
            let file = match &mesh.material.file {
                Some(crate::MeshMaterialChoice::File(path)) => {
                    Some(self.materials[path.asset_path()])
                }
                Some(crate::MeshMaterialChoice::Standard) => None,
                None => default.map(|default| default.0),
            };
            if let Some(file) = file {
                check_mesh_material(
                    server,
                    &assets,
                    file,
                    mesh.material.alpha_mode == crate::AlphaMode::Blend,
                )?;
            }
        }
        Ok(())
    }

    pub(crate) fn check_target(&self, world: &World) -> Result<(), SceneError> {
        let server = world.get_resource::<AssetServer>();
        for (path, &handle) in &self.handles {
            if server.and_then(|server| server.path(handle)) != Some(path) {
                return Err(SceneError::PreparedMeshMismatch(path.to_string()));
            }
        }
        for (path, &handle) in &self.materials {
            if server.and_then(|server| server.path(handle)) != Some(path) {
                return Err(SceneError::PreparedMaterialMismatch(path.to_string()));
            }
        }
        Ok(())
    }

    pub(crate) fn resolve(
        &self,
        file: &MeshFile,
        images: &PreparedImages,
        textures: &RenderTextures,
    ) -> (Mesh3D, Option<MeshMaterialParams>) {
        let source = match &file.source {
            MeshFileSource::Shape(shape) => MeshSource3D::Shape(*shape),
            MeshFileSource::Asset(path) => MeshSource3D::Asset(self.handles[path.asset_path()]),
        };
        let mesh = Mesh3D {
            source,
            material: file
                .material
                .clone()
                .try_map_textures(|link| link.resolve(textures, |path| Ok(images.handle(path))))
                .expect("prepared material links are valid")
                .with_file(
                    file.material
                        .file
                        .as_ref()
                        .and_then(crate::MeshMaterialChoice::path)
                        .map(|path| self.materials[path.asset_path()]),
                )
                .with_params(None),
            visible: file.visible,
        };
        let params = file
            .material
            .params
            .as_ref()
            .filter(|params| !params.is_empty())
            .map(|params| {
                let values = params
                    .iter()
                    .map(|(name, value)| {
                        let value = value
                            .clone()
                            .try_map_texture(|link| {
                                link.resolve(textures, |path| Ok(images.handle(path)))
                            })
                            .expect("prepared material parameter texture links are valid");
                        (name.clone(), value)
                    })
                    .collect();
                MeshMaterialParams::new(mesh.material.file, values)
            });
        (mesh, params)
    }
}

pub(crate) fn check_mesh_material(
    server: &AssetServer,
    assets: &phi_asset::Assets<GameMaterial>,
    handle: Handle<GameMaterial>,
    blended: bool,
) -> Result<(), SceneError> {
    let path = server
        .path(handle)
        .ok_or(SceneError::UnknownMaterialHandle(handle.id()))?;
    // A failed reload retains old data. Only a ready material can supply its kind and pass list.
    let material = match server.state(path) {
        Some(LoadState::Ready) => assets.get(handle),
        Some(LoadState::Failed(_)) => return Ok(()),
        _ => None,
    }
    .ok_or_else(|| SceneError::AssetNotReady(path.to_string()))?;
    material.require_mesh()?;
    if blended && !material.passes().is_empty() {
        return Err(SceneError::BlendedMaterialPasses(path.to_string()));
    }
    Ok(())
}
