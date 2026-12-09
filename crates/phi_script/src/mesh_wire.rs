use phi_core::{Color, World};
use phi_scene::{Material3D, Mesh3D, MeshFileSource, SceneError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct WireMesh3D {
    #[serde(flatten)]
    pub source: MeshFileSource,
    pub albedo: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 4],
    pub emissive_strength: f32,
    pub visible: bool,
}

impl WireMesh3D {
    pub(crate) fn from_file(mesh: &phi_scene::MeshFile) -> Self {
        Self {
            source: mesh.source.clone(),
            albedo: mesh.material.albedo.to_array(),
            metallic: mesh.material.metallic,
            roughness: mesh.material.roughness,
            emissive: mesh.material.emissive.to_array(),
            emissive_strength: mesh.material.emissive_strength,
            visible: mesh.visible,
        }
    }
    pub(crate) fn from_component(mesh: &Mesh3D, world: &World) -> Result<Self, SceneError> {
        Ok(Self {
            source: MeshFileSource::from_runtime(mesh.source, world)?,
            albedo: mesh.material.albedo.to_array(),
            metallic: mesh.material.metallic,
            roughness: mesh.material.roughness,
            emissive: mesh.material.emissive.to_array(),
            emissive_strength: mesh.material.emissive_strength,
            visible: mesh.visible,
        })
    }

    pub(crate) fn resolve(self, world: &mut World) -> Result<Mesh3D, SceneError> {
        let [r, g, b, a] = self.albedo;
        let [er, eg, eb, ea] = self.emissive;
        Ok(Mesh3D {
            source: self.source.resolve(world)?,
            material: Material3D {
                albedo: Color::rgba(r, g, b, a),
                metallic: self.metallic,
                roughness: self.roughness,
                emissive: Color::rgba(er, eg, eb, ea),
                emissive_strength: self.emissive_strength,
            },
            visible: self.visible,
        })
    }
}
