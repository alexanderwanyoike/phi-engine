use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_ui::UiDrawList;

use crate::ui_shape_instance::UiShapeInstance;

const FIRST_CAPACITY: usize = 64;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ScreenUniform {
    size: [f32; 2],
    _pad: [f32; 2],
}

/// Draws the `UiDrawList` over the tonemapped picture, layer by layer.
pub(crate) struct UiPass {
    pipeline: wgpu::RenderPipeline,
    screen_buf: wgpu::Buffer,
    screen_bg: wgpu::BindGroup,
    shape_buf: wgpu::Buffer,
    capacity: usize,
}

impl UiPass {
    pub(crate) fn new(device: &wgpu::Device, output_format: wgpu::TextureFormat) -> Self {
        let screen_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_ui_screen"),
            size: std::mem::size_of::<ScreenUniform>() as u64,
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
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui_shapes.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_ui_layout"),
            bind_group_layouts: &[&screen_bgl],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_ui_shapes_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<UiShapeInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &UiShapeInstance::ATTRIBUTES,
                }],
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
            multiview: None,
            cache: None,
        });

        Self {
            pipeline,
            screen_buf,
            screen_bg,
            shape_buf: Self::create_shape_buf(device, FIRST_CAPACITY),
            capacity: FIRST_CAPACITY,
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

    /// Records the pass into `encoder`. It loads `output_view` and draws over it.
    pub(crate) fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        draw_list: &UiDrawList,
        output_view: &wgpu::TextureView,
        size: (u32, u32),
    ) {
        let mut shapes = Vec::new();
        let mut layer_ranges = Vec::with_capacity(draw_list.layers.len());
        for layer in &draw_list.layers {
            let start = shapes.len();
            shapes.extend(layer.shapes.iter().map(UiShapeInstance::from));
            layer_ranges.push(start..shapes.len());
        }
        if shapes.is_empty() {
            return;
        }
        if shapes.len() > self.capacity {
            self.capacity = shapes.len().next_power_of_two();
            self.shape_buf = Self::create_shape_buf(device, self.capacity);
        }
        queue.write_buffer(&self.shape_buf, 0, bytemuck::cast_slice(&shapes));
        queue.write_buffer(
            &self.screen_buf,
            0,
            bytemuck::bytes_of(&ScreenUniform {
                size: [size.0 as f32, size.1 as f32],
                _pad: [0.0; 2],
            }),
        );

        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_ui_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, &self.screen_bg, &[]);
        rpass.set_vertex_buffer(0, self.shape_buf.slice(..));
        for range in layer_ranges {
            draw_shapes(&mut rpass, range);
            // The text of the layer comes here, after its shapes and before the next layer.
        }
    }
}

fn draw_shapes(rpass: &mut wgpu::RenderPass<'_>, range: Range<usize>) {
    if !range.is_empty() {
        rpass.draw(0..6, range.start as u32..range.end as u32);
    }
}
