use crate::display_mode::DisplayMode;
use crate::display_monitor::DisplayMonitor;

/// The monitors of a game with no window. The lists are fixed, so a test gets the same display
/// on each computer.
pub(crate) fn headless_monitors() -> Vec<DisplayMonitor> {
    ["headless-1", "headless-2"]
        .into_iter()
        .enumerate()
        .map(|(index, id)| DisplayMonitor {
            id: id.to_owned(),
            width: 1920,
            height: 1080,
            primary: index == 0,
        })
        .collect()
}

/// The modes of both headless monitors, largest first.
pub(crate) fn headless_modes() -> Vec<DisplayMode> {
    [(1920, 1080, 144), (1920, 1080, 60), (1280, 720, 60)]
        .into_iter()
        .map(|(width, height, refresh_rate)| DisplayMode {
            width,
            height,
            refresh_rate,
        })
        .collect()
}
