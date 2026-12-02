use phi_core::World;
use phi_input::InputState;
use phi_scene::PostProcessSettings;
use winit::keyboard::KeyCode as WinitKey;

use crate::host_request::HostRequest;
use crate::key_map::map_winit_key;

/// Gives a key press or release of the window to the game.
pub(crate) fn key_input(world: &mut World, code: WinitKey, pressed: bool) -> Option<HostRequest> {
    // Escape closes a desktop window. A page has no window to close.
    if cfg!(not(target_arch = "wasm32")) && code == WinitKey::Escape && pressed {
        return Some(HostRequest::Exit);
    }
    if pressed && (code == WinitKey::Equal || code == WinitKey::Minus) {
        if let Some(pp) = world.get_resource_mut::<PostProcessSettings>() {
            let delta = if code == WinitKey::Equal { 0.1 } else { -0.1 };
            pp.bloom_intensity = (pp.bloom_intensity + delta).clamp(0.0, 2.0);
            tracing::info!(bloom = pp.bloom_intensity, "Adjusted bloom intensity");
        }
    }
    if let Some(mapped) = map_winit_key(code) {
        if let Some(input) = world.get_resource_mut::<InputState>() {
            input.set_key(mapped, pressed);
        }
    }
    None
}
