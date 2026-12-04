use phi_ui::UiViewport;
use winit::dpi::PhysicalSize;

/// The size of the window in physical pixels and its display scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WindowMetrics {
    pub(crate) size: PhysicalSize<u32>,
    pub(crate) scale: f64,
}

impl WindowMetrics {
    /// The metrics after a new display scale. winit gives a new size later in a `Resized`
    /// event, so the size stays until then.
    pub(crate) fn with_scale(self, scale: f64) -> Self {
        Self { scale, ..self }
    }

    pub(crate) fn with_size(self, size: PhysicalSize<u32>) -> Self {
        Self { size, ..self }
    }

    /// Gives the interface the size and the display scale. The text scale of the player stays.
    pub(crate) fn apply_to(self, viewport: &mut UiViewport) {
        viewport.resize(self.size.width, self.size.height, self.scale as f32);
    }
}

#[cfg(test)]
mod tests {
    use phi_ui::UiViewport;
    use winit::dpi::PhysicalSize;

    use super::WindowMetrics;

    const WINDOW: WindowMetrics = WindowMetrics {
        size: PhysicalSize::new(1280, 800),
        scale: 1.0,
    };

    #[test]
    fn a_new_scale_keeps_the_physical_size() {
        let metrics = WINDOW.with_scale(2.0);

        assert_eq!(metrics.size, PhysicalSize::new(1280, 800));
        assert_eq!(metrics.scale, 2.0);
    }

    #[test]
    fn the_interface_gets_the_new_scale_and_then_the_size_from_winit() {
        let mut viewport = UiViewport::new(1280, 800, 1.0);
        viewport.set_text_scale(1.5).unwrap();

        let scaled = WINDOW.with_scale(2.0);
        scaled.apply_to(&mut viewport);
        assert_eq!(
            (viewport.width, viewport.height, viewport.display_scale),
            (1280, 800, 2.0)
        );

        scaled
            .with_size(PhysicalSize::new(2560, 1600))
            .apply_to(&mut viewport);
        assert_eq!(
            (viewport.width, viewport.height, viewport.display_scale),
            (2560, 1600, 2.0)
        );
        assert_eq!(viewport.text_scale, 1.5);
    }
}
