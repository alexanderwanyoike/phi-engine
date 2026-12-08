use phi_core::{App, Plugin, Stage};

use crate::AssetServer;

/// Polls the shared asset store before scene commands and fixed updates.
#[derive(Debug, Clone, Copy, Default)]
pub struct AssetPlugin;

impl Plugin for AssetPlugin {
    fn name(&self) -> &'static str {
        "phi_asset"
    }

    fn build(&self, app: &mut App) {
        app.world.resource_or_default::<AssetServer>();
        app.add_system(Stage::PreUpdate, |world| {
            if let Some(server) = world.get_resource_mut::<AssetServer>() {
                server.poll();
            }
        });
    }
}
