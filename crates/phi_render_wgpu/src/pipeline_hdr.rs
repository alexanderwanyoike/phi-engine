use std::sync::Mutex;

use crate::camera_2d_resources::Camera2DResources;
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
use crate::particle_batch::ParticleBatch;
use crate::particle_pass::{ParticleLayouts, ParticlePass};
use crate::pass_3d::{MeshDrawRange, Pass3D, DEPTH_FORMAT};
use crate::sampled_pipeline::SampledPipeline;
use crate::sprite_batch::SpriteBatch;
use crate::sprite_pass::SpritePass;
use crate::ui_emissive_pass::UiEmissivePass;
use crate::ui_pass::{RenderTextureColour, UiPass, UiSite};
use crate::ui_text_error::UiTextError;
use fxaa_pass::FxaaPass;
use scene_attachments::SceneAttachments;

pub const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const STANDARD_BLOOM_MIP_COUNT: usize = 4;
// Reserve space below the f16 maximum for rounding in the additive bloom chain.
const HDR_BLOOM_SUM_LIMIT: f32 = 65000.0;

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
    texture_feedback: crate::texture_feedback::TextureFeedback,
    output_size: (u32, u32),

    camera_2d: Camera2DResources,
    pp_buf: wgpu::Buffer,
    tonemap_bindings: TonemapBindings,

    bloom_bgl: wgpu::BindGroupLayout,
    post_bgl: wgpu::BindGroupLayout,

    background_pipeline: Option<SampledPipeline>,
    sprites: SpritePass,
    particles: ParticlePass,
    prefilter_pipeline: wgpu::RenderPipeline,
    downsample_pipeline: wgpu::RenderPipeline,
    upsample_pipeline: wgpu::RenderPipeline,
    post_pipeline: wgpu::RenderPipeline,
    fxaa_post_pipeline: Option<wgpu::RenderPipeline>,
    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    screen: screen::ScreenPass,
    fxaa: FxaaPass,
    ui_pass: UiPass,
    /// The draw site of the bloom layers, in the scene format.
    ui_scene_site: UiSite,
    ui_emissive: UiEmissivePass,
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

    #[cfg(all(test, feature = "shader-composer"))]
    pub(crate) fn sky_light_generations(&self) -> u32 {
        self.pass_3d.sky_light_generations()
    }

    pub(crate) fn material_states(&self) -> phi_render::MaterialStates {
        let states = self.pass_3d.material_states();
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        let states = self.screen.states(states);
        states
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
            self.attachments.sample_depth,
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
mod build;
mod frame;
mod fxaa_pass;
mod render_targets;
mod scene_attachments;
mod scene_pass;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod screen;
mod texture_views;

#[cfg(test)]
mod tests;
