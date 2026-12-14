use phi_core::World;
use phi_scene::{Camera2D, Camera2DFile, Camera3D, Camera3DFile, RenderTextures, SceneError};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WireMainViews {
    pub limits: phi_scene::CameraLimits,
    pub camera2d: Camera2DFile,
    pub camera3d: Camera3DFile,
    pub view_layers: Vec<String>,
    pub render_textures: Vec<String>,
}

impl WireMainViews {
    pub(crate) fn from_world(world: &World) -> Result<Self, SceneError> {
        let layers = phi_scene::view_layer_names(world);
        Ok(Self {
            limits: phi_scene::CAMERA_LIMITS,
            camera2d: world
                .get_resource::<Camera2D>()
                .copied()
                .unwrap_or_default()
                .to_file(layers)?,
            camera3d: world
                .get_resource::<Camera3D>()
                .copied()
                .unwrap_or_default()
                .to_file(layers)?,
            view_layers: layers.names().to_vec(),
            render_textures: world
                .get_resource::<RenderTextures>()
                .map(|textures| {
                    textures
                        .iter()
                        .map(|(_, name, _)| name.to_owned())
                        .collect()
                })
                .unwrap_or_default(),
        })
    }
}
