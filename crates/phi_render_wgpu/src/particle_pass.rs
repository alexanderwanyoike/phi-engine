use std::collections::HashMap;
use std::num::NonZeroU64;

use phi_core::Entity;
use phi_render::{FrameDesc, Msaa};
use phi_scene::{ParticleBlend, ParticleInstance, ParticleLook};
use wgpu::util::DeviceExt;

use crate::engine_shaders::EngineShaders;
use crate::frame_textures::FrameTextures;
use crate::particle_batch::{ParticleBatch, ParticleDrawUniform, DRAW_STRIDE};
use crate::pass_3d::{Pass3D, DEPTH_FORMAT};
use crate::prepared_particles::PreparedParticles;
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
    pipelines: BlendPipelines,
    /// The pipelines for the format of render textures, when it is not the scene format.
    texture_pipelines: Option<BlendPipelines>,
    /// The 2D pipelines bind the `Camera2DResources` group as the view group.
    pipelines_2d: BlendPipelines,
    /// The 2D pipelines for render textures, when they differ from the main 2D pipelines.
    texture_pipelines_2d: Option<BlendPipelines>,
    view_layout: wgpu::BindGroupLayout,
    view: wgpu::BindGroup,
    /// The view group of each 3D texture view, with the scene buffer that it binds.
    texture_views: HashMap<Entity, (wgpu::Buffer, wgpu::BindGroup)>,
    images: Texture2DBindings,
    white: wgpu::BindGroup,
    draw_layout: wgpu::BindGroupLayout,
    draw_buffer: wgpu::Buffer,
    draw_group: wgpu::BindGroup,
    instances: wgpu::Buffer,
}

/// The buffer and layouts that the particle pipelines bind.
pub(crate) struct ParticleLayouts<'a> {
    /// The `Scene3DUniform` buffer of the main view.
    pub(crate) scene: &'a wgpu::Buffer,
    pub(crate) camera_2d: &'a wgpu::BindGroupLayout,
    /// The tone map layout of Standard. Texture views use the same layout.
    pub(crate) forward: Option<&'a wgpu::BindGroupLayout>,
}

impl ParticlePass {
    /// `depth_2d` is the depth state of the main 2D draws. Standard draws 2D in the 3D pass,
    /// so it has a depth target there.
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shaders: &EngineShaders,
        layouts: ParticleLayouts<'_>,
        format: wgpu::TextureFormat,
        depth_2d: Option<wgpu::DepthStencilState>,
        msaa4_available: bool,
    ) -> Self {
        let ParticleLayouts {
            scene,
            camera_2d,
            forward,
        } = layouts;
        let view_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_particle_view_layout"),
            entries: &[uniform_entry(wgpu::ShaderStages::VERTEX_FRAGMENT, false)],
        });
        let view = view_group(device, &view_layout, scene);
        let draw_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_particle_draw_layout"),
            entries: &[uniform_entry(wgpu::ShaderStages::VERTEX_FRAGMENT, true)],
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
        let layout_2d = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_particle_2d_layout"),
            bind_group_layouts: &[
                Some(camera_2d),
                forward,
                Some(&images.layout),
                Some(&draw_layout),
            ],
            immediate_size: 0,
        });
        let draw_buffer = draw_buffer(device, 1);
        let shader = |label, source: &str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        };
        let shader_3d = shader("phi_particle_shader", shaders.particle);
        let shader_2d = shader("phi_particle_2d_shader", shaders.particle_2d);
        let depth_3d = Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        });
        let pipelines =
            |shader, layout, format, depth: Option<wgpu::DepthStencilState>, msaa| BlendPipelines {
                add: pipeline(
                    device,
                    PipelineShader { shader, layout },
                    format,
                    ParticleBlend::Add,
                    depth.clone(),
                    msaa,
                ),
                alpha: pipeline(
                    device,
                    PipelineShader { shader, layout },
                    format,
                    ParticleBlend::Alpha,
                    depth,
                    msaa,
                ),
            };
        let texture_format = crate::render_texture_targets::format(shaders.level);
        let texture_2d = texture_format != format || depth_2d.is_some();
        Self {
            pipelines: pipelines(
                &shader_3d,
                &layout,
                format,
                depth_3d.clone(),
                msaa4_available,
            ),
            texture_pipelines: (texture_format != format)
                .then(|| pipelines(&shader_3d, &layout, texture_format, depth_3d, false)),
            pipelines_2d: pipelines(&shader_2d, &layout_2d, format, depth_2d, msaa4_available),
            texture_pipelines_2d: texture_2d
                .then(|| pipelines(&shader_2d, &layout_2d, texture_format, None, false)),
            view_layout,
            view,
            texture_views: HashMap::new(),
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
    ) -> Result<PreparedParticles, RenderError> {
        let prepared = PreparedParticles::new(frame);
        if prepared.is_empty() {
            return Ok(prepared);
        }
        self.write_instances(
            device,
            queue,
            &[&frame.particles.draws.instances, &prepared.copies],
        );
        self.write_uniforms(device, queue, &prepared.uniform_bytes());
        let keys = || {
            prepared
                .batches()
                .flat_map(|batch| &batch.draws)
                .filter_map(|draw| match draw.look {
                    ParticleLook::Shape(_) => None,
                    ParticleLook::Image(link, filter) => Some((link, filter)),
                })
        };
        self.images.prepare(device, queue, frame, textures, keys)?;
        Ok(prepared)
    }

    /// Binds the scene buffer of each 3D texture view. `Pass3D` makes these buffers in its
    /// `prepare`, after the particle `prepare`.
    pub(crate) fn bind_texture_views(
        &mut self,
        device: &wgpu::Device,
        pass_3d: &Pass3D,
        prepared: &PreparedParticles,
    ) {
        self.texture_views
            .retain(|entity, _| prepared.textures.contains_key(entity));
        for &entity in prepared.textures.keys() {
            let Some(buffer) = pass_3d.texture_scene_buffer(entity) else {
                continue;
            };
            if self
                .texture_views
                .get(&entity)
                .is_none_or(|(bound, _)| bound != buffer)
            {
                let group = view_group(device, &self.view_layout, buffer);
                self.texture_views.insert(entity, (buffer.clone(), group));
            }
        }
    }

    /// Draws the given draws of the main batch, and tells if the range has a draw.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        batch: &ParticleBatch,
        draws: std::ops::Range<usize>,
        forward: Option<&wgpu::BindGroup>,
        samples: Msaa,
    ) -> bool {
        let view = ViewTarget {
            group: &self.view,
            pipelines: &self.pipelines,
            samples,
        };
        self.draw_view(rpass, view, batch, draws, forward)
    }

    /// Draws the given draws of the batch of a 3D texture view, and tells if the range has a
    /// draw.
    pub(crate) fn draw_texture(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        entity: Entity,
        batch: &ParticleBatch,
        draws: std::ops::Range<usize>,
        forward: Option<&wgpu::BindGroup>,
    ) -> bool {
        let Some((_, group)) = self.texture_views.get(&entity) else {
            return false;
        };
        let view = ViewTarget {
            group,
            pipelines: self.texture_pipelines.as_ref().unwrap_or(&self.pipelines),
            samples: Msaa::Off,
        };
        self.draw_view(rpass, view, batch, draws, forward)
    }

    /// Draws the given draws of a 2D batch in the main view, and tells if the range has a
    /// draw. `camera` is the `Camera2DResources` group of the view.
    pub(crate) fn draw_2d(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        camera: &wgpu::BindGroup,
        batch: &ParticleBatch,
        draws: std::ops::Range<usize>,
        forward: Option<&wgpu::BindGroup>,
        samples: Msaa,
    ) -> bool {
        let view = ViewTarget {
            group: camera,
            pipelines: &self.pipelines_2d,
            samples,
        };
        self.draw_view(rpass, view, batch, draws, forward)
    }

    /// Draws the given draws of the batch of a 2D texture view, and tells if the range has a
    /// draw. `camera` is the `Camera2DResources` group of the view.
    pub(crate) fn draw_texture_2d(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        camera: &wgpu::BindGroup,
        batch: &ParticleBatch,
        draws: std::ops::Range<usize>,
        forward: Option<&wgpu::BindGroup>,
    ) -> bool {
        let view = ViewTarget {
            group: camera,
            pipelines: self
                .texture_pipelines_2d
                .as_ref()
                .unwrap_or(&self.pipelines_2d),
            samples: Msaa::Off,
        };
        self.draw_view(rpass, view, batch, draws, forward)
    }

    fn draw_view(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        view: ViewTarget<'_>,
        batch: &ParticleBatch,
        draws: std::ops::Range<usize>,
        forward: Option<&wgpu::BindGroup>,
    ) -> bool {
        if draws.is_empty() {
            return false;
        }
        rpass.set_bind_group(0, view.group, &[]);
        if let Some(forward) = forward {
            rpass.set_bind_group(1, forward, &[]);
        }
        rpass.set_vertex_buffer(0, self.instances.slice(..));
        for (draw, slot) in batch.draws[draws.clone()].iter().zip(draws) {
            let image = match draw.look {
                ParticleLook::Shape(_) => &self.white,
                ParticleLook::Image(link, filter) => match self.images.get(link, filter) {
                    Some(group) => group,
                    None => continue,
                },
            };
            let offset = u32::try_from((batch.first_slot + slot) * DRAW_STRIDE)
                .expect("the draw offset fits in a u32");
            let pipeline = match draw.blend {
                ParticleBlend::Add => &view.pipelines.add,
                ParticleBlend::Alpha => &view.pipelines.alpha,
            };
            rpass.set_pipeline(pipeline.for_samples(view.samples));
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
        parts: &[&[ParticleInstance]],
    ) {
        let count = parts.iter().map(|part| part.len()).sum::<usize>();
        let capacity = self.instances.size() as usize / size_of::<ParticleInstance>();
        if count > capacity {
            self.instances = instance_buffer(device, count.next_power_of_two());
        }
        let mut offset = 0;
        for part in parts {
            queue.write_buffer(&self.instances, offset, bytemuck::cast_slice(part));
            offset += size_of_val(*part) as wgpu::BufferAddress;
        }
    }

    fn write_uniforms(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8]) {
        let slots = self.draw_buffer.size() as usize / DRAW_STRIDE;
        let needed = bytes.len() / DRAW_STRIDE;
        if needed > slots {
            self.draw_buffer = draw_buffer(device, needed.next_power_of_two());
            self.draw_group = draw_group(device, &self.draw_layout, &self.draw_buffer);
        }
        queue.write_buffer(&self.draw_buffer, 0, bytes);
    }
}

/// The `add` and `alpha` pipelines for one target format.
struct BlendPipelines {
    add: SampledPipeline,
    alpha: SampledPipeline,
}

/// The view group, pipelines and sample count of the view that a draw goes into.
struct ViewTarget<'a> {
    group: &'a wgpu::BindGroup,
    pipelines: &'a BlendPipelines,
    samples: Msaa,
}

fn view_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    scene: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_particle_view"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: scene.as_entire_binding(),
        }],
    })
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

/// The shader and pipeline layout of 2D or of 3D particles.
#[derive(Clone, Copy)]
struct PipelineShader<'a> {
    shader: &'a wgpu::ShaderModule,
    layout: &'a wgpu::PipelineLayout,
}

fn pipeline(
    device: &wgpu::Device,
    PipelineShader { shader, layout }: PipelineShader<'_>,
    format: wgpu::TextureFormat,
    blend: ParticleBlend,
    depth: Option<wgpu::DepthStencilState>,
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
            depth_stencil: depth,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        },
        msaa4_available,
    )
}
