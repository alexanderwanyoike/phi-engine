use phi_core::World;
use phi_render::{RenderPreference, RenderSettings};

/// The render level of the command line, which is for one run, and the level that it replaced.
struct RenderLevelOption {
    option: RenderPreference,
    player: RenderPreference,
}

/// Uses the level of the command line in this run.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn use_level_option(world: &mut World, option: RenderPreference) {
    let settings = world.resource_or_default::<RenderSettings>();
    let player = std::mem::replace(&mut settings.level, option);
    world.insert_resource(RenderLevelOption { option, player });
}

/// Puts the start level of the game back. The level of the command line stays for this run.
pub(crate) fn reset_level(world: &mut World, level: RenderPreference) {
    let option = world.get_resource_mut::<RenderLevelOption>();
    let live = option.map(|command_line| {
        command_line.player = level;
        command_line.option
    });
    world.resource_or_default::<RenderSettings>().level = live.unwrap_or(level);
}

/// The level for the settings file. It is not the level of the command line, but a tool can
/// select a different level while the game runs.
pub(crate) fn player_level(world: &World) -> RenderPreference {
    let live = world
        .get_resource::<RenderSettings>()
        .copied()
        .unwrap_or_default()
        .level;
    match world.get_resource::<RenderLevelOption>() {
        Some(level) if level.option == live => level.player,
        _ => live,
    }
}
