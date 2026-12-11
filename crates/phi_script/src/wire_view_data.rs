use phi_core::{Entity, World};
use phi_scene::{
    EntityNode, RenderTextures, SceneError, TextureCamera2D, TextureCamera2DFile, TextureCamera3D,
    TextureCamera3DFile, ViewLayer, ViewLayerNames,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct WireViewData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) texture_camera2d: Option<TextureCamera2DFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) texture_camera3d: Option<TextureCamera3DFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) view_layer: Option<String>,
}

impl WireViewData {
    pub(crate) fn from_world(world: &World, entity: Entity) -> Result<Self, SceneError> {
        let camera2d = world.get_component::<TextureCamera2D>(entity);
        let camera3d = world.get_component::<TextureCamera3D>(entity);
        let layer = world.get_component::<ViewLayer>(entity);
        if camera2d.is_none() && camera3d.is_none() && layer.is_none() {
            return Ok(Self::default());
        }
        let empty_targets = RenderTextures::default();
        let default_layers = ViewLayerNames::default();
        let targets = world
            .get_resource::<RenderTextures>()
            .unwrap_or(&empty_targets);
        let layers = world
            .get_resource::<ViewLayerNames>()
            .unwrap_or(&default_layers);
        Ok(Self {
            texture_camera2d: camera2d
                .map(|camera| camera.to_file(targets, layers))
                .transpose()?,
            texture_camera3d: camera3d
                .map(|camera| camera.to_file(targets, layers))
                .transpose()?,
            view_layer: layer
                .map(|layer| layers.name(*layer).map(str::to_owned))
                .transpose()?,
        })
    }

    pub(crate) fn from_file(entity: &EntityNode) -> Self {
        Self {
            texture_camera2d: entity.texture_camera2d.clone(),
            texture_camera3d: entity.texture_camera3d.clone(),
            view_layer: entity.view_layer.clone(),
        }
    }

    pub(crate) fn resolve(self, world: &World) -> Result<PreparedViews, SceneError> {
        if self.texture_camera2d.is_none()
            && self.texture_camera3d.is_none()
            && self.view_layer.is_none()
        {
            return Ok(PreparedViews::default());
        }
        let empty_targets = RenderTextures::default();
        let default_layers = ViewLayerNames::default();
        let targets = world
            .get_resource::<RenderTextures>()
            .unwrap_or(&empty_targets);
        let layers = world
            .get_resource::<ViewLayerNames>()
            .unwrap_or(&default_layers);
        Ok(PreparedViews {
            camera2d: self
                .texture_camera2d
                .map(|camera| camera.resolve(targets, layers))
                .transpose()?,
            camera3d: self
                .texture_camera3d
                .map(|camera| camera.resolve(targets, layers))
                .transpose()?,
            layer: self
                .view_layer
                .map(|name| layers.layer(&name))
                .transpose()?,
        })
    }
}

#[derive(Default)]
pub(crate) struct PreparedViews {
    camera2d: Option<TextureCamera2D>,
    camera3d: Option<TextureCamera3D>,
    layer: Option<ViewLayer>,
}

impl PreparedViews {
    pub(crate) fn apply(self, world: &mut World, entity: Entity) {
        if let Some(camera) = self.camera2d {
            world.insert_component(entity, camera);
        }
        if let Some(camera) = self.camera3d {
            world.insert_component(entity, camera);
        }
        if let Some(layer) = self.layer {
            world.insert_component(entity, layer);
        }
    }
}
