use phi_render::{FrameDesc, Msaa, SPRITE_HOT_CORE_EMISSIVE_BOOST, SPRITE_HOT_CORE_SCALE};

use crate::engine_shaders::EngineShaders;
use crate::render_texture_targets::RenderTextureTargets;
use crate::sampled_pipeline::SampledPipeline;
use crate::sprite_batch::{SpriteBatch, SpriteInstance, SpriteKind, MAX_SPRITES};
use crate::sprite_bindings::SpriteBindings;
use crate::{ImageColorSpace, RenderError, TextureStore};

pub(crate) struct SpritePass {
    shapes: SampledPipeline,
    images: SampledPipeline,
    bindings: SpriteBindings,
    instances: wgpu::Buffer,
}

impl SpritePass {
    pub(crate) fn new(
        device: &wgpu::Device,
        shaders: &EngineShaders,
        scene_layout: &wgpu::PipelineLayout,
        scene_groups: Vec<Option<&wgpu::BindGroupLayout>>,
        format: wgpu::TextureFormat,
        depth: Option<wgpu::DepthStencilState>,
        msaa4_available: bool,
    ) -> Self {
        let bindings = SpriteBindings::new(device);
        let mut groups = scene_groups;
        groups.push(Some(&bindings.layout));
        let image_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_image_sprite_pipeline_layout"),
            bind_group_layouts: &groups,
            immediate_size: 0,
        });
        let shapes = pipeline(
            device,
            shaders.sprite2d,
            scene_layout,
            format,
            depth.clone(),
            true,
            msaa4_available,
        );
        let images = pipeline(
            device,
            shaders.sprite_image,
            &image_layout,
            format,
            depth,
            false,
            msaa4_available,
        );
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_sprite_instances"),
            size: (MAX_SPRITES * std::mem::size_of::<SpriteInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            shapes,
            images,
            bindings,
            instances,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut TextureStore,
        targets: &RenderTextureTargets,
    ) -> Result<SpriteBatch, RenderError> {
        let batch = SpriteBatch::new(frame);
        for run in &batch.runs {
            if let SpriteKind::Image(phi_scene::TextureLink::Image(handle), _) = run.kind {
                textures.upload(
                    device,
                    queue,
                    &frame.assets.images,
                    handle,
                    ImageColorSpace::Srgb,
                )?;
            }
        }
        if !batch.is_empty() {
            queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&batch.instances));
        }
        self.bindings
            .prepare(device, textures, targets, &batch.runs)?;
        Ok(batch)
    }

    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        camera: &wgpu::BindGroup,
        forward: Option<&wgpu::BindGroup>,
        batch: &SpriteBatch,
        samples: Msaa,
    ) {
        if batch.is_empty() {
            return;
        }
        rpass.set_vertex_buffer(0, self.instances.slice(..));
        for run in &batch.runs {
            match run.kind {
                SpriteKind::Shape => rpass.set_pipeline(self.shapes.for_samples(samples)),
                SpriteKind::Image(handle, filter) => {
                    let Some(group) = self.bindings.get(handle, filter) else {
                        continue;
                    };
                    rpass.set_pipeline(self.images.for_samples(samples));
                    rpass.set_bind_group(if forward.is_some() { 2 } else { 1 }, group, &[]);
                }
            }
            rpass.set_bind_group(0, camera, &[]);
            if let Some(forward) = forward {
                rpass.set_bind_group(1, forward, &[]);
            }
            rpass.draw(0..6, run.instances.clone());
        }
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
