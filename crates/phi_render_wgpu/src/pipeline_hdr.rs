use std::sync::Mutex;

use crate::engine_shaders::EngineShaders;
use phi_render::{
    FrameDesc, RenderLevel, BLOOM_FILTER_RADIUS, FULL_BLOOM_FIRST_MIP_DIVISOR,
    FULL_BLOOM_MIP_COUNT, SPRITE_HOT_CORE_EMISSIVE_BOOST, SPRITE_HOT_CORE_SCALE,
};

use crate::RenderError;
use bytemuck::{Pod, Zeroable};
use phi_ui::{UiFonts, UiStatus};
use wgpu::util::DeviceExt;

use crate::pass_3d::{Pass3D, DEPTH_FORMAT};
use crate::ui_pass::UiPass;
use crate::ui_target::UiTarget;
use crate::ui_text_error::UiTextError;

pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const STANDARD_BLOOM_MIP_COUNT: usize = 4;
// Reserve space below the f16 maximum for rounding in the additive bloom chain.
const HDR_BLOOM_SUM_LIMIT: f32 = 65000.0;
const MAX_SPRITES: usize = 16_384;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Camera2DUniform {
    view_pos: [f32; 2],
    half_size: [f32; 2],
    clear_color: [f32; 4],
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
struct BloomParams {
    texel_size: [f32; 2],
    threshold: f32,
    knee: f32,
    filter_radius: f32,
    exposure: f32,
    max_input: f32,
    _pad: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostProcessUniform {
    bloom_intensity: f32,
    exposure: f32,
    saturation: f32,
    vibrance: f32,
    contrast: f32,
    bloom_enabled: u32,
    grade_in_scene: u32,
    _pad: u32,
    target_size: [f32; 2],
    // WebGL2 requires a uniform buffer size divisible by 16.
    _pad_tail: [u32; 2],
}

struct BloomMip {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

#[derive(Clone, Copy)]
struct SceneTargetConfig {
    level: RenderLevel,
    format: wgpu::TextureFormat,
}

impl SceneTargetConfig {
    fn new(level: RenderLevel, output_format: wgpu::TextureFormat) -> Self {
        let format = if level == RenderLevel::Full {
            HDR_FORMAT
        } else if matches!(
            output_format,
            wgpu::TextureFormat::Rgba8Unorm
                | wgpu::TextureFormat::Rgba8UnormSrgb
                | wgpu::TextureFormat::Bgra8Unorm
                | wgpu::TextureFormat::Bgra8UnormSrgb
        ) {
            output_format
        } else {
            wgpu::TextureFormat::Rgba8UnormSrgb
        };
        Self { level, format }
    }

    fn target_size(self, width: u32, height: u32) -> (u32, u32) {
        let min = if self.level == RenderLevel::Full {
            4
        } else {
            1
        };
        (width.max(min), height.max(min))
    }

    fn bloom_format(self) -> wgpu::TextureFormat {
        if self.level == RenderLevel::Full {
            HDR_FORMAT
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        }
    }

    fn bloom_levels(self) -> (u32, usize) {
        if self.level == RenderLevel::Full {
            (FULL_BLOOM_FIRST_MIP_DIVISOR, FULL_BLOOM_MIP_COUNT)
        } else {
            (4, STANDARD_BLOOM_MIP_COUNT)
        }
    }
}

pub(crate) fn scene_bind_groups<'a>(
    scene: &'a wgpu::BindGroupLayout,
    forward: Option<&'a wgpu::BindGroupLayout>,
) -> Vec<Option<&'a wgpu::BindGroupLayout>> {
    let mut groups = vec![Some(scene)];
    if let Some(forward) = forward {
        groups.push(Some(forward));
    }
    groups
}

struct RenderTargets {
    width: u32,
    height: u32,
    _scene_texture: wgpu::Texture,
    scene_view: wgpu::TextureView,
    _depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    bloom_mips: Vec<BloomMip>,
    prefilter_bg: wgpu::BindGroup,
    prefilter_buf: wgpu::Buffer,
    downsample_bgs: Vec<(wgpu::BindGroup, wgpu::Buffer)>,
    upsample_bgs: Vec<(wgpu::BindGroup, wgpu::Buffer)>,
    post_bg: wgpu::BindGroup,
}

/// GPU scene, bloom, color grading and interface pipeline for Full and Standard.
pub struct HdrPipeline {
    output_format: wgpu::TextureFormat,
    target_config: SceneTargetConfig,
    device: wgpu::Device,
    pipeline_counts: Mutex<(isize, u64)>,
    sampler: wgpu::Sampler,
    textures: crate::TextureStore,

    pass_3d: Pass3D,

    cam_buf: wgpu::Buffer,
    cam_bg: wgpu::BindGroup,
    instance_buf: wgpu::Buffer,
    pp_buf: wgpu::Buffer,
    forward_bg: Option<wgpu::BindGroup>,

    bloom_bgl: wgpu::BindGroupLayout,
    post_bgl: wgpu::BindGroupLayout,

    background_pipeline: Option<wgpu::RenderPipeline>,
    sprite_pipeline: wgpu::RenderPipeline,
    prefilter_pipeline: wgpu::RenderPipeline,
    downsample_pipeline: wgpu::RenderPipeline,
    upsample_pipeline: wgpu::RenderPipeline,
    post_pipeline: wgpu::RenderPipeline,
    ui_pass: UiPass,
    ui_status: UiStatus,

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
        Self::new_with_shaders(
            device,
            queue,
            output_format,
            width,
            height,
            EngineShaders::STANDARD,
        )
    }

    pub(crate) fn new_with_level(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        level: RenderLevel,
    ) -> Result<Self, RenderError> {
        Ok(Self::new_with_shaders(
            device,
            queue,
            output_format,
            width,
            height,
            EngineShaders::for_level(level)?,
        ))
    }

    fn new_with_shaders(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        shaders: EngineShaders,
    ) -> Self {
        tracing::debug!(level = ?shaders.level, "Preparing engine shaders");
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_linear_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        let target_config = SceneTargetConfig::new(shaders.level, output_format);

        let cam_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_camera_buf"),
            contents: bytemuck::bytes_of(&Camera2DUniform {
                view_pos: [0.0, 0.0],
                half_size: [16.0, 9.0],
                clear_color: [0.0; 4],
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

        let pp_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_pp_buf"),
            contents: bytemuck::bytes_of(&PostProcessUniform {
                bloom_intensity: 0.55,
                exposure: 1.12,
                saturation: 1.28,
                vibrance: 0.22,
                contrast: 1.06,
                bloom_enabled: 1,
                grade_in_scene: 0,
                _pad: 0,
                target_size: [width as f32, height as f32],
                _pad_tail: [0; 2],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let forward_bgl = (shaders.level == RenderLevel::Standard).then(|| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("phi_forward_color_bgl"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            })
        });
        let forward_bg = forward_bgl.as_ref().map(|layout| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("phi_forward_color_bg"),
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: pp_buf.as_entire_binding(),
                }],
            })
        });
        let pass_3d = Pass3D::new(device, &shaders, target_config.format, forward_bgl.as_ref());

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

        let sprite_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sprite_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.sprite2d.into()),
        });
        let bloom_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_bloom_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.bloom.into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_post_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.postprocess.into()),
        });
        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_scene_layout"),
            bind_group_layouts: &scene_bind_groups(&cam_bgl, forward_bgl.as_ref()),
            immediate_size: 0,
        });

        let forward_2d_depth = forward_bgl.as_ref().map(|_| wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        });
        let background_pipeline = shaders.background2d.map(|source| {
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("phi_2d_background_shader"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("phi_2d_background_pipeline"),
                layout: Some(&scene_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: target_config.format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: forward_2d_depth.clone(),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        });

        let sprite_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_sprite_pipeline"),
            layout: Some(&scene_layout),
            vertex: wgpu::VertexState {
                module: &sprite_shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<SpriteInstance>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4,
                        1 => Float32x4,
                        2 => Float32x4,
                    ],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &sprite_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &[
                        ("0", f64::from(SPRITE_HOT_CORE_SCALE)),
                        ("1", f64::from(SPRITE_HOT_CORE_EMISSIVE_BOOST)),
                    ],
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: forward_2d_depth,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let bloom_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_bloom_layout"),
            bind_group_layouts: &[Some(&bloom_bgl)],
            immediate_size: 0,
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
                        format: target_config.bloom_format(),
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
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

        let prefilter_pipeline = make_bloom_pipe("phi_bloom_prefilter", "fs_prefilter", false);
        let downsample_pipeline = make_bloom_pipe("phi_bloom_downsample", "fs_downsample", false);
        let upsample_pipeline = make_bloom_pipe("phi_bloom_upsample", "fs_upsample", true);

        let post_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_post_layout"),
            bind_group_layouts: &[Some(&post_bgl)],
            immediate_size: 0,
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
            multiview_mask: None,
            cache: None,
        });

        let ui_pass = UiPass::new(device, queue, output_format, &shaders);

        let targets = Self::create_targets(
            device,
            &sampler,
            &bloom_bgl,
            &post_bgl,
            &pp_buf,
            target_config.target_size(width, height),
            target_config,
        );

        let warm_pipeline_count = device.get_internal_counters().hal.render_pipelines.read();
        Self {
            output_format,
            target_config,
            device: device.clone(),
            pipeline_counts: Mutex::new((warm_pipeline_count, 0)),
            sampler,
            textures: crate::TextureStore::default(),
            pass_3d,
            cam_buf,
            cam_bg,
            instance_buf,
            pp_buf,
            forward_bg,
            bloom_bgl,
            post_bgl,
            background_pipeline,
            sprite_pipeline,
            prefilter_pipeline,
            downsample_pipeline,
            upsample_pipeline,
            post_pipeline,
            ui_pass,
            ui_status: UiStatus::default(),
            targets,
        }
    }

    /// The number of pipeline creations observed after warm-up.
    pub(crate) fn pipelines_made_during_play(&self) -> u64 {
        // Hold the lock during the HAL read so concurrent callers cannot reorder samples.
        let mut counts = self.pipeline_counts.lock().expect("pipeline counter lock");
        let (previous_live, created) = &mut *counts;
        let live = self
            .device
            .get_internal_counters()
            .hal
            .render_pipelines
            .read();
        if let Ok(increase) = u64::try_from(live.saturating_sub(*previous_live)) {
            *created = created.saturating_add(increase);
        }
        *previous_live = live;
        *created
    }

    /// The text error of the last frame, if the interface pass could not draw all its text.
    pub fn ui_status(&self) -> &UiStatus {
        &self.ui_status
    }

    /// Logs each new text error once, and forgets the error after a frame that drew all its text.
    fn keep_text_error(&mut self, drawn: Result<(), UiTextError>) {
        match drawn {
            Ok(()) => self.ui_status.clear_text_error(),
            Err(error) => {
                let error = error.to_string();
                if self.ui_status.report_text_error(&error) {
                    tracing::error!(%error, "The interface cannot draw its text");
                }
            }
        }
    }

    pub fn output_format(&self) -> wgpu::TextureFormat {
        self.output_format
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let (w, h) = self.target_config.target_size(width, height);
        if self.targets.width == w && self.targets.height == h {
            return;
        }
        self.targets = Self::create_targets(
            device,
            &self.sampler,
            &self.bloom_bgl,
            &self.post_bgl,
            &self.pp_buf,
            (w, h),
            self.target_config,
        );
    }

    fn create_targets(
        device: &wgpu::Device,
        sampler: &wgpu::Sampler,
        bloom_bgl: &wgpu::BindGroupLayout,
        post_bgl: &wgpu::BindGroupLayout,
        pp_buf: &wgpu::Buffer,
        size: (u32, u32),
        config: SceneTargetConfig,
    ) -> RenderTargets {
        let (width, height) = size;
        let make_color_tex = |label: &str, w: u32, h: u32, format| {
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
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            (tex, view)
        };

        let (scene_texture, scene_view) = make_color_tex("phi_scene", width, height, config.format);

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

        let (bloom_divisor, mip_count) = config.bloom_levels();
        let mut bloom_mips = Vec::with_capacity(mip_count);
        let mut mw = (width / bloom_divisor).max(1);
        let mut mh = (height / bloom_divisor).max(1);
        for i in 0..mip_count {
            let (tex, view) =
                make_color_tex(&format!("phi_bloom_mip_{i}"), mw, mh, config.bloom_format());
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
                        filter_radius: BLOOM_FILTER_RADIUS,
                        exposure: 1.0,
                        max_input: HDR_BLOOM_SUM_LIMIT / mip_count as f32,
                        _pad: 0.0,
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
            make_bloom_step("phi_prefilter", &scene_view, width, height);

        let mut downsample_bgs = Vec::with_capacity(mip_count - 1);
        for i in 1..mip_count {
            let src = &bloom_mips[i - 1];
            downsample_bgs.push(make_bloom_step(
                &format!("phi_down_{i}"),
                &src.view,
                src.width,
                src.height,
            ));
        }

        let mut upsample_bgs = Vec::with_capacity(mip_count - 1);
        for i in (1..mip_count).rev() {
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
                    resource: wgpu::BindingResource::TextureView(&scene_view),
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
            _scene_texture: scene_texture,
            scene_view,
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

    pub fn textures(&self) -> &crate::TextureStore {
        &self.textures
    }

    pub fn textures_mut(&mut self) -> &mut crate::TextureStore {
        &mut self.textures
    }

    /// Draws the frame with the selected GPU level and the interface into `output_view`.
    /// The interface pass draws only shapes when the fonts are absent.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        output_view: &wgpu::TextureView,
    ) -> Result<(), RenderError> {
        self.textures.prepare(device, queue, &frame.assets.images)?;
        let camera = &frame.camera_2d;
        let pp = &frame.post;
        let standard = self.target_config.level == RenderLevel::Standard;
        let bloom_enabled = pp.bloom_enabled && (!standard || pp.bloom_intensity != 0.0);
        let direct = standard && !bloom_enabled && self.target_config.format == self.output_format;

        let aspect = self.targets.width as f32 / self.targets.height.max(1) as f32;
        let half_h = camera.half_height.max(0.5);
        let half_w = half_h * aspect;

        queue.write_buffer(
            &self.cam_buf,
            0,
            bytemuck::bytes_of(&Camera2DUniform {
                view_pos: [camera.position.x, camera.position.y],
                half_size: [half_w, half_h],
                clear_color: camera.clear_color.to_array(),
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
                filter_radius: BLOOM_FILTER_RADIUS,
                exposure: pp.exposure,
                max_input: HDR_BLOOM_SUM_LIMIT / self.targets.bloom_mips.len() as f32,
                _pad: 0.0,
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
                bloom_enabled: u32::from(bloom_enabled),
                grade_in_scene: u32::from(direct),
                _pad: 0,
                target_size: [self.targets.width as f32, self.targets.height as f32],
                _pad_tail: [0; 2],
            }),
        );

        let instances: Vec<SpriteInstance> = frame
            .sprites
            .iter()
            .take(MAX_SPRITES)
            .map(|sprite| {
                let tr = &sprite.transform;
                SpriteInstance {
                    pos_rot_z: [tr.position.x, tr.position.y, tr.rotation, tr.z],
                    scale_shape_em: [
                        tr.scale.x,
                        tr.scale.y,
                        sprite.shape.as_u32() as f32,
                        sprite.emissive,
                    ],
                    color: sprite.color.to_array(),
                }
            })
            .collect();
        if !instances.is_empty() {
            queue.write_buffer(&self.instance_buf, 0, bytemuck::cast_slice(&instances));
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("phi_frame_encoder"),
        });

        if standard {
            let scene_view = if direct {
                output_view
            } else {
                &self.targets.scene_view
            };
            self.render_standard_scene(
                &mut encoder,
                queue,
                frame,
                scene_view,
                aspect,
                instances.len() as u32,
            );
        } else {
            self.render_full_scene(&mut encoder, queue, frame, aspect, instances.len() as u32);
        }

        // Stage 2 & 3: Mip-chain bloom
        if bloom_enabled {
            {
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("phi_bloom_prefilter_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.bloom_mips[0].view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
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
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                rpass.set_pipeline(&self.downsample_pipeline);
                rpass.set_bind_group(0, bg, &[]);
                rpass.draw(0..3, 0..1);
            }

            for (step, (bg, _)) in self.targets.upsample_bgs.iter().enumerate() {
                let dst_idx = (self.targets.bloom_mips.len() - 2) - step;
                let dst = &self.targets.bloom_mips[dst_idx];
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("phi_bloom_upsample_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &dst.view,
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
                rpass.set_pipeline(&self.upsample_pipeline);
                rpass.set_bind_group(0, bg, &[]);
                rpass.draw(0..3, 0..1);
            }
        }

        // Standard already applied the tone map in its scene shaders.
        if !direct {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(if standard {
                    "phi_standard_composite_pass"
                } else {
                    "phi_postprocess_pass"
                }),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rpass.set_pipeline(&self.post_pipeline);
            rpass.set_bind_group(0, &self.targets.post_bg, &[]);
            rpass.draw(0..3, 0..1);
        }

        // Stage 5: Interface shapes and text in sRGB colours, over the tonemapped picture
        let target = UiTarget {
            view: output_view,
            size: (self.targets.width, self.targets.height),
        };
        let drawn = self
            .ui_pass
            .render(device, queue, &mut encoder, &frame.ui, fonts, target);
        self.keep_text_error(drawn);

        queue.submit(Some(encoder.finish()));
        Ok(())
    }

    fn begin_3d_pass<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
        scene_view: &wgpu::TextureView,
    ) -> wgpu::RenderPass<'a> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_forward_scene_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: scene_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.targets.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }

    fn render_standard_scene(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        scene_view: &wgpu::TextureView,
        aspect: f32,
        instance_count: u32,
    ) {
        let has_3d = !frame.meshes.is_empty();
        let draw_ranges = has_3d.then(|| self.pass_3d.prepare(queue, frame, aspect));
        // Godot Compatibility uses an 8-bit forward scene target with tonemapping
        // in the scene fragments. See THIRD_PARTY.md.
        let mut rpass = self.begin_3d_pass(encoder, scene_view);
        if let Some(draw_ranges) = draw_ranges {
            self.pass_3d
                .draw(&mut rpass, draw_ranges, self.forward_bg.as_ref());
        } else {
            // Standard grades the camera color in the scene, just like its other fragments.
            let background = self
                .background_pipeline
                .as_ref()
                .expect("Standard background pipeline");
            rpass.set_pipeline(background);
            rpass.set_bind_group(0, &self.cam_bg, &[]);
            if let Some(bg) = &self.forward_bg {
                rpass.set_bind_group(1, bg, &[]);
            }
            rpass.draw(0..3, 0..1);
        }
        self.draw_2d(&mut rpass, instance_count);
    }

    fn render_full_scene(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        aspect: f32,
        instance_count: u32,
    ) {
        let has_3d = !frame.meshes.is_empty();
        if has_3d {
            let draw_ranges = self.pass_3d.prepare(queue, frame, aspect);
            let mut rpass = self.begin_3d_pass(encoder, &self.targets.scene_view);
            self.pass_3d.draw(&mut rpass, draw_ranges, None);
        }

        // Stage 1B: Instanced Analytical SDF/Sprite Pass (blends over 3D if both active)
        if !has_3d || instance_count != 0 {
            let load_op = if has_3d {
                wgpu::LoadOp::Load
            } else {
                let clear = frame.camera_2d.clear_color;
                wgpu::LoadOp::Clear(wgpu::Color {
                    r: clear.r as f64,
                    g: clear.g as f64,
                    b: clear.b as f64,
                    a: 1.0,
                })
            };
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_hdr_2d_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.scene_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: load_op,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            self.draw_2d(&mut rpass, instance_count);
        }
    }

    fn draw_2d(&self, rpass: &mut wgpu::RenderPass<'_>, instance_count: u32) {
        if instance_count != 0 {
            rpass.set_pipeline(&self.sprite_pipeline);
            rpass.set_bind_group(0, &self.cam_bg, &[]);
            if let Some(bg) = &self.forward_bg {
                rpass.set_bind_group(1, bg, &[]);
            }
            rpass.set_vertex_buffer(0, self.instance_buf.slice(..));
            rpass.draw(0..6, 0..instance_count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_postprocess_uniform_size_is_supported_by_webgl2() {
        assert!(
            std::mem::size_of::<PostProcessUniform>().is_multiple_of(16),
            "WebGL2 requires a uniform buffer size divisible by 16"
        );
    }

    #[test]
    fn standard_draws_directly_to_a_window_with_a_small_side() {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
            .expect("Standard capabilities");
        let (device, queue) = pollster::block_on(
            adapter.request_device(&crate::gpu::device_descriptor("small_forward_test", &caps)),
        )
        .expect("headless GPU device");
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let mut pipeline =
            HdrPipeline::new_with_level(&device, &queue, format, 1, 3, RenderLevel::Standard)
                .expect("a GPU pipeline");
        let mut frame = FrameDesc::extract(&phi_core::World::new());
        frame.post.bloom_enabled = false;
        for (width, height) in [(1, 3), (3, 2)] {
            let output = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("small window output"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            pipeline.resize(&device, width, height);
            let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
            pipeline
                .render(
                    &device,
                    &queue,
                    &frame,
                    None,
                    &output.create_view(&Default::default()),
                )
                .unwrap();
            let error = pollster::block_on(scope.pop());
            assert!(
                error.is_none(),
                "invalid direct render at {width} by {height}: {error:?}"
            );
        }
    }

    #[test]
    fn the_public_pipeline_keeps_a_filterable_scene_with_a_float_output() {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
            .expect("Standard capabilities");
        let mut desc = crate::gpu::device_descriptor("float_output_test", &caps);
        let format = if adapter
            .features()
            .contains(wgpu::Features::FLOAT32_BLENDABLE)
        {
            desc.required_features = wgpu::Features::FLOAT32_BLENDABLE;
            wgpu::TextureFormat::Rgba32Float
        } else {
            wgpu::TextureFormat::Rgba16Float
        };
        let (device, queue) =
            pollster::block_on(adapter.request_device(&desc)).expect("headless GPU device");
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut pipeline = HdrPipeline::new(&device, &queue, format, 16, 16);
        let output = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("float output"),
            size: wgpu::Extent3d {
                width: 16,
                height: 16,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let mut frame = FrameDesc::extract(&phi_core::World::new());
        frame.post.bloom_enabled = false;
        pipeline
            .render(
                &device,
                &queue,
                &frame,
                None,
                &output.create_view(&Default::default()),
            )
            .unwrap();
        let error = pollster::block_on(scope.pop());
        assert!(
            error.is_none(),
            "a float output must not require float scene filtering: {error:?}"
        );
        assert_eq!(pipeline.output_format(), format);
        assert_eq!(
            pipeline.targets._scene_texture.format(),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            "the Standard intermediate remains eight-bit"
        );
    }

    #[test]
    fn standard_uses_an_eight_bit_scene_and_smaller_bloom_targets() {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
            .expect("Standard capabilities");
        let (device, queue) = pollster::block_on(
            adapter.request_device(&crate::gpu::device_descriptor("forward_path_test", &caps)),
        )
        .expect("headless GPU device");
        let pipeline = |level| {
            HdrPipeline::new_with_level(
                &device,
                &queue,
                wgpu::TextureFormat::Rgba8UnormSrgb,
                160,
                100,
                level,
            )
            .expect("a GPU pipeline")
        };
        let full = pipeline(RenderLevel::Full);
        let standard = pipeline(RenderLevel::Standard);
        let full_mip = &full.targets.bloom_mips[0]._texture;
        let standard_mip = &standard.targets.bloom_mips[0]._texture;
        assert_eq!(
            (standard_mip.width(), standard_mip.height()),
            (full_mip.width() / 2, full_mip.height() / 2),
            "Standard bloom starts at half the dimensions of Full"
        );
        assert!(standard.targets.bloom_mips.len() < full.targets.bloom_mips.len());
        for mip in &standard.targets.bloom_mips {
            assert_eq!(mip._texture.format(), wgpu::TextureFormat::Rgba8Unorm);
        }
        for mip in &full.targets.bloom_mips {
            assert_eq!(mip._texture.format(), HDR_FORMAT);
        }
        assert_eq!(
            standard.targets._scene_texture.format(),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            "Standard keeps the scene in an 8-bit target"
        );
        assert_eq!(full.targets._scene_texture.format(), HDR_FORMAT);
    }
}
