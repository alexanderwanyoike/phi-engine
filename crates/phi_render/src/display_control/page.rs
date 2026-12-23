use super::DisplayControl;
use crate::display_support::DisplaySupport;

impl DisplayControl {
    /// Gives the display to a page, which tells what the browser supports. A page starts with no
    /// fullscreen, because a browser permits it only after a click or a key press.
    pub fn use_page_host(&mut self, support: DisplaySupport) {
        self.use_window_host(support);
    }

    /// Whether the page must be in fullscreen, or go to it when the browser permits it.
    pub fn wants_page_fullscreen(&self) -> bool {
        false
    }

    /// Follows the fullscreen state that the browser really has.
    pub fn follow_page(&mut self, _is_fullscreen: bool) {}
}
