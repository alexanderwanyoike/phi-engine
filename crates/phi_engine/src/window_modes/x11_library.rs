use std::sync::OnceLock;

use x11_dl::xrandr::Xrandr;

/// The library stays open until the process ends, because Xlib keeps pointers to its functions.
static XRANDR: OnceLock<Option<Xrandr>> = OnceLock::new();

/// Gives `None` if this computer has no `libXrandr` that works.
pub(super) fn xrandr() -> Option<&'static Xrandr> {
    XRANDR.get_or_init(|| Xrandr::open().ok()).as_ref()
}
