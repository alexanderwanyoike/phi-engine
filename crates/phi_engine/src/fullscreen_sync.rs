use phi_render::DisplayControl;

/// The fullscreen of the browser, which starts and ends some time after a request.
pub(crate) trait FullscreenRequest {
    /// The browser shows the game in fullscreen, and nobody asked it to leave.
    fn is_active(&self) -> bool;

    /// Asks for fullscreen or takes the request back.
    fn set_wanted(&self, is_wanted: bool);
}

/// The display control follows the browser first, so that a fullscreen that the player left does
/// not start again.
pub(crate) fn sync_fullscreen(display: &mut DisplayControl, request: &impl FullscreenRequest) {
    display.follow_page(request.is_active());
    request.set_wanted(display.wants_page_fullscreen());
}
