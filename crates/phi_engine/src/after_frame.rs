use phi_core::World;
use phi_scene::HudOverlay;

use crate::host_request::HostRequest;

/// What the window host must do after a frame of the game.
pub(crate) fn after_frame(world: &World) -> Option<HostRequest> {
    let hud = world.get_resource::<HudOverlay>()?;
    (!hud.status_title.is_empty()).then(|| HostRequest::SetTitle(hud.status_title.clone()))
}
