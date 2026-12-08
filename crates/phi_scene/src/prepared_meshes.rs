use std::collections::BTreeMap;

use phi_asset::{AssetPath, AssetServer, Handle};
use phi_core::World;

use crate::{EntityNode, Mesh, Mesh3D, MeshFile, MeshFileSource, MeshSource3D, SceneError};

/// Resolve the file paths before the scene replaces any entities.
#[derive(Default)]
pub(crate) struct PreparedMeshes {
    handles: BTreeMap<AssetPath, Handle<Mesh>>,
}

impl PreparedMeshes {
    pub(crate) fn new(world: &mut World, roots: &[EntityNode]) -> Result<Self, SceneError> {
        let mut pending: Vec<_> = roots.iter().collect();
        let mut handles = BTreeMap::new();
        while let Some(node) = pending.pop() {
            pending.extend(&node.children);
            let Some(mesh) = &node.mesh3d else { continue };
            let MeshFileSource::Asset(path) = &mesh.source else {
                continue;
            };
            if handles.contains_key(path.asset_path()) {
                continue;
            }
            let MeshSource3D::Asset(handle) = mesh.source.resolve(world)? else {
                unreachable!("the source is a file path");
            };
            handles.insert(path.asset_path().clone(), handle);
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

    pub(crate) fn resolve(&self, file: &MeshFile) -> Mesh3D {
        file.clone().map_source(|source| match source {
            MeshFileSource::Shape(shape) => MeshSource3D::Shape(shape),
            MeshFileSource::Asset(path) => MeshSource3D::Asset(self.handles[path.asset_path()]),
        })
    }
}
