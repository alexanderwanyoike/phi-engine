use phi_core::{App, Plugin, Stage};
use phi_scene::ScenePlugin;

use crate::extract::extract_frame;
use crate::{FrameDesc, FrameStatsOverlay};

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
            .add_system(Stage::PostUpdate, move |world| {
                #[cfg(feature = "cloth-spike")]
                crate::fabric::simulate(world);
                extract_frame(world, extract)
            });
    }
}
