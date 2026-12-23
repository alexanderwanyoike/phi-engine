use std::slice;

use winit::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use winit::window::Window;
use x11_dl::xrandr::{RR_DoubleScan, RR_Interlace, XRRModeInfo};

use super::x11_library::xrandr;
use crate::video_mode::VideoMode;

/// The video modes of X11 that have the true refresh rate in winit.
///
/// winit 0.30 calculates the rate from the clock and the size of the picture, and does not read
/// the flags of the mode. With DoubleScan the true rate is half of the result, and with Interlace
/// it is two times the result. winit does not give the flags or the id of a mode, so the size
/// and the rate of winit find the mode.
#[derive(Debug)]
pub(super) struct X11TrueRates(Vec<ModeKey>);

/// The width, the height and the rate of winit in millihertz.
type ModeKey = (u32, u32, u32);

impl X11TrueRates {
    /// Reads the modes from the X server. Gives `None` if the window is not on X11.
    pub(super) fn read(window: &Window) -> Option<Self> {
        let RawWindowHandle::Xlib(window_handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        let RawDisplayHandle::Xlib(display_handle) = window.display_handle().ok()?.as_raw() else {
            return None;
        };
        let display = display_handle.display?;
        let xrandr = xrandr()?;
        // SAFETY: winit keeps the connection and the window open while `window` exists. The host
        // calls this on the thread of the event loop, which is the thread that uses the
        // connection. The answer has `nmode` modes, and nothing uses them after they are free.
        unsafe {
            let resources = (xrandr.XRRGetScreenResourcesCurrent)(
                display.as_ptr().cast(),
                window_handle.window,
            );
            let Some(answer) = resources.as_ref() else {
                tracing::warn!("The X server gives no video modes");
                return Some(Self(Vec::new()));
            };
            let count = usize::try_from(answer.nmode).unwrap_or(0);
            let rates = if count == 0 {
                Self(Vec::new())
            } else {
                Self::of(slice::from_raw_parts(answer.modes, count))
            };
            (xrandr.XRRFreeScreenResources)(resources);
            Some(rates)
        }
    }

    pub(super) fn has(&self, mode: &impl VideoMode) -> bool {
        let size = mode.size();
        self.0
            .contains(&(size.width, size.height, mode.refresh_rate_millihertz()))
    }

    fn of(modes: &[XRRModeInfo]) -> Self {
        let is_true =
            |mode: &&XRRModeInfo| mode.modeFlags & (RR_DoubleScan | RR_Interlace) as u64 == 0;
        Self(modes.iter().filter(is_true).map(key).collect())
    }
}

fn key(mode: &XRRModeInfo) -> ModeKey {
    let pixels = u64::from(mode.hTotal) * u64::from(mode.vTotal);
    // The same calculation as in winit, so that both results are equal.
    let rate = (mode.dotClock * 1000).checked_div(pixels).unwrap_or(0);
    (mode.width, mode.height, rate as u32)
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use x11_dl::xrandr::{RR_DoubleScan, RR_Interlace, XRRModeInfo};

    use super::X11TrueRates;
    use crate::video_mode::test_mode::mode;

    fn x11_mode(size: (u32, u32), clock: u64, total: (u32, u32), flags: i32) -> XRRModeInfo {
        XRRModeInfo {
            id: 0,
            width: size.0,
            height: size.1,
            dotClock: clock,
            hSyncStart: 0,
            hSyncEnd: 0,
            hTotal: total.0,
            hSkew: 0,
            vSyncStart: 0,
            vSyncEnd: 0,
            vTotal: total.1,
            name: ptr::null_mut(),
            nameLength: 0,
            modeFlags: flags as u64,
        }
    }

    #[test]
    fn a_mode_of_a_real_panel_with_double_scan_or_interlace_has_no_true_rate() {
        let rates = X11TrueRates::of(&[
            x11_mode((1920, 1080), 368_140_000, (2102, 1216), 0),
            x11_mode((1440, 810), 364_724_000, (1520, 833), RR_DoubleScan),
            x11_mode((1024, 768), 74_367_000, (1264, 817), RR_Interlace),
        ]);

        assert!(rates.has(&mode(1920, 1080, 144_027, 32)));
        assert!(!rates.has(&mode(1440, 810, 288_055, 32)));
        assert!(!rates.has(&mode(1024, 768, 72_013, 32)));
    }

    #[test]
    fn a_mode_with_no_timing_has_the_rate_zero_as_in_winit() {
        let rates = X11TrueRates::of(&[x11_mode((640, 480), 0, (0, 0), 0)]);

        assert!(rates.has(&mode(640, 480, 0, 32)));
    }
}
