use std::collections::HashSet;

use phi_asset::{AssetPath, AssetServer};
use phi_core::World;
use phi_scene::MeshSource3D;

use crate::FrameDesc;

/// The mesh paths that gave the warning, so that each path gives it one time.
#[derive(Debug, Default)]
pub(crate) struct NormalMapWarnings(HashSet<AssetPath>);

/// A primitive with no UV0 and no TANGENT keeps the fallback tangent of `Vertex3D::from_mesh`, which does not
/// follow the map, so its bumps point in no useful direction.
pub(crate) fn warn_normal_maps_without_uv0(world: &mut World, frame: &FrameDesc) {
    let Some(server) = world.get_resource::<AssetServer>() else {
        return;
    };
    let paths: Vec<AssetPath> = frame
        .meshes
        .iter()
        .filter(|mesh| mesh.material.normal_texture.is_some())
        .filter_map(|mesh| match mesh.mesh {
            MeshSource3D::Asset(handle) => Some(handle),
            MeshSource3D::Shape(_) => None,
        })
        .filter(|&handle| {
            frame
                .assets
                .meshes
                .get(handle)
                .is_some_and(|mesh| mesh.uv0.is_none() && mesh.tangents.is_none())
        })
        .filter_map(|handle| server.path(handle).cloned())
        .collect();
    let warnings = world.resource_or_default::<NormalMapWarnings>();
    for path in paths {
        if !warnings.0.contains(&path) {
            tracing::warn!(
                "{path} has a normal map but no UV0, so it has no tangents. Add UV coordinates to the model."
            );
            warnings.0.insert(path);
        }
    }
}
