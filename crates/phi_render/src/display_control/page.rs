use std::time::Duration;

use super::DisplayControl;
use crate::display_change::RevertReason;
use crate::display_support::DisplaySupport;
use crate::display_values::DisplayValues;
use crate::page_fullscreen::PageFullscreen;
use crate::window_mode::WindowMode;

impl DisplayControl {
    /// Gives the display to a page, which tells what the browser supports. A page starts with no
    /// fullscreen, because a browser permits it only after a click or a key press.
    pub fn use_page_host(&mut self, support: DisplaySupport) {
        self.page = Some(PageFullscreen::default());
        self.use_window_host(support);
    }

    /// Whether the page must be in fullscreen, or go to it when the browser permits it.
    pub fn wants_page_fullscreen(&self) -> bool {
        self.page.is_some_and(|page| !page.is_refused)
            && self.support.window_modes.contains(&WindowMode::Fullscreen)
            && wants_fullscreen(&self.wanted)
    }

    /// Follows the fullscreen state that the browser really has.
    ///
    /// The time of a wait starts again when the browser enters fullscreen, because a request can
    /// wait for a click. A player who leaves fullscreen ends the wait and stays in the page.
    pub fn follow_page(&mut self, is_active: bool) {
        let Some(page) = &mut self.page else {
            return;
        };
        if page.is_active == is_active {
            return;
        }
        page.is_active = is_active;
        page.is_refused = false;
        let wait = page.wait;
        self.current = self.usable(&self.wanted);
        if is_active == wants_fullscreen(&self.wanted) {
            if is_active && self.time_left.is_some() {
                self.time_left = Some(wait);
            }
            return;
        }
        self.end_wait(RevertReason::Player);
        if is_active != wants_fullscreen(&self.wanted) {
            self.follow_window_mode(page_window_mode(is_active));
        }
    }

    /// The window mode that the player sees on a page.
    pub(super) fn page_window_mode(&self) -> Option<WindowMode> {
        self.page.map(|page| page_window_mode(page.is_active))
    }

    /// Whether the page changes nothing for these values. The page can already have their mode,
    /// or it can already wait for the browser to enter fullscreen.
    pub(super) fn page_has(&self, next: &DisplayValues) -> bool {
        self.page.is_none_or(|page| {
            let next = wants_fullscreen(next);
            next == page.is_active || next == self.wants_page_fullscreen()
        })
    }

    /// Makes the page not ask the browser again until the game does. Gives false for a window.
    pub(super) fn stop_page_request(&mut self) -> bool {
        if let Some(page) = &mut self.page {
            page.is_refused = true;
        }
        self.page.is_some()
    }

    /// Lets the page ask the browser for the new values.
    pub(super) fn start_page_wait(&mut self, wait: Option<Duration>) {
        if let Some(page) = &mut self.page {
            page.is_refused = false;
            page.wait = wait.unwrap_or_default();
        }
    }
}

fn wants_fullscreen(values: &DisplayValues) -> bool {
    values.settings.window_mode == WindowMode::Fullscreen
}

fn page_window_mode(is_fullscreen: bool) -> WindowMode {
    if is_fullscreen {
        WindowMode::Fullscreen
    } else {
        WindowMode::Windowed
    }
}
