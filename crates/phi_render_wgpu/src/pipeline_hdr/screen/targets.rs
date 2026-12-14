#[derive(Default)]
pub(super) struct StageTargets {
    views: Vec<wgpu::TextureView>,
    key: Option<((u32, u32), wgpu::TextureFormat)>,
}

impl StageTargets {
    pub fn resize(
        &mut self,
        device: &wgpu::Device,
        size: (u32, u32),
        format: wgpu::TextureFormat,
        count: usize,
    ) {
        if self.key != Some((size, format)) {
            self.views.clear();
            self.key = Some((size, format));
        }
        self.views.resize_with(count, || {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("phi_screen_colour"),
                    size: wgpu::Extent3d {
                        width: size.0,
                        height: size.1,
                        depth_or_array_layers: 1,
                    },
                    format,
                    dimension: wgpu::TextureDimension::D2,
                    mip_level_count: 1,
                    sample_count: 1,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        });
    }

    // The last draw writes the existing target. Choose the first texture by parity.
    // Bevy 0.20 FullscreenMaterial (MIT or Apache 2.0) uses the same alternating targets.
    pub fn input<'a>(
        &'a self,
        remaining: usize,
        output: &'a wgpu::TextureView,
    ) -> &'a wgpu::TextureView {
        if remaining == 0 || self.views.is_empty() {
            return output;
        }
        self.views.get((remaining - 1) % 2).unwrap_or(output)
    }
}
