use crate::display_mode::DisplayMode;
use crate::display_monitor::DisplayMonitor;
use crate::display_support::DisplaySupport;
use crate::monitor_lists::MonitorLists;
use crate::window_mode::WindowMode;

/// The display of a game with no window. It has fixed lists, so a test gets the same display
/// on each computer.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct HeadlessDisplay {
    refused_modes: Vec<DisplayMode>,
}

impl HeadlessDisplay {
    /// The id of the monitor that a window uses when nobody selected one.
    const PRIMARY: &'static str = "headless-1";

    pub(crate) fn support() -> DisplaySupport {
        DisplaySupport {
            window_modes: vec![
                WindowMode::Windowed,
                WindowMode::Borderless,
                WindowMode::Fullscreen,
            ],
            modes: true,
            sizes: true,
            monitors: true,
            vsync: true,
            frame_limit: true,
        }
    }

    pub(crate) fn lists() -> MonitorLists {
        MonitorLists {
            monitors: Self::monitors(),
            window_monitor: Some(Self::PRIMARY.to_owned()),
            modes: Self::modes(),
        }
    }

    fn monitors() -> Vec<DisplayMonitor> {
        [Self::PRIMARY, "headless-2"]
            .into_iter()
            .map(|id| DisplayMonitor {
                id: id.to_owned(),
                width: 1920,
                height: 1080,
                primary: id == Self::PRIMARY,
            })
            .collect()
    }

    /// The modes of both monitors, largest first.
    fn modes() -> Vec<DisplayMode> {
        [(1920, 1080, 144), (1920, 1080, 60), (1280, 720, 60)]
            .into_iter()
            .map(|(width, height, refresh_rate)| DisplayMode {
                width,
                height,
                refresh_rate,
            })
            .collect()
    }

    pub(crate) fn refuse(&mut self, mode: DisplayMode) {
        self.refused_modes.push(mode);
    }

    pub(crate) fn refuses(&self, mode: DisplayMode) -> bool {
        self.refused_modes.contains(&mode)
    }
}
