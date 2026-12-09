use std::sync::Arc;

use phi_asset::{AssetServer, Assets};
use phi_core::World;
use phi_scene::Image;

use crate::FrameDesc;

/// The shared typed asset view from the last extract.
#[derive(Debug, Default)]
pub struct RenderAssets {
    pub images: Assets<Image>,
}

impl RenderAssets {
    pub(crate) fn extract(world: &World) -> Arc<Self> {
        let previous = world.get_resource::<FrameDesc>().map(|frame| &frame.assets);
        let server = world.get_resource::<AssetServer>();
        match (previous, server) {
            (Some(previous), Some(server)) => server
                .assets_if_changed(&previous.images)
                .map_or_else(|| previous.clone(), |images| Arc::new(Self { images })),
            (_, Some(server)) => Arc::new(Self {
                images: server.assets(),
            }),
            (Some(previous), None) if previous.images.iter().next().is_none() => previous.clone(),
            _ => Arc::new(Self::default()),
        }
    }
}
