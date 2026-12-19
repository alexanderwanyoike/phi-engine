use std::collections::HashSet;

use phi_asset::{AssetServer, Handle};
use phi_core::World;
use phi_scene::{Mesh, MeshSource3D};

use crate::FrameDesc;

/// The meshes that gave the warning, so that each mesh gives it one time.
#[derive(Debug, Default)]
pub(crate) struct NormalMapWarnings(HashSet<Handle<Mesh>>);

/// A primitive with no UV0 and no TANGENT keeps the fallback tangent of `Vertex3D::from_mesh`,
/// which does not follow the map, so its bumps point in no useful direction.
pub(crate) fn warn_normal_maps_without_uv0(world: &mut World, frame: &FrameDesc) {
    let Some(server) = world.get_resource::<AssetServer>() else {
        return;
    };
    let warned = world.get_resource::<NormalMapWarnings>();
    let new: HashSet<Handle<Mesh>> = frame
        .meshes
        .iter()
        .filter(|mesh| mesh.material.normal_texture.is_some())
        .filter_map(|mesh| match mesh.mesh {
            MeshSource3D::Asset(handle) => Some(handle),
            MeshSource3D::Shape(_) => None,
        })
        .filter(|handle| !warned.is_some_and(|warned| warned.0.contains(handle)))
        .filter(|&handle| {
            frame
                .assets
                .meshes
                .get(handle)
                .is_some_and(|mesh| mesh.uv0.is_none() && mesh.tangents.is_none())
        })
        .collect();
    if new.is_empty() {
        return;
    }
    // The extract gets each mesh handle from this server, so each handle has a path.
    for path in new.iter().filter_map(|&handle| server.path(handle)) {
        tracing::warn!(
            "{path} has a normal map but no UV0, so it has no tangents. Add UV coordinates to the model."
        );
    }
    world
        .resource_or_default::<NormalMapWarnings>()
        .0
        .extend(new);
}
