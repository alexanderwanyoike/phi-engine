use std::sync::OnceLock;

use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use winit::window::Window;
use x11_dl::xrandr::Xrandr;

/// The library stays open until the process ends, because Xlib keeps pointers to its functions.
static XRANDR: OnceLock<Option<Xrandr>> = OnceLock::new();

/// Lets winit see each change of a monitor on X11. Gives `false` if winit cannot see them.
///
/// winit 0.30 asks the server for the RandR events, but it reads them with Xlib, and Xlib drops
/// the events of an extension that no library registered. Without them, winit always gives the
/// monitors of its first read. Remove this file when winit corrects this fault:
/// <https://github.com/rust-windowing/winit/issues/3405>
pub(super) fn receive_monitor_events(window: &Window) -> bool {
    let handle = window.display_handle().map(|handle| handle.as_raw());
    let Ok(RawDisplayHandle::Xlib(handle)) = handle else {
        return true;
    };
    let registered = handle.display.is_some_and(|display| {
        let xrandr = XRANDR.get_or_init(|| Xrandr::open().ok());
        xrandr.as_ref().is_some_and(|xrandr| {
            let (mut first_event, mut first_error) = (0, 0);
            // SAFETY: winit keeps the connection open while the window exists. The host makes
            // the window on the thread of the event loop, which is the thread that uses the
            // connection. Both numbers are valid places for an answer.
            let found = unsafe {
                (xrandr.XRRQueryExtension)(
                    display.as_ptr().cast(),
                    &mut first_event,
                    &mut first_error,
                )
            };
            found != 0
        })
    });
    if !registered {
        tracing::warn!(
            "The window has no exclusive fullscreen, because libXrandr does not work here"
        );
    }
    registered
}
