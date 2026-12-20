use std::convert::Infallible;

use phi_core::{Color, World};
use phi_scene::{Material, Mesh3D, MeshFileSource, SceneError, TexturePath};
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

    pub(crate) fn resolve(self, world: &mut World) -> Result<Mesh3D, SceneError> {
        Ok(Mesh3D {
            source: self.source.resolve(world)?,
            material: self
                .material
                .try_map_textures(|link| link.into_file::<TexturePath>()?.load(world))?
                .map_color(|[r, g, b, a]| Color::rgba(r, g, b, a))
                .with_file(None),
            visible: self.visible,
        })
    }
}

#[cfg(test)]
#[path = "mesh_wire_tests.rs"]
mod tests;
