use phi_render::WindowMode;
use winit::dpi::PhysicalSize;

/// The size of the window in physical pixels after the display scale changes from `old_scale`
/// to `new_scale`, for example when the player moves the window to a different display.
pub(crate) fn size_for_scale(
    size: PhysicalSize<u32>,
    old_scale: f64,
    new_scale: f64,
    mode: WindowMode,
) -> PhysicalSize<u32> {
    match mode {
        // The window keeps its size for the player, so it has more pixels at a larger scale.
        WindowMode::Windowed => size.to_logical::<f64>(old_scale).to_physical(new_scale),
        WindowMode::Borderless | WindowMode::Fullscreen => size,
    }
}

#[cfg(test)]
mod tests {
    use phi_render::WindowMode;
    use winit::dpi::PhysicalSize;

    use super::size_for_scale;

    #[test]
    fn a_window_keeps_its_logical_size_on_a_display_with_a_scale_of_two() {
        let size = size_for_scale(PhysicalSize::new(1280, 800), 1.0, 2.0, WindowMode::Windowed);

        assert_eq!(size, PhysicalSize::new(2560, 1600));
    }

    #[test]
    fn a_window_keeps_its_logical_size_at_a_smaller_scale() {
        let size = size_for_scale(
            PhysicalSize::new(2560, 1600),
            2.0,
            1.5,
            WindowMode::Windowed,
        );

        assert_eq!(size, PhysicalSize::new(1920, 1200));
    }

    #[test]
    fn a_fullscreen_window_keeps_the_size_of_the_display() {
        for mode in [WindowMode::Borderless, WindowMode::Fullscreen] {
            let size = size_for_scale(PhysicalSize::new(1920, 1080), 1.0, 2.0, mode);

            assert_eq!(size, PhysicalSize::new(1920, 1080), "{mode:?}");
        }
    }
}
