use phi_core::{App, PauseReason, Plugin, Stage, Time, World};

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
            sync_loading_pause(world);
        });
    }
}

/// Preserves pauses owned by the game and the window host.
pub fn sync_loading_pause(world: &mut World) {
    let holding = world
        .get_resource::<AssetServer>()
        .is_some_and(AssetServer::is_holding);
    let time = world.resource_or_default::<Time>();
    match (holding, time.paused) {
        (true, None) => time.paused = Some(PauseReason::Loading),
        (false, Some(PauseReason::Loading)) => time.paused = None,
        _ => {}
    }
}
