use phi_core::{Color, World};
use phi_scene::{Material, Mesh3D, MeshFileSource, SceneError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct WireMesh3D {
    #[serde(flatten)]
    pub source: MeshFileSource,
    #[serde(flatten)]
    pub material: Material<[f32; 4], ()>,
    pub visible: bool,
}

impl WireMesh3D {
    pub(crate) fn from_file(mesh: &phi_scene::MeshFile) -> Self {
        Self {
            source: mesh.source.clone(),
            material: mesh
                .material
                .clone()
                .without_textures()
                .map_color(Color::to_array),
            visible: mesh.visible,
        }
    }
    pub(crate) fn from_component(mesh: &Mesh3D, world: &World) -> Result<Self, SceneError> {
        Ok(Self {
            source: MeshFileSource::from_runtime(mesh.source, world)?,
            material: mesh.material.without_textures().map_color(Color::to_array),
            visible: mesh.visible,
        })
    }

    pub(crate) fn resolve(self, world: &mut World) -> Result<Mesh3D, SceneError> {
        Ok(Mesh3D {
            source: self.source.resolve(world)?,
            material: self
                .material
                .without_textures()
                .map_color(|[r, g, b, a]| Color::rgba(r, g, b, a)),
            visible: self.visible,
        })
    }
}
