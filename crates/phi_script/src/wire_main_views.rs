use phi_core::World;
use phi_scene::{
    Camera2D, Camera2DFile, Camera3D, Camera3DFile, RenderTextures, SceneError, ViewLayerNames,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WireMainViews {
    pub camera2d: Camera2DFile,
    pub camera3d: Camera3DFile,
    pub view_layers: Vec<String>,
    pub render_textures: Vec<String>,
}

impl Default for WireMainViews {
    fn default() -> Self {
        Self {
            camera2d: Camera2DFile::default(),
            camera3d: Camera3DFile::default(),
            view_layers: ViewLayerNames::default().names().to_vec(),
            render_textures: Vec::new(),
        }
    }
}

impl WireMainViews {
    pub(crate) fn from_world(world: &World) -> Result<Self, SceneError> {
        let default_names;
        let layers = match world.get_resource::<ViewLayerNames>() {
            Some(names) => names,
            None => {
                default_names = ViewLayerNames::default();
                &default_names
            }
        };
        Ok(Self {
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
