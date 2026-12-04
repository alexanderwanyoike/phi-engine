use phi_core::{App, Plugin, Stage};

use crate::extract::extract_frame;

/// Adds the extract step, a `PostUpdate` system that writes the `FrameDesc` resource of each
/// frame. Add it after the plugins whose `PostUpdate` systems change what the frame shows,
/// such as the interface plugin, so that the frame has their changes.
pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn name(&self) -> &'static str {
        "phi_render"
    }

    fn build(&self, app: &mut App) {
        app.add_system(Stage::PostUpdate, extract_frame);
    }
}
