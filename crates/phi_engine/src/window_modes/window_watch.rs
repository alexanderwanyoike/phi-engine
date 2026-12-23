use std::time::Duration;

use web_time::Instant;

use super::display_window::DisplayWindow;
use super::window_place::WindowPlace;

/// Finds the changes of the window that the player made. The window manager can place a window
/// some time after a change of the host, so a change in the next second is not of the player.
#[derive(Debug, Default)]
pub(super) struct WindowWatch {
    /// The last known place of the window.
    place: Option<WindowPlace>,
    changed: bool,
    settled_at: Option<Instant>,
}

impl WindowWatch {
    const SETTLE_TIME: Duration = Duration::from_secs(1);

    pub(super) fn new(place: Option<WindowPlace>) -> Self {
        Self {
            place,
            ..Self::default()
        }
    }

    /// The system told the host about a new size or position.
    pub(super) fn window_changed(&mut self) {
        self.changed = true;
    }

    /// The host changed the window. The next `player_change` starts the time.
    pub(super) fn host_changed(&mut self) {
        self.settled_at = None;
    }

    /// Whether a change of the window now is a change of the player.
    pub(super) fn is_settled(&self, now: Instant) -> bool {
        self.settled_at.is_some_and(|settled_at| now >= settled_at)
    }

    /// The old and the new place of the window, if the player changed it.
    pub(super) fn player_change(
        &mut self,
        window: &impl DisplayWindow,
        now: Instant,
    ) -> Option<(WindowPlace, WindowPlace)> {
        let settled_at = *self.settled_at.get_or_insert(now + Self::SETTLE_TIME);
        if !std::mem::take(&mut self.changed) {
            return None;
        }
        let mut place = WindowPlace::of(window)?;
        let old = self.place.take();
        // A window that is not maximized now has its last window size again.
        place.size = place
            .size
            .or_else(|| old.as_ref().and_then(|place| place.size));
        self.place = Some(place.clone());
        let old = old?;
        (now >= settled_at && old != place).then_some((old, place))
    }
}
