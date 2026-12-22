use std::time::Duration;

use phi_core::{App, Plugin, Stage, Time, World};
use phi_scene::ScenePlugin;

use crate::extract::extract_frame;
use crate::{DisplayControl, FrameDesc, FrameStatsOverlay, MaterialStates};

/// Adds the extract step, a `PostUpdate` system that writes the `FrameDesc` resource of each
/// frame. Add it after the plugins whose `PostUpdate` systems change what the frame shows,
/// such as the interface and scene plugins, so that the frame has their changes.
/// Register `PostUpdate` systems that write local transforms before `ScenePlugin`.
pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn name(&self) -> &'static str {
        "phi_render"
    }

    fn build(&self, app: &mut App) {
        let extract = if app.registered_plugins().contains(&ScenePlugin.name()) {
            FrameDesc::extract_propagated
        } else {
            FrameDesc::extract
        };
        app.insert_resource(FrameStatsOverlay::default())
            .insert_resource(MaterialStates::default())
            .add_system(Stage::PreUpdate, advance_display_timer)
            .add_system(Stage::PostUpdate, move |world| {
                extract_frame(world, extract)
            });
    }
}

/// The time of a step does not stop in a pause, so a display change always ends.
fn advance_display_timer(world: &mut World) {
    let step = Duration::from_secs_f32(world.resource_or_default::<Time>().delta);
    if let Some(display) = world.get_resource_mut::<DisplayControl>() {
        display.advance_headless(step);
    }
}
