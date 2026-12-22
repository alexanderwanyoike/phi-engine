#[cfg(test)]
pub(crate) mod test_mode;

use phi_render::DisplayMode;
use winit::dpi::PhysicalSize;
use winit::monitor::VideoModeHandle;

/// A video mode of a display, as winit gives it.
pub(crate) trait VideoMode {
    fn size(&self) -> PhysicalSize<u32>;
    fn refresh_rate_millihertz(&self) -> u32;
    fn bit_depth(&self) -> u16;
}

impl VideoMode for VideoModeHandle {
    fn size(&self) -> PhysicalSize<u32> {
        VideoModeHandle::size(self)
    }

    fn refresh_rate_millihertz(&self) -> u32 {
        VideoModeHandle::refresh_rate_millihertz(self)
    }

    fn bit_depth(&self) -> u16 {
        VideoModeHandle::bit_depth(self)
    }
}

/// The mode for the player, with the refresh rate in whole hertz.
pub(crate) fn display_mode(size: PhysicalSize<u32>, refresh_rate_millihertz: u32) -> DisplayMode {
    DisplayMode {
        width: size.width,
        height: size.height,
        refresh_rate: refresh_rate_millihertz.saturating_add(500) / 1000,
    }
}

/// The video mode for exclusive fullscreen is the mode with the size and the refresh rate that
/// the display uses now, so the display does not change its mode. Of those modes, it is the
/// mode with the most bits for each pixel. `None` if the display has no such mode.
pub(crate) fn current_video_mode<M: VideoMode>(
    modes: impl IntoIterator<Item = M>,
    size: PhysicalSize<u32>,
    refresh_rate_millihertz: Option<u32>,
) -> Option<M> {
    modes
        .into_iter()
        .filter(|mode| {
            mode.size() == size && Some(mode.refresh_rate_millihertz()) == refresh_rate_millihertz
        })
        .max_by_key(VideoMode::bit_depth)
}

#[cfg(test)]
mod tests {
    use winit::dpi::PhysicalSize;

    use super::current_video_mode;
    use super::test_mode::{mode, Mode};

    const LAPTOP: [Mode; 5] = [
        mode(1920, 1080, 60_010, 32),
        mode(1920, 1080, 144_030, 24),
        mode(1920, 1080, 144_030, 32),
        mode(1280, 720, 144_030, 32),
        mode(2560, 1440, 60_000, 32),
    ];

    #[test]
    fn fullscreen_keeps_the_size_and_refresh_rate_of_the_display() {
        let chosen = current_video_mode(LAPTOP, PhysicalSize::new(1920, 1080), Some(144_030));

        assert_eq!(chosen, Some(mode(1920, 1080, 144_030, 32)));
    }

    #[test]
    fn a_display_with_no_mode_of_its_size_and_rate_gives_no_mode() {
        let chosen = current_video_mode(LAPTOP, PhysicalSize::new(3840, 2160), Some(60_000));

        assert_eq!(chosen, None);
    }

    #[test]
    fn a_display_with_no_known_refresh_rate_gives_no_mode() {
        // winit gives no rate when the display was removed.
        let chosen = current_video_mode(LAPTOP, PhysicalSize::new(1920, 1080), None);

        assert_eq!(chosen, None);
    }
}
