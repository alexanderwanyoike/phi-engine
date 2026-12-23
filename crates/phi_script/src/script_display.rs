use phi_core::World;
use phi_render::DisplayControl;

/// The display that the scripts have, with the changes of their calls.
#[derive(Default)]
pub(crate) struct ScriptDisplay {
    /// `None` until the scripts have accepted a display, and after a step that failed.
    accepted: Option<DisplayControl>,
}

impl ScriptDisplay {
    /// Gives the display for the calls of the next step, and if it is new for the scripts.
    pub(crate) fn take(&mut self, world: &World) -> (DisplayControl, bool) {
        let Some(display) = world.get_resource::<DisplayControl>() else {
            let is_new = self.accepted.is_none();
            return (self.accepted.take().unwrap_or_default(), is_new);
        };
        match self.accepted.take() {
            Some(accepted) if accepted == *display => (accepted, false),
            _ => (display.clone(), true),
        }
    }

    pub(crate) fn accept(&mut self, display: DisplayControl) {
        self.accepted = Some(display);
    }
}
