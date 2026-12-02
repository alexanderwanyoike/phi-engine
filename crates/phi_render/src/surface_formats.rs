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
        Some(Self {
            surface,
            view: surface,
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
