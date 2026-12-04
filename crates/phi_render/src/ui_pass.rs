use crate::engine_shaders::EngineShaders;
use phi_ui::{UiDrawList, UiFonts};

use crate::pipeline_catalog::{PipelineCatalog, PipelinePass};
use crate::ui_screen_uniform::UiScreenUniform;
use crate::ui_shape_instance::UiShapeInstance;
use crate::ui_target::UiTarget;
use crate::ui_text::UiText;
use crate::ui_text_error::UiTextError;
use crate::UiFrameDesc;

const FIRST_CAPACITY: usize = 64;

/// Draws the `UiDrawList` over the tonemapped picture, layer by layer: the shapes of a layer, then its text.
pub(crate) struct UiPass {
    pipeline: wgpu::RenderPipeline,
    screen_buf: wgpu::Buffer,
    screen_bg: wgpu::BindGroup,
    shape_buf: wgpu::Buffer,
    text: UiText,
}

impl UiPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        shaders: &EngineShaders,
        catalog: &mut PipelineCatalog,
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
        let pipeline = catalog.render_pipeline(
            PipelinePass::UiShapes,
            device,
            &wgpu::RenderPipelineDescriptor {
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
                        format: output_format,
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
            },
        );

        Self {
            pipeline,
            screen_buf,
            screen_bg,
            shape_buf: Self::create_shape_buf(device, FIRST_CAPACITY),
            text: UiText::new(device, queue, output_format),
        }
    }

    pub(crate) fn pipelines_made_during_play(&self) -> u64 {
        self.text.pipelines_made_during_play()
    }

    fn create_shape_buf(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_ui_shapes"),
            size: (capacity * std::mem::size_of::<UiShapeInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Records the pass into `encoder`. It loads the target and draws over it. The text needs
    /// the fonts. Without them the pass draws only the shapes, and text in the draw list is an
    /// error.
    pub(crate) fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        ui: &UiFrameDesc,
        fonts: Option<&mut UiFonts>,
        target: UiTarget<'_>,
    ) -> Result<(), UiTextError> {
        let draw_list = &ui.draw_list;
        let prepared = match fonts {
            Some(fonts) => self.text.prepare(device, queue, ui, fonts, target.size),
            None if draw_list.layers.iter().any(|layer| !layer.texts.is_empty()) => {
                Err(UiTextError::NoFonts)
            }
            None => Ok(()),
        };
        let drawn = self.draw(device, queue, encoder, draw_list, target);
        self.text.finish_frame();
        prepared.and(drawn.map_err(UiTextError::from))
    }

    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        draw_list: &UiDrawList,
        target: UiTarget<'_>,
    ) -> Result<(), glyphon::RenderError> {
        let mut shapes = Vec::new();
        let mut layer_ranges = Vec::with_capacity(draw_list.layers.len());
        for layer in &draw_list.layers {
            let start = shapes.len();
            shapes.extend(layer.shapes.iter().map(UiShapeInstance::from));
            layer_ranges.push(start..shapes.len());
        }
        let has_text = draw_list.layers.iter().any(|layer| !layer.texts.is_empty());
        if shapes.is_empty() && !has_text {
            return Ok(());
        }
        let capacity = self.shape_buf.size() as usize / std::mem::size_of::<UiShapeInstance>();
        if shapes.len() > capacity {
            self.shape_buf = Self::create_shape_buf(device, shapes.len().next_power_of_two());
        }
        queue.write_buffer(&self.shape_buf, 0, bytemuck::cast_slice(&shapes));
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
        for (layer, range) in layer_ranges.into_iter().enumerate() {
            if !range.is_empty() {
                // The text of the layer before changed the pipeline, so each layer sets it again.
                rpass.set_pipeline(&self.pipeline);
                rpass.set_bind_group(0, &self.screen_bg, &[]);
                rpass.set_vertex_buffer(0, self.shape_buf.slice(..));
                rpass.draw(0..6, range.start as u32..range.end as u32);
            }
            result = result.and(self.text.render(layer, &mut rpass));
        }
        result
    }
}
