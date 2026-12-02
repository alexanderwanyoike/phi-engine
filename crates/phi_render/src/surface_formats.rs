/// The texture format of a window surface and the format that the renderer draws through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SurfaceFormats {
    pub(crate) surface: wgpu::TextureFormat,
    pub(crate) view: wgpu::TextureFormat,
}

impl SurfaceFormats {
    /// Chooses from the formats that the surface supports, or gives `None` if it supports none.
    pub(crate) fn choose(supported: &[wgpu::TextureFormat]) -> Option<Self> {
        let surface = supported
            .iter()
            .copied()
            .find(|format| format.is_srgb())
            .or_else(|| supported.first().copied())?;
        // A WebGPU canvas has no sRGB format. Without the sRGB view, the picture is too dark.
        Some(Self {
            surface,
            view: surface.add_srgb_suffix(),
        })
    }

    /// The extra view formats that the surface configuration must permit.
    pub(crate) fn extra_view_formats(&self) -> Vec<wgpu::TextureFormat> {
        if self.view == self.surface {
            Vec::new()
        } else {
            vec![self.view]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SurfaceFormats;
    use wgpu::TextureFormat;

    #[test]
    fn a_surface_with_an_srgb_format_draws_to_it_directly() {
        let formats =
            SurfaceFormats::choose(&[TextureFormat::Bgra8Unorm, TextureFormat::Bgra8UnormSrgb])
                .expect("a format");

        assert_eq!(formats.surface, TextureFormat::Bgra8UnormSrgb);
        assert_eq!(formats.view, TextureFormat::Bgra8UnormSrgb);
        assert!(formats.extra_view_formats().is_empty());
    }

    #[test]
    fn a_surface_without_an_srgb_format_draws_through_an_srgb_view() {
        let formats =
            SurfaceFormats::choose(&[TextureFormat::Bgra8Unorm, TextureFormat::Rgba8Unorm])
                .expect("a format");

        assert_eq!(formats.surface, TextureFormat::Bgra8Unorm);
        assert_eq!(formats.view, TextureFormat::Bgra8UnormSrgb);
        assert_eq!(
            formats.extra_view_formats(),
            vec![TextureFormat::Bgra8UnormSrgb]
        );
    }

    #[test]
    fn a_surface_with_no_formats_has_no_choice() {
        assert_eq!(SurfaceFormats::choose(&[]), None);
    }
}
