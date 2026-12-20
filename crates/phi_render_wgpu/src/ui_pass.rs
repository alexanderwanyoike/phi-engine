use crate::engine_shaders::EngineShaders;
use crate::frame_textures::FrameTextures;
use crate::tonemap_bindings::TonemapBindings;
use crate::ui_batch::{UiBatches, UiRunKind};
use crate::ui_image_pass::UiImagePass;
use crate::RenderError;
use phi_ui::UiFonts;

use crate::ui_screen_uniform::UiScreenUniform;
use crate::ui_shape_instance::UiShapeInstance;
use crate::ui_target::UiTarget;
use crate::ui_text::UiText;
use crate::ui_text_error::UiTextError;
use phi_render::{FrameDesc, UiFrameDesc};

const FIRST_CAPACITY: usize = 64;

/// Draws the `UiDrawList` over the tonemapped picture, layer by layer: the graphics of a layer, then its text.
pub(crate) struct UiPass {
    pipeline: wgpu::RenderPipeline,
    screen_buf: wgpu::Buffer,
    screen_bg: wgpu::BindGroup,
    shape_buf: wgpu::Buffer,
    text: UiText,
    images: UiImagePass,
}

impl UiPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        shaders: &EngineShaders,
        tonemap: &TonemapBindings,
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
        });

        Self {
            pipeline,
            screen_buf,
            screen_bg,
            shape_buf: Self::create_shape_buf(device, FIRST_CAPACITY),
            text: UiText::new(device, queue, output_format),
            images: UiImagePass::new(device, shaders, output_format, &screen_bgl, tonemap),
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

    pub(crate) fn prepare_images(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
    ) -> Result<(), RenderError> {
        self.images.prepare(device, queue, frame, textures)
    }

    /// Records the pass into `encoder`. It loads the target and draws over it. The text needs
    /// the fonts. Without them the pass draws only graphics, and text in the draw list is an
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
        let prepared = match fonts {
            Some(fonts) => self.text.prepare(device, queue, ui, fonts, target.size),
            None => {
                self.text.invalidate();
                if ui.layers().any(|(layer, _)| !layer.texts.is_empty()) {
                    Err(UiTextError::NoFonts)
                } else {
                    Ok(())
                }
            }
        };
        let drawn = self.draw(device, queue, encoder, ui, target);
        self.text.finish_frame();
        if drawn.is_err() {
            self.text.invalidate();
        }
        prepared.and(drawn.map_err(UiTextError::from))
    }

    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        ui: &UiFrameDesc,
        target: UiTarget<'_>,
    ) -> Result<(), glyphon::RenderError> {
        let batch = UiBatches::new(ui);
        let has_text = ui.layers().any(|(layer, _)| !layer.texts.is_empty());
        if batch.is_empty() && !has_text {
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
                            .draw(&mut rpass, &self.screen_bg, link, run.instances)
                    }
                }
            }
            result = result.and(self.text.render(layer, &mut rpass));
        }
        result
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use phi_render::RenderLevel;
    use phi_ui::{DrawLayer, ElementId, ShapeKind, UiColor, UiGraphic, UiRect, UiShape};

    use super::*;
    use crate::readback::Readback;
    use crate::ui_draw_set::UiDrawSet;

    const WIDTH: u32 = 16;
    const HEIGHT: u32 = 4;

    /// A layer with one rectangle, 8 pixels wide, from `x` to the bottom of the target.
    fn rect_layer(id: u32, x: f32, color: UiColor) -> DrawLayer {
        DrawLayer {
            layer: ElementId(id),
            order: id as i32,
            graphics: vec![UiGraphic::Shape(UiShape {
                kind: ShapeKind::Rect,
                rect: UiRect::new(x, 0.0, 8.0, HEIGHT as f32),
                color,
                corner_radius: 0.0,
            })],
            texts: Vec::new(),
        }
    }

    fn device() -> (wgpu::Device, wgpu::Queue) {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Full))
            .expect("Full capabilities");
        pollster::block_on(
            adapter.request_device(&crate::gpu::device_descriptor("ui_pass_test", &caps)),
        )
        .expect("headless GPU device")
    }

    #[test]
    fn a_draw_set_of_the_second_of_two_layers_draws_only_its_pixels_into_a_half_float_target() {
        let (device, queue) = device();
        let shaders = EngineShaders::for_level(RenderLevel::Full).expect("the Full shaders");
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let tonemap = TonemapBindings::new(&device, &queue, &uniform, &sampler);
        let format = wgpu::TextureFormat::Rgba16Float;
        let mut pass = UiPass::new(&device, &queue, &[format], &shaders, &tonemap);
        let mut ui = UiFrameDesc::default();
        ui.draw_list.layers = vec![
            rect_layer(1, 0.0, UiColor::hex(0xff0000)),
            rect_layer(2, 8.0, UiColor::hex(0x00ff00)),
        ];
        let mut set = UiDrawSet::all(&ui);
        set.layers.remove(0);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let target = UiTarget {
            view: &view,
            size: (WIDTH, HEIGHT),
            format,
        };
        pass.render(&device, &queue, &mut encoder, &set, None, target)
            .expect("the draw set draws");
        let readback = Readback::copy_texels(&device, &mut encoder, &texture);
        queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        readback.read_raw(move |bytes| sender.send(bytes).unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let bytes = receiver.recv().unwrap().unwrap();
        let pixels: Vec<[f32; 4]> = bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|pixel| {
                std::array::from_fn(|channel| {
                    half::f16::from_le_bytes([pixel[channel * 2], pixel[channel * 2 + 1]]).to_f32()
                })
            })
            .collect();

        for (index, pixel) in pixels.iter().enumerate() {
            let x = index as u32 % WIDTH;
            // The pixels next to an edge of a rectangle can have a part of its colour.
            if x < 6 {
                assert_eq!(*pixel, [0.0; 4], "the first layer drew pixel {x}");
            } else if (10..14).contains(&x) {
                assert_eq!(
                    *pixel,
                    [0.0, 1.0, 0.0, 1.0],
                    "pixel {x} of the second layer"
                );
            }
        }
    }
}
