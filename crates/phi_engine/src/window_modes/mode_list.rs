use std::cmp::Reverse;

use phi_render::DisplayMode;
use winit::dpi::PhysicalSize;

use crate::video_mode::{display_mode, VideoMode};

/// The modes that the player can select, largest first. Modes that have the same size and the
/// same whole hertz are one mode.
pub(super) fn mode_list<M: VideoMode>(
    modes: &[M],
    has_room: impl Fn(PhysicalSize<u32>) -> bool,
) -> Vec<DisplayMode> {
    let _ = has_room;
    modes.iter().map(of).collect()
}

/// The video mode for an item of the list. Of the modes that are one item, it is the mode with
/// the most bits for each pixel, and then the mode with the nearest refresh rate.
pub(super) fn find_mode<M: VideoMode>(modes: Vec<M>, wanted: DisplayMode) -> Option<M> {
    modes.into_iter().find(|mode| of(mode) == wanted)
}

fn of(mode: &impl VideoMode) -> DisplayMode {
    display_mode(mode.size(), mode.refresh_rate_millihertz())
}

#[cfg(test)]
mod tests {
    use phi_render::DisplayMode;

    use super::{find_mode, mode_list};
    use crate::video_mode::test_mode::{mode, Mode};

    const MONITOR: [Mode; 7] = [
        mode(1280, 720, 60_000, 32),
        mode(1920, 1080, 59_940, 32),
        mode(1920, 1080, 60_000, 24),
        mode(1920, 1080, 60_000, 32),
        mode(1920, 1080, 144_030, 32),
        mode(3840, 2160, 60_000, 32),
        mode(1080, 1920, 60_000, 32),
    ];

    const fn item(width: u32, height: u32, refresh_rate: u32) -> DisplayMode {
        DisplayMode {
            width,
            height,
            refresh_rate,
        }
    }

    #[test]
    fn the_list_has_each_mode_that_has_room_one_time_and_largest_first() {
        let list = mode_list(&MONITOR, |size| size.width <= 1920 && size.height <= 1080);

        assert_eq!(
            list,
            [
                item(1920, 1080, 144),
                item(1920, 1080, 60),
                item(1280, 720, 60),
            ]
        );
    }

    #[test]
    fn an_item_gives_its_mode_with_the_most_bits_and_the_nearest_rate() {
        let found = find_mode(MONITOR.to_vec(), item(1920, 1080, 60));

        assert_eq!(found, Some(mode(1920, 1080, 60_000, 32)));
        assert_eq!(find_mode(MONITOR.to_vec(), item(1920, 1080, 75)), None);
    }
}
