use phi_core::World;
use phi_input::InputState;
use phi_render::FrameStatsOverlay;
use phi_scene::PostProcessSettings;
use winit::keyboard::KeyCode as WinitKey;

use crate::key_map::map_winit_key;

/// Gives a key press or release of the window to the game. Escape is the pause action of the
/// game, so the window closes only with its close button or `Game.quit()`.
pub(crate) fn key_input(world: &mut World, code: WinitKey, pressed: bool, repeat: bool) {
    if code == WinitKey::F3 {
        if pressed && !repeat {
            world.resource_or_default::<FrameStatsOverlay>().toggle();
        }
        return;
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
}

#[cfg(test)]
mod tests {
    use phi_core::{App, PauseReason, Time};
    use phi_input::{InputPlugin, InputState};
    use phi_ui::UiPlugin;
    use winit::keyboard::KeyCode as WinitKey;

    use super::key_input;

    #[test]
    fn escape_gives_the_pause_action_and_does_not_close_the_window() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default()).add_plugin(UiPlugin);

        key_input(&mut app.world, WinitKey::Escape, true, false);
        app.tick(1.0 / 60.0);

        let input = app.world.get_resource::<InputState>().unwrap();
        assert!(input.is_action_pressed("pause"));
        let time = app.world.get_resource::<Time>().unwrap();
        assert_eq!(time.paused, Some(PauseReason::Game));
    }
}
