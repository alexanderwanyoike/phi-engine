use std::collections::BTreeMap;

use phi_asset::{AssetPath, AssetServer, Handle};
use phi_core::World;

use crate::prepared_images::PreparedImages;

use crate::{
    Mesh, Mesh3D, MeshFile, MeshFileSource, MeshPath, MeshSource3D, RenderTextures, SceneError,
};

/// Resolve the file paths before the scene replaces any entities.
#[derive(Default)]
pub(crate) struct PreparedMeshes {
    handles: BTreeMap<AssetPath, Handle<Mesh>>,
}

impl PreparedMeshes {
    pub(crate) fn new(
        world: &mut World,
        paths: impl IntoIterator<Item = AssetPath>,
    ) -> Result<Self, SceneError> {
        let mut handles = BTreeMap::new();
        for path in paths {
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
        Ok(Self { handles })
    }

    pub(crate) fn check_target(&self, world: &World) -> Result<(), SceneError> {
        let server = world.get_resource::<AssetServer>();
        for (path, &handle) in &self.handles {
            if server.and_then(|server| server.path(handle)) != Some(path) {
                return Err(SceneError::PreparedMeshMismatch(path.to_string()));
            }
        }
        Ok(())
    }

    pub(crate) fn resolve(
        &self,
        file: &MeshFile,
        images: &PreparedImages,
        textures: &RenderTextures,
    ) -> Mesh3D {
        let source = match &file.source {
            MeshFileSource::Shape(shape) => MeshSource3D::Shape(*shape),
            MeshFileSource::Asset(path) => MeshSource3D::Asset(self.handles[path.asset_path()]),
        };
        Mesh3D {
            source,
            material: file
                .material
                .clone()
                .try_map_textures(|link| link.resolve(textures, |path| Ok(images.handle(path))))
                .expect("prepared material links are valid"),
            visible: file.visible,
        }
    }
}
