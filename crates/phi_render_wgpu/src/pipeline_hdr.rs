use std::sync::Mutex;

use crate::engine_shaders::EngineShaders;
use crate::tonemap_bindings::TonemapBindings;
use phi_render::{
    Msaa, RenderLevel, BLOOM_FILTER_RADIUS, FULL_BLOOM_FIRST_MIP_DIVISOR, FULL_BLOOM_MIP_COUNT,
};
use phi_scene::PostProcessSettings;

use crate::RenderError;
use bytemuck::{Pod, Zeroable};
use phi_ui::UiStatus;
use wgpu::util::DeviceExt;

use crate::debug_line_pass::DebugLinePass;
use crate::pass_3d::{MeshDrawRange, Pass3D, DEPTH_FORMAT};
use crate::sampled_pipeline::SampledPipeline;
use crate::sprite_batch::SpriteBatch;
use crate::sprite_pass::SpritePass;
use crate::ui_pass::UiPass;
use crate::ui_text_error::UiTextError;
use fxaa_pass::FxaaPass;
use scene_attachments::SceneAttachments;

pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const STANDARD_BLOOM_MIP_COUNT: usize = 4;
// Reserve space below the f16 maximum for rounding in the additive bloom chain.
const HDR_BLOOM_SUM_LIMIT: f32 = 65000.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Camera2DUniform {
    view_pos: [f32; 2],
    half_size: [f32; 2],
    clear_color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BloomParams {
    texel_size: [f32; 2],
    threshold: f32,
    knee: f32,
    filter_radius: f32,
    _pad0: f32,
    max_input: f32,
    _pad1: f32,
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
    tonemap: u32,
    target_size: [f32; 2],
    // WebGL2 requires a uniform buffer size divisible by 16.
    vignette: f32,
    raw_scene: u32,
}

struct BloomMip {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct SceneTargetConfig {
    level: RenderLevel,
    pub(crate) format: wgpu::TextureFormat,
}

impl SceneTargetConfig {
    pub(crate) fn new(level: RenderLevel, output_format: wgpu::TextureFormat) -> Self {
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
    render_textures: crate::render_texture_targets::RenderTextureTargets,
    texture_forward: Option<wgpu::BindGroup>,
    output_size: (u32, u32),

    cam_buf: wgpu::Buffer,
    cam_bg: wgpu::BindGroup,
    pp_buf: wgpu::Buffer,
    tonemap_bindings: TonemapBindings,

    bloom_bgl: wgpu::BindGroupLayout,
    post_bgl: wgpu::BindGroupLayout,

    background_pipeline: Option<SampledPipeline>,
    sprites: SpritePass,
    prefilter_pipeline: wgpu::RenderPipeline,
    downsample_pipeline: wgpu::RenderPipeline,
    upsample_pipeline: wgpu::RenderPipeline,
    post_pipeline: wgpu::RenderPipeline,
    fxaa_post_pipeline: Option<wgpu::RenderPipeline>,
    fxaa: FxaaPass,
    ui_pass: UiPass,
    debug_lines: DebugLinePass,
    ui_status: UiStatus,

    targets: RenderTargets,
    attachments: SceneAttachments,
    msaa4_available: bool,
}

impl HdrPipeline {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        // The caller supplies no adapter, so its actual format support is unknown.
        Self::new_with_shaders(
            device,
            queue,
            output_format,
            width,
            height,
            EngineShaders::STANDARD,
            false,
        )
    }

    pub(crate) fn new_with_level(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        level: RenderLevel,
        msaa4_available: bool,
    ) -> Result<Self, RenderError> {
        Ok(Self::new_with_shaders(
            device,
            queue,
            output_format,
            width,
            height,
            EngineShaders::for_level(level)?,
            msaa4_available,
        ))
    }

    fn new_with_shaders(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        shaders: EngineShaders,
        msaa4_available: bool,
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
                tonemap: 0,
                target_size: [width as f32, height as f32],
                vignette: PostProcessSettings::default().vignette,
                raw_scene: 0,
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let tonemap_bindings = TonemapBindings::new(device, queue, &pp_buf, &sampler);
        let forward_bgl =
            (shaders.level == RenderLevel::Standard).then_some(&tonemap_bindings.layout);
        let texture_forward = forward_bgl.map(|_| {
            let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("phi_linear_view_uniform"),
                contents: bytemuck::bytes_of(&PostProcessUniform {
                    raw_scene: 1,
                    ..PostProcessUniform::zeroed()
                }),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            tonemap_bindings.group_for_uniform(device, &uniform, &sampler)
        });
        let pass_3d = Pass3D::new(
            device,
            queue,
            &shaders,
            target_config.format,
            forward_bgl,
            msaa4_available,
        );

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
            bind_group_layouts: &scene_bind_groups(&cam_bgl, forward_bgl),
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
            SampledPipeline::new(
                device,
                wgpu::RenderPipelineDescriptor {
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
                },
                msaa4_available,
            )
        });

        let sprites = SpritePass::new(
            device,
            &shaders,
            &scene_layout,
            scene_bind_groups(&cam_bgl, forward_bgl),
            target_config.format,
            forward_2d_depth,
            msaa4_available,
        );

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

        let post_tonemap = (shaders.level == RenderLevel::Full).then_some(&tonemap_bindings.layout);
        let post_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_post_layout"),
            bind_group_layouts: &scene_bind_groups(&post_bgl, post_tonemap),
            immediate_size: 0,
        });

        let make_post_pipeline = |format| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
                        format,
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
            })
        };

        let post_pipeline = make_post_pipeline(output_format);
        let fxaa = FxaaPass::new(device, output_format, width, height, shaders.fxaa);
        let fxaa_post_pipeline =
            (fxaa.format() != output_format).then(|| make_post_pipeline(fxaa.format()));

        let ui_pass = UiPass::new(device, queue, output_format, &shaders);
        let debug_lines = DebugLinePass::new(device, output_format, shaders.debug_lines);

        let targets = Self::create_targets(
            device,
            &sampler,
            &bloom_bgl,
            &post_bgl,
            &pp_buf,
            target_config.target_size(width, height),
            target_config,
        );

        let attachments = SceneAttachments::new(
            device,
            target_config.target_size(width, height),
            target_config.format,
            Msaa::Off,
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
            render_textures: crate::render_texture_targets::RenderTextureTargets::new(device),
            texture_forward,
            output_size: (width, height),
            cam_buf,
            cam_bg,
            pp_buf,
            tonemap_bindings,
            bloom_bgl,
            post_bgl,
            background_pipeline,
            sprites,
            prefilter_pipeline,
            downsample_pipeline,
            upsample_pipeline,
            post_pipeline,
            fxaa_post_pipeline,
            fxaa,
            ui_pass,
            debug_lines,
            ui_status: UiStatus::default(),
            targets,
            attachments,
            msaa4_available,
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
        self.output_size = (width, height);
        self.fxaa.resize(width, height);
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
        self.attachments = SceneAttachments::new(
            device,
            (w, h),
            self.target_config.format,
            self.attachments.samples,
        );
    }

    pub(crate) fn render_texture(
        &self,
        id: phi_scene::RenderTextureId,
    ) -> Result<&wgpu::Texture, RenderError> {
        Ok(&self.render_textures.get(id)?.texture)
    }

    pub fn textures(&self) -> &crate::TextureStore {
        &self.textures
    }

    pub fn textures_mut(&mut self) -> &mut crate::TextureStore {
        &mut self.textures
    }
}

mod bloom_pass;
mod frame;
mod fxaa_pass;
mod render_targets;
mod scene_attachments;
mod scene_pass;

#[cfg(test)]
mod tests;
