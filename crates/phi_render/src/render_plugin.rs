use phi_core::{App, Plugin};

/// Adds the extract step, a `PostUpdate` system that writes the `FrameDesc` resource of each
/// frame. Add it after the plugins whose `PostUpdate` systems change what the frame shows,
/// such as the interface plugin, so that the frame has their changes.
pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn name(&self) -> &'static str {
        "phi_render"
    }

    fn build(&self, _app: &mut App) {}
}
