use phi_render::Msaa;

use super::DEPTH_FORMAT;

pub(super) struct SceneAttachments {
    pub(super) sample_depth: bool,
    pub(super) samples: Msaa,
    pub(super) depth: wgpu::TextureView,
    multisample: Option<wgpu::TextureView>,
}

impl SceneAttachments {
    pub(super) fn new(
        device: &wgpu::Device,
        size: (u32, u32),
        format: wgpu::TextureFormat,
        samples: Msaa,
        sample_depth: bool,
    ) -> Self {
        let texture = |label, format| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: size.0,
                        height: size.1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: u32::from(samples),
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: if sample_depth && format == DEPTH_FORMAT {
                        wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::TEXTURE_BINDING
                    } else {
                        wgpu::TextureUsages::RENDER_ATTACHMENT
                    },
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        // Bevy 0.18.1, view/mod.rs (MIT or Apache-2.0). The scene has a multisampled
        // attachment only when it needs a hardware resolve into the main texture.
        Self {
            samples,
            sample_depth,
            depth: texture("phi_depth_3d", DEPTH_FORMAT),
            multisample: (samples == Msaa::X4).then(|| texture("phi_scene_msaa", format)),
        }
    }

    pub(super) fn color<'a>(
        &'a self,
        resolved: &'a wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
        last_scene_pass: bool,
    ) -> wgpu::RenderPassColorAttachment<'a> {
        wgpu::RenderPassColorAttachment {
            view: self.multisample.as_ref().unwrap_or(resolved),
            depth_slice: None,
            resolve_target: self
                .multisample
                .as_ref()
                .filter(|_| last_scene_pass)
                .map(|_| resolved),
            ops: wgpu::Operations {
                load,
                store: if self.multisample.is_some() && last_scene_pass {
                    wgpu::StoreOp::Discard
                } else {
                    wgpu::StoreOp::Store
                },
            },
        }
    }
}
