use phi_render::UiFrameDesc;
use phi_ui::{UiFonts, UiRect};

use crate::engine_shaders::EngineShaders;
use crate::ui_draw_set::{UiDrawSet, UiEmissiveGroup};
use crate::ui_pass::{RenderTextureColour, UiPass, UiSite};
use crate::ui_target::UiTarget;
use crate::ui_text_error::UiTextError;

const FIRST_CAPACITY: usize = 4;

/// Draws the bloom layers into the scene, then gives their text its emissive value. Glyphon draws
/// each glyph with an 8-bit colour, so it cannot write a value above 1. For each emissive value
/// other than 1, the pass draws the texts with that value into the emissive picture, then adds
/// the picture to the scene `emissive - 1` times, or subtracts it `1 - emissive` times. Both
/// steps clear and draw only inside the bounds of the texts with that value. The bloom layers
/// and the emissive texts use one draw site, so they share one glyph atlas.
pub(crate) struct UiScenePass {
    site: UiSite,
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    add: wgpu::RenderPipeline,
    subtract: wgpu::RenderPipeline,
    /// Clears the emissive picture inside a scissor rectangle, which a load operation cannot.
    clear: wgpu::RenderPipeline,
    factors: wgpu::Buffer,
    picture: Option<EmissivePicture>,
}

/// The picture that holds the colour times the coverage of the texts of one emissive value.
struct EmissivePicture {
    size: (u32, u32),
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

impl UiScenePass {
    /// Makes the draw site and the pipelines in the scene `format` now, so the first bloom
    /// layer and the first emissive text give no pipeline hitch.
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shaders: &EngineShaders,
        format: wgpu::TextureFormat,
        render_textures: RenderTextureColour,
        ui_pass: &mut UiPass,
    ) -> Self {
        let site = ui_pass.add_site(device, queue, shaders, format, render_textures);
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
        let clear_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_ui_emissive_clear_layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        let pipeline = |layout: &wgpu::PipelineLayout,
                        entry_point: &str,
                        blend: Option<wgpu::BlendState>,
                        write_mask: wgpu::ColorWrites| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("phi_ui_emissive_pipeline"),
                layout: Some(layout),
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
                    entry_point: Some(entry_point),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask,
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
        let add_to_colour = |operation| {
            Some(wgpu::BlendState {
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
            })
        };
        let colour = wgpu::ColorWrites::COLOR;
        Self {
            site,
            format,
            add: pipeline(
                &pipeline_layout,
                "fs_main",
                add_to_colour(wgpu::BlendOperation::Add),
                colour,
            ),
            subtract: pipeline(
                &pipeline_layout,
                "fs_main",
                add_to_colour(wgpu::BlendOperation::ReverseSubtract),
                colour,
            ),
            clear: pipeline(&clear_layout, "fs_clear", None, wgpu::ColorWrites::ALL),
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

    /// Records the draw of the bloom layers of `ui` into `scene`, which has the scene format and
    /// this size, and then the emissive part of their texts.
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
        let bloom = UiDrawSet::bloom_layers(ui);
        let (emissive, groups) = UiDrawSet::emissive_texts(ui);
        let first_emissive = bloom.layers.len();
        // One preparation for both draws, so the emissive texts use the glyphs of the bloom
        // layers in the atlas.
        let prepared_set = UiDrawSet {
            layers: bloom
                .layers
                .iter()
                .cloned()
                .chain(emissive.layers)
                .collect(),
        };
        let prepared = ui_pass.prepare_text(device, queue, self.site, &prepared_set, fonts, size);
        let target = UiTarget {
            view: scene,
            size,
            site: self.site,
            format: self.format,
        };
        let drawn = ui_pass.draw(device, queue, encoder, &bloom, target);
        let emissive_drawn = self.add_emissive(
            device,
            queue,
            encoder,
            ui_pass,
            &groups,
            first_emissive,
            scene,
            size,
        );
        ui_pass.finish_text(self.site);
        prepared.and(drawn).and(emissive_drawn)
    }

    /// Records the emissive part of each group of texts. The layers of each group start at
    /// `first` in the prepared set.
    #[allow(clippy::too_many_arguments)]
    fn add_emissive(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        ui_pass: &mut UiPass,
        groups: &[UiEmissiveGroup],
        first: usize,
        scene: &wgpu::TextureView,
        size: (u32, u32),
    ) -> Result<(), UiTextError> {
        if groups.is_empty() {
            return Ok(());
        }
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
            let Some(scissor) = Scissor::of(group.bounds, size) else {
                continue;
            };
            let instance = index as u32;
            {
                let mut rpass = load_pass(encoder, "phi_ui_emissive_text_pass", &picture.view);
                scissor.set(&mut rpass);
                rpass.set_pipeline(&self.clear);
                rpass.set_vertex_buffer(0, self.factors.slice(..));
                rpass.draw(0..3, instance..instance + 1);
                let layers = first + group.layers.start..first + group.layers.end;
                drawn = drawn.and(ui_pass.draw_text(self.site, layers, &mut rpass));
            }
            let mut rpass = load_pass(encoder, "phi_ui_emissive_pass", scene);
            scissor.set(&mut rpass);
            rpass.set_pipeline(if group.emissive > 1.0 {
                &self.add
            } else {
                &self.subtract
            });
            rpass.set_bind_group(0, &picture.bind_group, &[]);
            rpass.set_vertex_buffer(0, self.factors.slice(..));
            rpass.draw(0..3, instance..instance + 1);
        }
        drawn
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

fn load_pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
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
    })
}

/// The whole pixels of the target that a rectangle covers.
#[derive(Clone, Copy)]
struct Scissor {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl Scissor {
    /// The pixels of `rect` in a target of this size, or none if it is outside the target.
    fn of(rect: UiRect, (width, height): (u32, u32)) -> Option<Self> {
        let clamp = |value: f32, max: u32| value.clamp(0.0, max as f32) as u32;
        let (left, top) = (clamp(rect.x.floor(), width), clamp(rect.y.floor(), height));
        let right = clamp((rect.x + rect.width).ceil(), width);
        let bottom = clamp((rect.y + rect.height).ceil(), height);
        (right > left && bottom > top).then_some(Self {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        })
    }

    fn set(self, rpass: &mut wgpu::RenderPass<'_>) {
        rpass.set_scissor_rect(self.x, self.y, self.width, self.height);
    }
}
