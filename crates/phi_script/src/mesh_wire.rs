use std::convert::Infallible;

use phi_core::{Color, Entity, World};
use phi_scene::{
    Material, Mesh3D, MeshFileSource, MeshLinks, SceneCommand, SceneError, SetMesh3DArgs,
    TexturePath,
};
use serde::{Deserialize, Serialize};

use crate::wire_texture_link::WireTextureLink;

#[derive(Debug, Serialize, Deserialize)]
pub struct WireMesh3D {
    #[serde(flatten)]
    pub source: MeshFileSource,
    #[serde(flatten)]
    pub material: Material<[f32; 4], WireTextureLink>,
    pub visible: bool,
}

impl WireMesh3D {
    pub(crate) fn from_file(mesh: &phi_scene::MeshFile) -> Self {
        Self {
            source: mesh.source.clone(),
            material: mesh
                .material
                .clone()
                .try_map_textures(|link| Ok::<_, Infallible>(WireTextureLink::from_file(link)))
                .unwrap_or_else(|never| match never {})
                .map_color(Color::to_array)
                .with_file(None)
                .with_params(None),
            visible: mesh.visible,
        }
    }

    pub(crate) fn from_component(mesh: &Mesh3D, world: &World) -> Result<Self, SceneError> {
        Ok(Self::from_file(&mesh.to_file(world)?))
    }

    /// The `SetMesh3D` command that puts this mesh on the entity.
    pub(crate) fn command(self, entity: Entity) -> Result<SceneCommand, SceneError> {
        let material = self
            .material
            .try_map_textures(WireTextureLink::into_file::<TexturePath>)?
            .map_color(|[r, g, b, a]| Color::rgba(r, g, b, a));
        Ok(SceneCommand::SetMesh3D(SetMesh3DArgs {
            id: entity.to_u64(),
            mesh: MeshLinks {
                source: self.source,
                material,
                visible: self.visible,
            },
        }))
    }
}

#[cfg(test)]
#[path = "mesh_wire_tests.rs"]
mod tests;
