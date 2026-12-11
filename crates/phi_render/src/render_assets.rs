use std::sync::Arc;

use phi_asset::{AssetServer, Assets};
use phi_core::World;
use phi_scene::{GameMaterial, Image, Mesh, Skin};

use crate::FrameDesc;

/// The shared typed asset view from the last extract.
#[derive(Debug, Default)]
pub struct RenderAssets {
    pub images: Assets<Image>,
    pub meshes: Assets<Mesh>,
    pub skins: Assets<Skin>,
    pub materials: Assets<GameMaterial>,
}

impl RenderAssets {
    pub(crate) fn extract(world: &World) -> Arc<Self> {
        let previous = world.get_resource::<FrameDesc>().map(|frame| &frame.assets);
        let server = world.get_resource::<AssetServer>();
        match (previous, server) {
            (Some(previous), Some(server)) => {
                let images = server.assets_if_changed(&previous.images);
                let meshes = server.assets_if_changed(&previous.meshes);
                let skins = server.assets_if_changed(&previous.skins);
                let materials = server.assets_if_changed(&previous.materials);
                if images.is_none() && meshes.is_none() && skins.is_none() && materials.is_none() {
                    previous.clone()
                } else {
                    Arc::new(Self {
                        images: images.unwrap_or_else(|| previous.images.clone()),
                        meshes: meshes.unwrap_or_else(|| previous.meshes.clone()),
                        skins: skins.unwrap_or_else(|| previous.skins.clone()),
                        materials: materials.unwrap_or_else(|| previous.materials.clone()),
                    })
                }
            }
            (_, Some(server)) => Arc::new(Self {
                images: server.assets(),
                meshes: server.assets(),
                skins: server.assets(),
                materials: server.assets(),
            }),
            (Some(previous), None)
                if previous.images.iter().next().is_none()
                    && previous.meshes.iter().next().is_none()
                    && previous.skins.iter().next().is_none()
                    && previous.materials.iter().next().is_none() =>
            {
                previous.clone()
            }
            _ => Arc::new(Self::default()),
        }
    }
}
