use phi_render::DisplayControl;

/// The fullscreen of the browser, which starts and ends some time after a request.
pub(crate) trait FullscreenRequest {
    /// The browser shows the game in fullscreen, and nobody asked it to leave.
    fn is_active(&self) -> bool;

    fn is_wanted(&self) -> bool;

    /// Asks for fullscreen or takes the request back.
    fn set_wanted(&self, is_wanted: bool);
}

/// First takes back a request that the display does not want any more, because the browser can
/// enter fullscreen for it now. Then the display control follows the browser, so that a fullscreen
/// that the player left does not start again.
pub(crate) fn sync_fullscreen(display: &mut DisplayControl, request: &impl FullscreenRequest) {
    if request.is_wanted() && !display.wants_page_fullscreen() {
        request.set_wanted(false);
    }
    display.follow_page(request.is_active());
    request.set_wanted(display.wants_page_fullscreen());
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Duration;

    use phi_render::{
        Confirm, DisplayChange, DisplayControl, DisplayPatch, DisplaySettings, RevertReason,
        WindowMode,
    };

    use super::{sync_fullscreen, FullscreenRequest};
    use crate::page_display::page_display;

    /// A browser that enters and leaves fullscreen only when the test says so.
    #[derive(Default)]
    struct TestBrowser {
        is_wanted: Cell<bool>,
        has_fullscreen: Cell<bool>,
        leaves: Cell<bool>,
    }

    impl TestBrowser {
        fn enters(&self) {
            self.has_fullscreen.set(true);
        }

        fn left(&self) {
            self.has_fullscreen.set(false);
            self.leaves.set(false);
        }
    }

    impl FullscreenRequest for TestBrowser {
        fn is_active(&self) -> bool {
            self.has_fullscreen.get() && !self.leaves.get()
        }

        fn is_wanted(&self) -> bool {
            self.is_wanted.get()
        }

        fn set_wanted(&self, is_wanted: bool) {
            self.is_wanted.set(is_wanted);
            self.leaves
                .set(self.leaves.get() || (!is_wanted && self.has_fullscreen.get()));
        }
    }

    fn page(saved: WindowMode) -> DisplayControl {
        let mut display = DisplayControl::new(DisplaySettings {
            window_mode: saved,
            ..DisplaySettings::default()
        });
        display.use_page_host(page_display(true));
        display
    }

    fn apply(display: &mut DisplayControl, window_mode: WindowMode) {
        let patch = DisplayPatch {
            window_mode: Some(window_mode),
            ..DisplayPatch::default()
        };
        display.apply(&patch, Confirm::default()).unwrap();
    }

    fn kept(display: &DisplayControl) -> WindowMode {
        display.kept().settings.window_mode
    }

    #[test]
    fn a_wait_that_ends_when_the_browser_enters_fullscreen_keeps_the_page() {
        let (mut display, browser) = (page(WindowMode::Windowed), TestBrowser::default());
        apply(&mut display, WindowMode::Fullscreen);
        sync_fullscreen(&mut display, &browser);

        browser.enters();
        display.advance(Duration::from_secs(15));
        sync_fullscreen(&mut display, &browser);

        assert_eq!(kept(&display), WindowMode::Windowed);
        let reason = RevertReason::Timeout;
        assert_eq!(display.change(), DisplayChange::Reverted { reason });
        assert!(browser.leaves.get());
    }

    #[test]
    fn a_revert_while_the_browser_leaves_goes_back_to_fullscreen() {
        let (mut display, browser) = (page(WindowMode::Fullscreen), TestBrowser::default());
        sync_fullscreen(&mut display, &browser);
        browser.enters();
        sync_fullscreen(&mut display, &browser);
        apply(&mut display, WindowMode::Windowed);
        sync_fullscreen(&mut display, &browser);

        display.revert();
        sync_fullscreen(&mut display, &browser);
        browser.left();
        sync_fullscreen(&mut display, &browser);

        assert_eq!(kept(&display), WindowMode::Fullscreen);
        assert!(browser.is_wanted.get());
    }

    /// The page can have a fullscreen button of its own.
    #[test]
    fn a_fullscreen_that_the_page_started_stays() {
        let (mut display, browser) = (page(WindowMode::Windowed), TestBrowser::default());
        sync_fullscreen(&mut display, &browser);

        browser.enters();
        sync_fullscreen(&mut display, &browser);

        assert_eq!(kept(&display), WindowMode::Fullscreen);
        assert!(browser.is_active());
    }
}
