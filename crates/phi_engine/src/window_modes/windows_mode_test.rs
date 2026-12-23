use std::iter::once;
use std::mem::size_of;
use std::ptr::null;

use windows_sys::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplaySettingsExW, CDS_TEST, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
};
use winit::monitor::VideoModeHandle;

/// Asks Windows if the monitor can use the mode. winit stops the game when a change fails.
pub(super) fn windows_accepts(monitor_id: &str, mode: &VideoModeHandle) -> bool {
    let device: Vec<u16> = monitor_id.encode_utf16().chain(once(0)).collect();
    let is_mode = |settings: &DEVMODEW| {
        settings.dmPelsWidth == mode.size().width
            && settings.dmPelsHeight == mode.size().height
            && settings.dmBitsPerPel == u32::from(mode.bit_depth())
            && settings.dmDisplayFrequency * 1000 == mode.refresh_rate_millihertz()
    };
    for index in 0.. {
        let mut settings = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..DEVMODEW::default()
        };
        // SAFETY: the device name ends with a zero, and `settings` has its size in `dmSize`.
        let found = unsafe { EnumDisplaySettingsExW(device.as_ptr(), index, &mut settings, 0) };
        if found == 0 {
            return false;
        }
        if is_mode(&settings) {
            // SAFETY: Windows filled `settings`, and `CDS_TEST` changes nothing.
            let answer = unsafe {
                ChangeDisplaySettingsExW(
                    device.as_ptr(),
                    &settings,
                    std::ptr::null_mut(),
                    CDS_TEST,
                    null(),
                )
            };
            return answer == DISP_CHANGE_SUCCESSFUL;
        }
    }
    false
}
