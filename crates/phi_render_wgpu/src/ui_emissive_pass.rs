use phi_render::UiFrameDesc;
use phi_ui::UiFonts;

use crate::engine_shaders::EngineShaders;
use crate::ui_draw_set::UiDrawSet;
use crate::ui_pass::{RenderTextureColour, UiPass, UiSite};
use crate::ui_text_error::UiTextError;

const FIRST_CAPACITY: usize = 4;

/// Gives the text of the bloom layers its emissive value. Glyphon draws each glyph with an 8-bit
/// colour, so it cannot write a value above 1. For each emissive value other than 1, the pass
/// draws the texts with that value into the emissive picture, then adds the picture to the
/// scene `emissive - 1` times, or subtracts it `1 - emissive` times.
pub(crate) struct UiEmissivePass {
    site: UiSite,
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    add: wgpu::RenderPipeline,
    subtract: wgpu::RenderPipeline,
    factors: wgpu::Buffer,
    picture: Option<EmissivePicture>,
}

/// The picture that holds the colour times the coverage of the texts of one emissive value.
struct EmissivePicture {
    size: (u32, u32),
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

impl UiEmissivePass {
    /// Makes the pipelines and the text draw site in the scene `format` now, so the first
    /// emissive text gives no pipeline hitch.
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shaders: &EngineShaders,
        format: wgpu::TextureFormat,
        ui_pass: &mut UiPass,
    ) -> Self {
        // The site draws only text, so no render texture image goes through it.
        let site = ui_pass.add_site(
            device,
            queue,
            shaders,
            format,
            RenderTextureColour::ToneMapped,
        );
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_ui_emissive_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_ui_scene_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.ui_scene.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_ui_emissive_layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |operation| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("phi_ui_emissive_pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<f32>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![0 => Float32],
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::One,
                                operation,
                            },
                            alpha: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::Zero,
                                dst_factor: wgpu::BlendFactor::One,
                                operation: wgpu::BlendOperation::Add,
                            },
                        }),
                        write_mask: wgpu::ColorWrites::COLOR,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            site,
            format,
            add: pipeline(wgpu::BlendOperation::Add),
            subtract: pipeline(wgpu::BlendOperation::ReverseSubtract),
            layout,
            factors: Self::create_factors(device, FIRST_CAPACITY),
            picture: None,
        }
    }

    fn create_factors(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_ui_emissive_factors"),
            size: (capacity * std::mem::size_of::<f32>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Records the emissive part of the texts of the bloom layers into `scene`, which has the
    /// scene format and this size and already holds the bloom layers.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        ui_pass: &mut UiPass,
        ui: &UiFrameDesc,
        fonts: Option<&mut UiFonts>,
        scene: &wgpu::TextureView,
        size: (u32, u32),
    ) -> Result<(), UiTextError> {
        let (set, groups) = UiDrawSet::emissive_texts(ui);
        if groups.is_empty() {
            return Ok(());
        }
        let prepared = ui_pass.prepare_text(device, queue, self.site, &set, fonts, size);
        let factors: Vec<f32> = groups
            .iter()
            .map(|group| (group.emissive - 1.0).abs())
            .collect();
        let capacity = self.factors.size() as usize / std::mem::size_of::<f32>();
        if factors.len() > capacity {
            self.factors = Self::create_factors(device, factors.len().next_power_of_two());
        }
        queue.write_buffer(&self.factors, 0, bytemuck::cast_slice(&factors));
        // The pass makes the picture when a frame first has an emissive text, and again when
        // the size changes.
        if self
            .picture
            .as_ref()
            .is_none_or(|picture| picture.size != size)
        {
            self.picture = Some(EmissivePicture::new(
                device,
                &self.layout,
                self.format,
                size,
            ));
        }
        let picture = self.picture.as_ref().expect("the picture of this size");
        let mut drawn = Ok(());
        for (index, group) in groups.iter().enumerate() {
            drawn = drawn.and(ui_pass.draw_text(
                encoder,
                self.site,
                group.layers.clone(),
                &picture.view,
            ));
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_ui_emissive_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: scene,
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
            rpass.set_pipeline(if group.emissive > 1.0 {
                &self.add
            } else {
                &self.subtract
            });
            rpass.set_bind_group(0, &picture.bind_group, &[]);
            rpass.set_vertex_buffer(0, self.factors.slice(..));
            let instance = index as u32;
            rpass.draw(0..3, instance..instance + 1);
        }
        ui_pass.finish_text(self.site);
        prepared.and(drawn)
    }
}

impl EmissivePicture {
    fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
        size: (u32, u32),
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_ui_emissive_picture"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_ui_emissive_bg"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        Self {
            size,
            view,
            bind_group,
        }
    }
}
