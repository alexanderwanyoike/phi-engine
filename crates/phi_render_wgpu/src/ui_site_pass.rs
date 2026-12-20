use std::ops::Range;

use phi_ui::UiFonts;

use crate::engine_shaders::EngineShaders;
use crate::ui_batch::{UiBatches, UiRunKind};
use crate::ui_draw_set::UiDrawSet;
use crate::ui_image_pass::UiImagePass;
use crate::ui_images::UiImages;
use crate::ui_pass::RenderTextureColour;
use crate::ui_screen_uniform::UiScreenUniform;
use crate::ui_shape_instance::UiShapeInstance;
use crate::ui_target::UiTarget;
use crate::ui_text::UiText;
use crate::ui_text_error::UiTextError;

const FIRST_CAPACITY: usize = 64;

/// The pipelines, buffers and glyph atlas of one draw site of the interface pass, for its target
/// format. It draws a draw set layer by layer: the graphics of a layer, then its text.
pub(crate) struct UiSitePass {
    pub(crate) format: wgpu::TextureFormat,
    render_textures: RenderTextureColour,
    pipeline: wgpu::RenderPipeline,
    screen_buf: wgpu::Buffer,
    screen_bg: wgpu::BindGroup,
    shape_buf: wgpu::Buffer,
    text: UiText,
    images: UiImagePass,
}

impl UiSitePass {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        render_textures: RenderTextureColour,
        shaders: &EngineShaders,
        images: &UiImages,
        cache: &glyphon::Cache,
    ) -> Self {
        let screen_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_ui_screen"),
            size: std::mem::size_of::<UiScreenUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let screen_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_ui_screen_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let screen_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_ui_screen_bg"),
            layout: &screen_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: screen_buf.as_entire_binding(),
            }],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_ui_shapes_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.ui_shapes.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_ui_layout"),
            bind_group_layouts: &[Some(&screen_bgl)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_ui_shapes_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<UiShapeInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &UiShapeInstance::ATTRIBUTES,
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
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
            render_textures,
            pipeline,
            screen_buf,
            screen_bg,
            shape_buf: Self::create_shape_buf(device, FIRST_CAPACITY),
            text: UiText::new(device, queue, cache, format),
            images: UiImagePass::new(device, shaders, format, &screen_bgl, images),
        }
    }

    fn create_shape_buf(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_ui_shapes"),
            size: (capacity * std::mem::size_of::<UiShapeInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Shapes and uploads the glyphs of `set`. Without the fonts, text in the set is an error.
    pub(crate) fn prepare_text(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        set: &UiDrawSet<'_>,
        fonts: Option<&mut UiFonts>,
        size: (u32, u32),
    ) -> Result<(), UiTextError> {
        match fonts {
            Some(fonts) => self.text.prepare(device, queue, set, fonts, size),
            None => {
                self.text.invalidate();
                if set.has_text() {
                    Err(UiTextError::NoFonts)
                } else {
                    Ok(())
                }
            }
        }
    }

    /// Records the draw of `set` into `encoder`, with the text that `prepare_text` made ready.
    pub(crate) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        set: &UiDrawSet<'_>,
        target: UiTarget<'_>,
        images: &UiImages,
    ) -> Result<(), UiTextError> {
        let drawn = self.record(device, queue, encoder, set, target, images);
        self.text.finish_frame();
        if drawn.is_err() {
            self.text.invalidate();
        }
        drawn.map_err(UiTextError::from)
    }

    /// Records a draw that clears `view` to transparent black and draws only the text of these
    /// layers of the set that `prepare_text` made ready.
    pub(crate) fn draw_text(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        layers: Range<usize>,
        view: &wgpu::TextureView,
    ) -> Result<(), UiTextError> {
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_ui_text_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        });
        let mut drawn = Ok(());
        for layer in layers {
            drawn = drawn.and(self.text.render(layer, &mut rpass));
        }
        if drawn.is_err() {
            self.text.invalidate();
        }
        drawn.map_err(UiTextError::from)
    }

    /// Ends the text draws of this frame, after the last `draw_text`.
    pub(crate) fn finish_text(&mut self) {
        self.text.finish_frame();
    }

    fn record(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        set: &UiDrawSet<'_>,
        target: UiTarget<'_>,
        images: &UiImages,
    ) -> Result<(), glyphon::RenderError> {
        let batch = UiBatches::new(set, self.render_textures);
        if batch.is_empty() && !set.has_text() {
            return Ok(());
        }
        let capacity = self.shape_buf.size() as usize / std::mem::size_of::<UiShapeInstance>();
        if batch.shapes.len() > capacity {
            self.shape_buf = Self::create_shape_buf(device, batch.shapes.len().next_power_of_two());
        }
        if !batch.shapes.is_empty() {
            queue.write_buffer(&self.shape_buf, 0, bytemuck::cast_slice(&batch.shapes));
        }
        self.images.write_instances(device, queue, &batch.images);
        queue.write_buffer(
            &self.screen_buf,
            0,
            bytemuck::bytes_of(&UiScreenUniform::new(target.size)),
        );

        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_ui_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let mut result = Ok(());
        for (layer, runs) in batch.layers.into_iter().enumerate() {
            for run in runs {
                match run.kind {
                    UiRunKind::Shapes => {
                        rpass.set_pipeline(&self.pipeline);
                        rpass.set_bind_group(0, &self.screen_bg, &[]);
                        rpass.set_vertex_buffer(0, self.shape_buf.slice(..));
                        rpass.draw(0..6, run.instances);
                    }
                    UiRunKind::Image(link) => {
                        self.images
                            .draw(&mut rpass, &self.screen_bg, images, link, run.instances)
                    }
                }
            }
            result = result.and(self.text.render(layer, &mut rpass));
        }
        result
    }
}
