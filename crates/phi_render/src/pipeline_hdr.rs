use bytemuck::{Pod, Zeroable};
use phi_core::{Time, Transform2D, World};
use phi_scene::{Camera2D, HudOverlay, PostProcessSettings, Sprite2D};
use phi_ui::UiStatus;
use wgpu::util::DeviceExt;

use crate::pass_3d::{Pass3D, DEPTH_FORMAT};
use crate::ui_pass::UiPass;

pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const BLOOM_MIP_COUNT: usize = 5;
const MAX_SPRITES: usize = 16_384;
const MAX_HUD_RECTS: usize = 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Camera2DUniform {
    view_pos: [f32; 2],
    half_size: [f32; 2],
    time: f32,
    _pad: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SpriteInstance {
    pos_rot_z: [f32; 4],
    scale_shape_em: [f32; 4],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct HudRectInstance {
    rect: [f32; 4],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BloomParams {
    texel_size: [f32; 2],
    threshold: f32,
    knee: f32,
    filter_radius: f32,
    _pad: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostProcessUniform {
    bloom_intensity: f32,
    exposure: f32,
    saturation: f32,
    vibrance: f32,
    contrast: f32,
    bloom_enabled: f32,
    _pad: [f32; 2],
}

struct BloomMip {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

struct RenderTargets {
    width: u32,
    height: u32,
    _hdr_texture: wgpu::Texture,
    hdr_view: wgpu::TextureView,
    _depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    bloom_mips: Vec<BloomMip>,
    prefilter_bg: wgpu::BindGroup,
    prefilter_buf: wgpu::Buffer,
    downsample_bgs: Vec<(wgpu::BindGroup, wgpu::Buffer)>,
    upsample_bgs: Vec<(wgpu::BindGroup, wgpu::Buffer)>,
    post_bg: wgpu::BindGroup,
}

/// Unified HDR + 3D PBR + 2D SDF + Mip-Chain Bloom + ACES/Saturation + HUD pipeline.
pub struct HdrPipeline {
    output_format: wgpu::TextureFormat,
    sampler: wgpu::Sampler,

    pass_3d: Pass3D,

    cam_buf: wgpu::Buffer,
    cam_bg: wgpu::BindGroup,
    instance_buf: wgpu::Buffer,
    hud_buf: wgpu::Buffer,
    pp_buf: wgpu::Buffer,

    bloom_bgl: wgpu::BindGroupLayout,
    post_bgl: wgpu::BindGroupLayout,

    grid_pipeline: wgpu::RenderPipeline,
    sprite_pipeline: wgpu::RenderPipeline,
    prefilter_pipeline: wgpu::RenderPipeline,
    downsample_pipeline: wgpu::RenderPipeline,
    upsample_pipeline: wgpu::RenderPipeline,
    post_pipeline: wgpu::RenderPipeline,
    hud_pipeline: wgpu::RenderPipeline,
    ui_pass: UiPass,

    targets: RenderTargets,
}

impl HdrPipeline {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_linear_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let pass_3d = Pass3D::new(device);

        let cam_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_camera_buf"),
            contents: bytemuck::bytes_of(&Camera2DUniform {
                view_pos: [0.0, 0.0],
                half_size: [16.0, 9.0],
                time: 0.0,
                _pad: [0.0; 3],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let cam_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_cam_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let cam_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_cam_bg"),
            layout: &cam_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: cam_buf.as_entire_binding(),
            }],
        });

        let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_sprite_instances"),
            size: (MAX_SPRITES * std::mem::size_of::<SpriteInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let hud_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_hud_rects"),
            size: (MAX_HUD_RECTS * std::mem::size_of::<HudRectInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let pp_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_pp_buf"),
            contents: bytemuck::bytes_of(&PostProcessUniform {
                bloom_intensity: 0.55,
                exposure: 1.12,
                saturation: 1.28,
                vibrance: 0.22,
                contrast: 1.06,
                bloom_enabled: 1.0,
                _pad: [0.0; 2],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bloom_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_bloom_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let post_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_post_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let grid_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_grid_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/grid.wgsl").into()),
        });
        let sprite_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sprite_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/sprite2d.wgsl").into()),
        });
        let bloom_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_bloom_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/bloom.wgsl").into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_post_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/postprocess.wgsl").into()),
        });
        let hud_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_hud_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/hud.wgsl").into()),
        });

        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_scene_layout"),
            bind_group_layouts: &[&cam_bgl],
            push_constant_ranges: &[],
        });

        let grid_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_grid_pipeline"),
            layout: Some(&scene_layout),
            vertex: wgpu::VertexState {
                module: &grid_shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &grid_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
                    blend: None,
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

        let sprite_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_sprite_pipeline"),
            layout: Some(&scene_layout),
            vertex: wgpu::VertexState {
                module: &sprite_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<SpriteInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4,
                        1 => Float32x4,
                        2 => Float32x4,
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &sprite_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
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

        let bloom_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_bloom_layout"),
            bind_group_layouts: &[&bloom_bgl],
            push_constant_ranges: &[],
        });

        let make_bloom_pipe = |label: &str, entry: &str, additive: bool| {
            let blend = if additive {
                Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                })
            } else {
                None
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&bloom_layout),
                vertex: wgpu::VertexState {
                    module: &bloom_shader,
                    entry_point: Some("vs_fullscreen"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &bloom_shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: HDR_FORMAT,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };

        let prefilter_pipeline = make_bloom_pipe("phi_bloom_prefilter", "fs_prefilter", false);
        let downsample_pipeline = make_bloom_pipe("phi_bloom_downsample", "fs_downsample", false);
        let upsample_pipeline = make_bloom_pipe("phi_bloom_upsample", "fs_upsample", true);

        let post_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_post_layout"),
            bind_group_layouts: &[&post_bgl],
            push_constant_ranges: &[],
        });

        let post_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_post_pipeline"),
            layout: Some(&post_layout),
            vertex: wgpu::VertexState {
                module: &post_shader,
                entry_point: Some("vs_fullscreen"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &post_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: output_format,
                    blend: None,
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

        let hud_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_hud_layout"),
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });

        let hud_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_hud_pipeline"),
            layout: Some(&hud_layout),
            vertex: wgpu::VertexState {
                module: &hud_shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<HudRectInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4,
                        1 => Float32x4,
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &hud_shader,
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

        let ui_pass = UiPass::new(device, queue, output_format);

        let targets = Self::create_targets(
            device,
            &sampler,
            &bloom_bgl,
            &post_bgl,
            &pp_buf,
            width.max(4),
            height.max(4),
        );

        Self {
            output_format,
            sampler,
            pass_3d,
            cam_buf,
            cam_bg,
            instance_buf,
            hud_buf,
            pp_buf,
            bloom_bgl,
            post_bgl,
            grid_pipeline,
            sprite_pipeline,
            prefilter_pipeline,
            downsample_pipeline,
            upsample_pipeline,
            post_pipeline,
            hud_pipeline,
            ui_pass,
            targets,
        }
    }

    pub fn output_format(&self) -> wgpu::TextureFormat {
        self.output_format
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let w = width.max(4);
        let h = height.max(4);
        if self.targets.width == w && self.targets.height == h {
            return;
        }
        self.targets = Self::create_targets(
            device,
            &self.sampler,
            &self.bloom_bgl,
            &self.post_bgl,
            &self.pp_buf,
            w,
            h,
        );
    }

    fn create_targets(
        device: &wgpu::Device,
        sampler: &wgpu::Sampler,
        bloom_bgl: &wgpu::BindGroupLayout,
        post_bgl: &wgpu::BindGroupLayout,
        pp_buf: &wgpu::Buffer,
        width: u32,
        height: u32,
    ) -> RenderTargets {
        let make_hdr_tex = |label: &str, w: u32, h: u32| {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: HDR_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            (tex, view)
        };

        let (hdr_texture, hdr_view) = make_hdr_tex("phi_hdr_scene", width, height);

        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_depth_3d"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut bloom_mips = Vec::with_capacity(BLOOM_MIP_COUNT);
        let mut mw = (width / 2).max(1);
        let mut mh = (height / 2).max(1);
        for i in 0..BLOOM_MIP_COUNT {
            let (tex, view) = make_hdr_tex(&format!("phi_bloom_mip_{i}"), mw, mh);
            bloom_mips.push(BloomMip {
                _texture: tex,
                view,
                width: mw,
                height: mh,
            });
            mw = (mw / 2).max(1);
            mh = (mh / 2).max(1);
        }

        let make_bloom_step =
            |label: &str, src_view: &wgpu::TextureView, src_w: u32, src_h: u32| {
                let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents: bytemuck::bytes_of(&BloomParams {
                        texel_size: [1.0 / src_w.max(1) as f32, 1.0 / src_h.max(1) as f32],
                        threshold: 0.85,
                        knee: 0.35,
                        filter_radius: 1.25,
                        _pad: [0.0; 3],
                    }),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                });
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(label),
                    layout: bloom_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(src_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: buf.as_entire_binding(),
                        },
                    ],
                });
                (bg, buf)
            };

        let (prefilter_bg, prefilter_buf) =
            make_bloom_step("phi_prefilter", &hdr_view, width, height);

        let mut downsample_bgs = Vec::with_capacity(BLOOM_MIP_COUNT - 1);
        for i in 1..BLOOM_MIP_COUNT {
            let src = &bloom_mips[i - 1];
            downsample_bgs.push(make_bloom_step(
                &format!("phi_down_{i}"),
                &src.view,
                src.width,
                src.height,
            ));
        }

        let mut upsample_bgs = Vec::with_capacity(BLOOM_MIP_COUNT - 1);
        for i in (1..BLOOM_MIP_COUNT).rev() {
            let src = &bloom_mips[i];
            upsample_bgs.push(make_bloom_step(
                &format!("phi_up_{i}"),
                &src.view,
                src.width,
                src.height,
            ));
        }

        let post_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_post_bg"),
            layout: post_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&hdr_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&bloom_mips[0].view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: pp_buf.as_entire_binding(),
                },
            ],
        });

        RenderTargets {
            width,
            height,
            _hdr_texture: hdr_texture,
            hdr_view,
            _depth_texture: depth_texture,
            depth_view,
            bloom_mips,
            prefilter_bg,
            prefilter_buf,
            downsample_bgs,
            upsample_bgs,
            post_bg,
        }
    }

    /// Renders active 3D PBR meshes and/or 2D sprites through HDR + Mip-Chain Bloom +
    /// ACES/Saturation color grading + HUD overlay into `output_view`.
    pub fn render_world(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        world: &mut World,
        output_view: &wgpu::TextureView,
    ) {
        let camera = world
            .get_resource::<Camera2D>()
            .copied()
            .unwrap_or_default();
        let pp = world
            .get_resource::<PostProcessSettings>()
            .copied()
            .unwrap_or_default();
        let elapsed = world
            .get_resource::<Time>()
            .map(|t| t.elapsed as f32)
            .unwrap_or(0.0);

        let aspect = self.targets.width as f32 / self.targets.height.max(1) as f32;
        let half_h = camera.half_height.max(0.5);
        let half_w = half_h * aspect;

        queue.write_buffer(
            &self.cam_buf,
            0,
            bytemuck::bytes_of(&Camera2DUniform {
                view_pos: [camera.position.x, camera.position.y],
                half_size: [half_w, half_h],
                time: elapsed,
                _pad: [0.0; 3],
            }),
        );

        queue.write_buffer(
            &self.targets.prefilter_buf,
            0,
            bytemuck::bytes_of(&BloomParams {
                texel_size: [
                    1.0 / self.targets.width.max(1) as f32,
                    1.0 / self.targets.height.max(1) as f32,
                ],
                threshold: pp.bloom_threshold,
                knee: pp.bloom_knee,
                filter_radius: 1.25,
                _pad: [0.0; 3],
            }),
        );

        queue.write_buffer(
            &self.pp_buf,
            0,
            bytemuck::bytes_of(&PostProcessUniform {
                bloom_intensity: pp.bloom_intensity,
                exposure: pp.exposure,
                saturation: pp.saturation,
                vibrance: pp.vibrance,
                contrast: pp.contrast,
                bloom_enabled: if pp.bloom_enabled { 1.0 } else { 0.0 },
                _pad: [0.0; 2],
            }),
        );

        let mut instances: Vec<SpriteInstance> = Vec::new();
        for (entity, sprite) in world.query::<Sprite2D>() {
            if !sprite.visible {
                continue;
            }
            let Some(tr) = world.get_component::<Transform2D>(entity) else {
                continue;
            };
            instances.push(SpriteInstance {
                pos_rot_z: [tr.position.x, tr.position.y, tr.rotation, tr.z],
                scale_shape_em: [
                    tr.scale.x,
                    tr.scale.y,
                    sprite.shape.as_u32() as f32,
                    sprite.emissive,
                ],
                color: sprite.color.to_array(),
            });
        }
        instances.sort_by(|a, b| {
            a.pos_rot_z[3]
                .partial_cmp(&b.pos_rot_z[3])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        instances.truncate(MAX_SPRITES);
        if !instances.is_empty() {
            queue.write_buffer(&self.instance_buf, 0, bytemuck::cast_slice(&instances));
        }

        // Gather crisp screen-space HUD bars
        let mut hud_rects: Vec<HudRectInstance> = Vec::new();
        if let Some(hud) = world.get_resource::<HudOverlay>() {
            for bar in &hud.bars {
                hud_rects.push(HudRectInstance {
                    rect: [bar.x, bar.y, bar.width, bar.height],
                    color: bar.bg_color.to_array(),
                });
                let fill_w = bar.width * bar.fill.clamp(0.0, 1.0);
                if fill_w > 0.001 {
                    let pad = 0.004;
                    hud_rects.push(HudRectInstance {
                        rect: [
                            bar.x + pad,
                            bar.y + pad,
                            (fill_w - pad * 2.0).max(0.0),
                            (bar.height - pad * 2.0).max(0.004),
                        ],
                        color: bar.color.to_array(),
                    });
                }
            }
        }
        hud_rects.truncate(MAX_HUD_RECTS);
        if !hud_rects.is_empty() {
            queue.write_buffer(&self.hud_buf, 0, bytemuck::cast_slice(&hud_rects));
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("phi_frame_encoder"),
        });

        let has_3d = Pass3D::has_3d_content(world);

        // Stage 1A: Optional 3D Forward+ PBR Pass into HDR target + depth buffer
        if has_3d {
            self.pass_3d.render(
                &mut encoder,
                queue,
                world,
                &self.targets.hdr_view,
                &self.targets.depth_view,
                aspect,
            );
        }

        // Stage 1B: 2D Grid + Instanced Analytical SDF/Sprite Pass (blends over 3D if both active)
        if !has_3d || !instances.is_empty() {
            let load_op = if has_3d {
                wgpu::LoadOp::Load
            } else {
                wgpu::LoadOp::Clear(wgpu::Color {
                    r: camera.clear_color.r as f64,
                    g: camera.clear_color.g as f64,
                    b: camera.clear_color.b as f64,
                    a: 1.0,
                })
            };
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_hdr_2d_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.hdr_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: load_op,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            if !has_3d && camera.show_grid {
                rpass.set_pipeline(&self.grid_pipeline);
                rpass.set_bind_group(0, &self.cam_bg, &[]);
                rpass.draw(0..3, 0..1);
            }

            if !instances.is_empty() {
                rpass.set_pipeline(&self.sprite_pipeline);
                rpass.set_bind_group(0, &self.cam_bg, &[]);
                rpass.set_vertex_buffer(0, self.instance_buf.slice(..));
                rpass.draw(0..6, 0..instances.len() as u32);
            }
        }

        // Stage 2 & 3: Physically-based 5-level Mip-Chain Bloom
        if pp.bloom_enabled {
            {
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("phi_bloom_prefilter_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.bloom_mips[0].view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                rpass.set_pipeline(&self.prefilter_pipeline);
                rpass.set_bind_group(0, &self.targets.prefilter_bg, &[]);
                rpass.draw(0..3, 0..1);
            }

            for (idx, (bg, _)) in self.targets.downsample_bgs.iter().enumerate() {
                let dst = &self.targets.bloom_mips[idx + 1];
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("phi_bloom_downsample_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &dst.view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                rpass.set_pipeline(&self.downsample_pipeline);
                rpass.set_bind_group(0, bg, &[]);
                rpass.draw(0..3, 0..1);
            }

            for (step, (bg, _)) in self.targets.upsample_bgs.iter().enumerate() {
                let dst_idx = (BLOOM_MIP_COUNT - 2) - step;
                let dst = &self.targets.bloom_mips[dst_idx];
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("phi_bloom_upsample_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &dst.view,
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
                rpass.set_pipeline(&self.upsample_pipeline);
                rpass.set_bind_group(0, bg, &[]);
                rpass.draw(0..3, 0..1);
            }
        }

        // Stage 4: Composite + ACES Filmic Tonemapping + Vibrance/Saturation + Crisp HUD Overlay
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_postprocess_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&self.post_pipeline);
            rpass.set_bind_group(0, &self.targets.post_bg, &[]);
            rpass.draw(0..3, 0..1);

            if !hud_rects.is_empty() {
                rpass.set_pipeline(&self.hud_pipeline);
                rpass.set_vertex_buffer(0, self.hud_buf.slice(..));
                rpass.draw(0..6, 0..hud_rects.len() as u32);
            }
        }

        // Stage 5: Interface shapes and text in sRGB colours, over the tonemapped picture
        let size = (self.targets.width, self.targets.height);
        match self
            .ui_pass
            .render(device, queue, &mut encoder, world, output_view, size)
        {
            Ok(()) => {
                if let Some(status) = world.get_resource_mut::<UiStatus>() {
                    status.clear_text_error();
                }
            }
            Err(error) => {
                let error = error.to_string();
                if world
                    .resource_or_default::<UiStatus>()
                    .report_text_error(&error)
                {
                    tracing::error!(%error, "The interface cannot draw its text");
                }
            }
        }

        queue.submit(Some(encoder.finish()));
    }
}
