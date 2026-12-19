use std::collections::HashMap;

use phi_core::Entity;
use phi_render::{
    FrameDesc, Msaa, ViewCamera, ViewDesc, SPRITE_HOT_CORE_EMISSIVE_BOOST, SPRITE_HOT_CORE_SCALE,
};

use crate::camera_2d_resources::Camera2DResources;
use crate::engine_shaders::EngineShaders;
use crate::frame_textures::FrameTextures;
use crate::pipeline_hdr::scene_bind_groups;
use crate::prepared_particles::PreparedParticles;
use crate::render_texture_targets;
use crate::sampled_pipeline::SampledPipeline;
use crate::sprite_batch::{SpriteBatch, SpriteInstance, SpriteItem, SpriteKind, MAX_SPRITES};
use crate::texture_2d_bindings::Texture2DBindings;
use crate::RenderError;

struct SpritePipelines {
    shapes: SampledPipeline,
    images: SampledPipeline,
}

struct TextureSpriteView {
    camera: Camera2DResources,
    instances: wgpu::Buffer,
}

pub(crate) struct PreparedSprites {
    pub(crate) main: SpriteBatch,
    pub(crate) textures: HashMap<Entity, SpriteBatch>,
}

/// Draws the particle draw with the given index in the 2D particle batch of the view, with
/// the camera group of the view.
pub(crate) type DrawParticles<'a> =
    &'a mut dyn FnMut(&mut wgpu::RenderPass<'_>, &wgpu::BindGroup, usize);

struct SpriteDraw<'a> {
    pipelines: &'a SpritePipelines,
    instances: &'a wgpu::Buffer,
    camera: &'a wgpu::BindGroup,
    forward: Option<&'a wgpu::BindGroup>,
    samples: Msaa,
}

pub(crate) struct SpritePass {
    main: SpritePipelines,
    texture_pipelines: Option<SpritePipelines>,
    bindings: Texture2DBindings,
    instances: wgpu::Buffer,
    camera_layout: wgpu::BindGroupLayout,
    views: HashMap<Entity, TextureSpriteView>,
}

impl SpritePass {
    pub(crate) fn new(
        device: &wgpu::Device,
        shaders: &EngineShaders,
        camera_layout: &wgpu::BindGroupLayout,
        forward_layout: Option<&wgpu::BindGroupLayout>,
        format: wgpu::TextureFormat,
        depth: Option<wgpu::DepthStencilState>,
        msaa4_available: bool,
    ) -> Self {
        let bindings = Texture2DBindings::new(device);
        let mut groups = scene_bind_groups(camera_layout, forward_layout);
        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sprite_scene_layout"),
            bind_group_layouts: &groups,
            immediate_size: 0,
        });
        groups.push(Some(&bindings.layout));
        let image_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_image_sprite_pipeline_layout"),
            bind_group_layouts: &groups,
            immediate_size: 0,
        });
        let pipelines = |format, depth: Option<wgpu::DepthStencilState>, msaa| SpritePipelines {
            shapes: pipeline(
                device,
                shaders.sprite2d,
                &scene_layout,
                format,
                depth.clone(),
                true,
                msaa,
            ),
            images: pipeline(
                device,
                shaders.sprite_image,
                &image_layout,
                format,
                depth,
                false,
                msaa,
            ),
        };
        let texture_format = render_texture_targets::format(shaders.level);
        let texture_pipelines = (format != texture_format || depth.is_some())
            .then(|| pipelines(texture_format, None, false));
        Self {
            main: pipelines(format, depth, msaa4_available),
            texture_pipelines,
            bindings,
            instances: instance_buffer(device),
            camera_layout: camera_layout.clone(),
            views: HashMap::new(),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
        particles: &PreparedParticles,
    ) -> Result<PreparedSprites, RenderError> {
        self.views.retain(|entity, _| {
            frame
                .views
                .iter()
                .any(|view| view.entity == *entity && matches!(view.camera, ViewCamera::TwoD(_)))
        });
        let main = SpriteBatch::new(
            frame,
            frame.camera_2d.layer_mask,
            |_, _| true,
            &particles.main_2d,
        );
        write_instances(queue, &self.instances, &main);
        let mut batches = HashMap::new();
        for view in &frame.views {
            let ViewCamera::TwoD(camera) = view.camera else {
                continue;
            };
            let size = textures.targets.get(view.target)?.size();
            let batch = SpriteBatch::new(
                frame,
                camera.layer_mask,
                |index, sprite| !textures.feedback.skip_sprite(frame, view, index, sprite),
                &particles.textures_2d[&view.entity],
            );
            let resources = self
                .views
                .entry(view.entity)
                .or_insert_with(|| TextureSpriteView {
                    camera: Camera2DResources::new(device, &self.camera_layout),
                    instances: instance_buffer(device),
                });
            resources.camera.write(queue, &camera, size);
            write_instances(queue, &resources.instances, &batch);
            batches.insert(view.entity, batch);
        }
        let keys = || {
            main.runs()
                .chain(batches.values().flat_map(SpriteBatch::runs))
                .filter_map(|run| match run.kind {
                    SpriteKind::Shape => None,
                    SpriteKind::Image(link, filter) => Some((link, filter)),
                })
        };
        self.bindings
            .prepare(device, queue, frame, textures, keys)?;
        Ok(PreparedSprites {
            main,
            textures: batches,
        })
    }

    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        camera: &wgpu::BindGroup,
        forward: Option<&wgpu::BindGroup>,
        batch: &SpriteBatch,
        samples: Msaa,
        particles: DrawParticles<'_>,
    ) {
        self.draw_batch(
            rpass,
            batch,
            SpriteDraw {
                pipelines: &self.main,
                instances: &self.instances,
                camera,
                forward,
                samples,
            },
            particles,
        );
    }

    pub(crate) fn draw_texture(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        view: &ViewDesc,
        forward: Option<&wgpu::BindGroup>,
        batch: &SpriteBatch,
        particles: DrawParticles<'_>,
    ) {
        let resources = &self.views[&view.entity];
        self.draw_batch(
            rpass,
            batch,
            SpriteDraw {
                pipelines: self.texture_pipelines.as_ref().unwrap_or(&self.main),
                instances: &resources.instances,
                camera: &resources.camera.group,
                forward,
                samples: Msaa::Off,
            },
            particles,
        );
    }

    fn draw_batch(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        batch: &SpriteBatch,
        draw: SpriteDraw<'_>,
        particles: DrawParticles<'_>,
    ) {
        // A particle draw binds its own instance buffer at slot 0.
        let mut instances_bound = false;
        for item in &batch.items {
            let run = match item {
                SpriteItem::Sprites(run) => run,
                SpriteItem::Particles(index) => {
                    particles(rpass, draw.camera, *index);
                    instances_bound = false;
                    continue;
                }
            };
            if !instances_bound {
                rpass.set_vertex_buffer(0, draw.instances.slice(..));
                instances_bound = true;
            }
            match run.kind {
                SpriteKind::Shape => {
                    rpass.set_pipeline(draw.pipelines.shapes.for_samples(draw.samples))
                }
                SpriteKind::Image(link, filter) => {
                    let Some(group) = self.bindings.get(link, filter) else {
                        continue;
                    };
                    rpass.set_pipeline(draw.pipelines.images.for_samples(draw.samples));
                    rpass.set_bind_group(if draw.forward.is_some() { 2 } else { 1 }, group, &[]);
                }
            }
            rpass.set_bind_group(0, draw.camera, &[]);
            if let Some(forward) = draw.forward {
                rpass.set_bind_group(1, forward, &[]);
            }
            rpass.draw(0..6, run.instances.clone());
        }
    }
}

fn instance_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("phi_sprite_instances"),
        size: (MAX_SPRITES * std::mem::size_of::<SpriteInstance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn write_instances(queue: &wgpu::Queue, buffer: &wgpu::Buffer, batch: &SpriteBatch) {
    if !batch.is_empty() {
        queue.write_buffer(buffer, 0, bytemuck::cast_slice(&batch.instances));
    }
}

fn pipeline(
    device: &wgpu::Device,
    source: &str,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    depth: Option<wgpu::DepthStencilState>,
    shapes: bool,
    msaa4_available: bool,
) -> SampledPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("phi_sprite_shader"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let shape_constants = [
        ("0", f64::from(SPRITE_HOT_CORE_SCALE)),
        ("1", f64::from(SPRITE_HOT_CORE_EMISSIVE_BOOST)),
    ];
    SampledPipeline::new(
        device,
        wgpu::RenderPipelineDescriptor {
            label: Some(if shapes {
                "phi_shape_sprite_pipeline"
            } else {
                "phi_image_sprite_pipeline"
            }),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<SpriteInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &SpriteInstance::ATTRIBUTES,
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
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: if shapes { &shape_constants } else { &[] },
                    ..Default::default()
                },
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
