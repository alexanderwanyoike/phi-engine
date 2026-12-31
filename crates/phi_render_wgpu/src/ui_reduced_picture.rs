use wgpu::util::DeviceExt;

use crate::engine_shaders::EngineShaders;
use crate::ui_reduced_text::reduced_resolution;

/// Puts pictures of reduced texts on a target with a linear filter. The atlas of glyphon has no
/// space between its glyphs, so a linear filter on the atlas would mix neighbour glyphs.
pub(crate) struct ReducedPicturePass {
    format: wgpu::TextureFormat,
    sampler: wgpu::Sampler,
    pipeline: wgpu::RenderPipeline,
}

/// The reduced texts of one layer with the same divisor, at the size of their glyph images.
pub(crate) struct ReducedPicture {
    /// The size of the target, not of the picture.
    pub(crate) target_size: (u32, u32),
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

impl ReducedPicturePass {
    pub(crate) fn new(
        device: &wgpu::Device,
        shaders: &EngineShaders,
        format: wgpu::TextureFormat,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_ui_reduced_text_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.ui_reduced_text.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_ui_reduced_text_pipeline"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            format,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("phi_ui_reduced_text"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            pipeline,
        }
    }

    /// An empty picture for texts with this divisor on a target of this size.
    pub(crate) fn picture(
        &self,
        device: &wgpu::Device,
        target_size: (u32, u32),
        divisor: u32,
    ) -> ReducedPicture {
        let size = reduced_resolution(target_size, divisor);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_ui_reduced_text_picture"),
            size: wgpu::Extent3d {
                width: size.width,
                height: size.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        // The size of the picture is rounded up, so its last pixels can be outside the target.
        let shown = |target: u32, picture: u32| target as f32 / (picture * divisor) as f32;
        // WebGL2 needs a uniform of a multiple of 16 bytes.
        let placement = [
            shown(target_size.0, size.width),
            shown(target_size.1, size.height),
            0.0,
            0.0,
        ];
        let placement = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_ui_reduced_text_placement"),
            contents: bytemuck::bytes_of(&placement),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_ui_reduced_text_bg"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: placement.as_entire_binding(),
                },
            ],
        });
        ReducedPicture {
            target_size,
            view,
            bind_group,
        }
    }

    pub(crate) fn draw(&self, picture: &ReducedPicture, rpass: &mut wgpu::RenderPass<'_>) {
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, &picture.bind_group, &[]);
        rpass.draw(0..3, 0..1);
    }
}

impl ReducedPicture {
    #[cfg(test)]
    pub(crate) fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// A pass that clears the picture, for the draw of its texts.
    pub(crate) fn begin<'a>(&self, encoder: &'a mut wgpu::CommandEncoder) -> wgpu::RenderPass<'a> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_ui_reduced_text_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }
}
