use std::num::NonZeroU64;

use phi_render::{FrameDesc, Msaa};
use phi_scene::{ParticleBlend, ParticleInstance, ParticleLook};
use wgpu::util::DeviceExt;

use crate::engine_shaders::EngineShaders;
use crate::frame_textures::FrameTextures;
use crate::particle_batch::{ParticleBatch, ParticleDrawUniform, DRAW_STRIDE};
use crate::pass_3d::DEPTH_FORMAT;
use crate::sampled_pipeline::SampledPipeline;
use crate::texture_2d_bindings::Texture2DBindings;
use crate::RenderError;

const ADD_BLENDING: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
    0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4
];

/// Draws the particles of the frame. All instances go in one vertex buffer, and each emitter is
/// one instanced draw over its range, as in bevy_firework 0.10.0 `src/render.rs` (MIT or
/// Apache-2.0, see THIRD_PARTY.md). The groups are the 4 of WebGL2: the view, the tone map of
/// Standard, the image, and the draw uniform.
pub(crate) struct ParticlePass {
    add: SampledPipeline,
    alpha: SampledPipeline,
    view: wgpu::BindGroup,
    images: Texture2DBindings,
    white: wgpu::BindGroup,
    draw_layout: wgpu::BindGroupLayout,
    draw_buffer: wgpu::Buffer,
    draw_group: wgpu::BindGroup,
    instances: wgpu::Buffer,
}

impl ParticlePass {
    /// `scene` is the `Scene3DUniform` buffer of the main view. `forward` is the tone map
    /// layout of Standard.
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shaders: &EngineShaders,
        scene: &wgpu::Buffer,
        forward: Option<&wgpu::BindGroupLayout>,
        format: wgpu::TextureFormat,
        msaa4_available: bool,
    ) -> Self {
        let view_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_particle_view_layout"),
            entries: &[uniform_entry(wgpu::ShaderStages::VERTEX, false)],
        });
        let view = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_particle_view"),
            layout: &view_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: scene.as_entire_binding(),
            }],
        });
        let draw_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_particle_draw_layout"),
            entries: &[uniform_entry(wgpu::ShaderStages::FRAGMENT, true)],
        });
        let images = Texture2DBindings::new(device);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_particle_layout"),
            bind_group_layouts: &[
                Some(&view_layout),
                forward,
                Some(&images.layout),
                Some(&draw_layout),
            ],
            immediate_size: 0,
        });
        let draw_buffer = draw_buffer(device, 1);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_particle_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.particle.into()),
        });
        let pipeline = |blend| pipeline(device, &shader, &layout, format, blend, msaa4_available);
        Self {
            add: pipeline(ParticleBlend::Add),
            alpha: pipeline(ParticleBlend::Alpha),
            view,
            white: white_group(device, queue, &images.layout),
            images,
            draw_group: draw_group(device, &draw_layout, &draw_buffer),
            draw_layout,
            draw_buffer,
            instances: instance_buffer(device, 1),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
    ) -> Result<ParticleBatch, RenderError> {
        let batch = ParticleBatch::new(&frame.particles, &frame.camera_3d);
        if batch.is_empty() {
            return Ok(batch);
        }
        self.write_instances(device, queue, &frame.particles.draws.instances);
        self.write_uniforms(device, queue, &batch);
        let keys = || {
            batch.draws.iter().filter_map(|draw| match draw.look {
                ParticleLook::Shape(_) => None,
                ParticleLook::Image(link, filter) => Some((link, filter)),
            })
        };
        self.images.prepare(device, queue, frame, textures, keys)?;
        Ok(batch)
    }

    /// Draws the given draws of the batch, and tells if the range has a draw.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        batch: &ParticleBatch,
        draws: std::ops::Range<usize>,
        forward: Option<&wgpu::BindGroup>,
        samples: Msaa,
    ) -> bool {
        if draws.is_empty() {
            return false;
        }
        rpass.set_bind_group(0, &self.view, &[]);
        if let Some(forward) = forward {
            rpass.set_bind_group(1, forward, &[]);
        }
        rpass.set_vertex_buffer(0, self.instances.slice(..));
        for (slot, draw) in batch
            .draws
            .iter()
            .enumerate()
            .take(draws.end)
            .skip(draws.start)
        {
            let image = match draw.look {
                ParticleLook::Shape(_) => &self.white,
                ParticleLook::Image(link, filter) => match self.images.get(link, filter) {
                    Some(group) => group,
                    None => continue,
                },
            };
            let offset = u32::try_from(slot * DRAW_STRIDE).expect("the draw offset fits in a u32");
            let pipeline = match draw.blend {
                ParticleBlend::Add => &self.add,
                ParticleBlend::Alpha => &self.alpha,
            };
            rpass.set_pipeline(pipeline.for_samples(samples));
            rpass.set_bind_group(2, image, &[]);
            rpass.set_bind_group(3, &self.draw_group, &[offset]);
            rpass.draw(0..6, draw.instances.clone());
        }
        true
    }

    fn write_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[ParticleInstance],
    ) {
        let capacity = self.instances.size() as usize / size_of::<ParticleInstance>();
        if instances.len() > capacity {
            self.instances = instance_buffer(device, instances.len().next_power_of_two());
        }
        queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(instances));
    }

    fn write_uniforms(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        batch: &ParticleBatch,
    ) {
        let slots = self.draw_buffer.size() as usize / DRAW_STRIDE;
        if batch.uniforms.len() > slots {
            self.draw_buffer = draw_buffer(device, batch.uniforms.len().next_power_of_two());
            self.draw_group = draw_group(device, &self.draw_layout, &self.draw_buffer);
        }
        queue.write_buffer(&self.draw_buffer, 0, &batch.uniform_bytes());
    }
}

fn uniform_entry(visibility: wgpu::ShaderStages, dynamic: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: dynamic.then(uniform_size),
        },
        count: None,
    }
}

fn uniform_size() -> NonZeroU64 {
    NonZeroU64::new(size_of::<ParticleDrawUniform>() as u64).expect("the uniform has a size")
}

fn draw_buffer(device: &wgpu::Device, slots: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("phi_particle_draws"),
        size: (slots * DRAW_STRIDE) as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn draw_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_particle_draw"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: 0,
                size: Some(uniform_size()),
            }),
        }],
    })
}

fn instance_buffer(device: &wgpu::Device, count: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("phi_particle_instances"),
        size: (count * size_of::<ParticleInstance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// A shape binds a white texture, so shapes and images use one pipeline.
fn white_group(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::BindGroup {
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("phi_particle_white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &[255; 4],
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("phi_particle_white"),
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_particle_white"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    blend: ParticleBlend,
    msaa4_available: bool,
) -> SampledPipeline {
    let (label, fragment, blend) = match blend {
        ParticleBlend::Add => ("phi_particle_add_pipeline", "fs_main", ADD_BLENDING),
        ParticleBlend::Alpha => (
            "phi_particle_alpha_pipeline",
            "fs_alpha",
            wgpu::BlendState::ALPHA_BLENDING,
        ),
    };
    SampledPipeline::new(
        device,
        wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<ParticleInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &INSTANCE_ATTRIBUTES,
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fragment),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
        msaa4_available,
    )
}
