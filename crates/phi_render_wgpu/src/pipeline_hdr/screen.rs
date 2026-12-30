mod effect;
mod targets;

use crate::{render_texture_targets::RenderTextureTargets, RenderError, TextureStore};
use effect::Effect;
use phi_asset::Handle;
use phi_render::{
    FrameDesc, MaterialState, MaterialStates, Msaa, RenderLevel, RenderTextureDesc, ShaderError,
};
use phi_scene::{GameMaterial, MaterialKind, ScreenStage};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use targets::StageTargets;

struct CachedEffect {
    source: Arc<GameMaterial>,
    format: wgpu::TextureFormat,
    /// The effect of `source`, or the last good one when `source` has an error.
    effect: Option<Effect>,
    error: Option<ShaderError>,
}

#[derive(Default)]
struct Stage {
    files: Vec<Handle<GameMaterial>>,
    targets: StageTargets,
}

pub(super) struct ScreenPass {
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    black: wgpu::TextureView,
    empty_depth: wgpu::TextureView,
    sampler: wgpu::Sampler,
    nearest_depth: wgpu::Sampler,
    cache: HashMap<Handle<GameMaterial>, CachedEffect>,
    targets: Vec<RenderTextureDesc>,
    warned: HashSet<phi_asset::AssetPath>,
    before: Stage,
    after: Stage,
    pub(super) prepass: bool,
    pub(super) sample_depth: bool,
}

pub(super) struct ScreenContext<'a> {
    pub device: &'a wgpu::Device,
    pub images: &'a TextureStore,
    pub targets: &'a RenderTextureTargets,
    pub depth: Option<&'a wgpu::TextureView>,
    pub normals: Option<&'a wgpu::TextureView>,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct FrameUniform {
    scene_size: [f32; 2],
    near: f32,
    far: f32,
    time: f32,
    depth: u32,
    normals: u32,
    padding: u32,
}

impl ScreenPass {
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue, level: RenderLevel) -> Self {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            ty,
            visibility: wgpu::ShaderStages::FRAGMENT,
            count: None,
        };
        let texture = |sample_type| wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let colour = texture(wgpu::TextureSampleType::Float { filterable: false });
        let depth = if level == RenderLevel::Full {
            texture(wgpu::TextureSampleType::Depth)
        } else {
            colour
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_screen_inputs"),
            entries: &[
                entry(0, colour),
                entry(1, depth),
                entry(2, colour),
                entry(
                    4,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                ),
                entry(
                    3,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        });
        let empty_depth = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("phi_screen_empty_depth"),
                size: wgpu::Extent3d::default(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: super::DEPTH_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_screen_frame"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let black = crate::material_bindings::solid_map(device, queue, "phi_screen_black", [0; 4]);
        let sampler = crate::material_bindings::game_sampler(device);
        Self {
            layout,
            uniform,
            black,
            sampler,
            // WebGL depth textures need an explicit nearest sampler. The default GL filter is linear.
            nearest_depth: device.create_sampler(&wgpu::SamplerDescriptor::default()),
            empty_depth,
            cache: HashMap::new(),
            targets: Vec::new(),
            warned: HashSet::new(),
            before: Stage::default(),
            after: Stage::default(),
            prepass: false,
            sample_depth: false,
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        config: super::SceneTargetConfig,
        output: ((u32, u32), wgpu::TextureFormat),
        samples: Msaa,
    ) {
        let (size, format) = output;
        self.before.files.clear();
        self.after.files.clear();
        self.prepass = false;
        self.sample_depth = false;
        if self.targets != frame.render_textures {
            self.cache.clear();
            self.targets.clone_from(&frame.render_textures);
        }
        self.cache.retain(|handle, cached| {
            frame.assets.materials.get(*handle).is_some_and(|asset| {
                Arc::ptr_eq(asset, &cached.source) || frame.screen_effects.contains(handle)
            })
        });
        let full = config.level == RenderLevel::Full;
        for &handle in &frame.screen_effects {
            let Some(asset) = frame.assets.materials.get(handle) else {
                continue;
            };
            let MaterialKind::Screen(stage) = asset.kind() else {
                continue;
            };
            let (list, target) = match stage {
                ScreenStage::BeforeTonemap => (&mut self.before, config.format),
                ScreenStage::AfterTonemap => (&mut self.after, format),
            };
            let current = self.cache.get(&handle).is_some_and(|cached| {
                cached.format == target && Arc::ptr_eq(asset, &cached.source)
            });
            if !current {
                let old = self.cache.remove(&handle);
                let (effect, error) =
                    match Effect::new(device, &self.layout, asset, config.level, target, frame) {
                        Ok(effect) => (Some(effect), None),
                        Err(error) => {
                            tracing::error!(%error,"Cannot prepare screen material");
                            let last_good = old
                                .filter(|old| old.format == target)
                                .and_then(|old| old.effect);
                            (last_good, Some(error))
                        }
                    };
                let cached = CachedEffect {
                    source: asset.clone(),
                    format: target,
                    effect,
                    error,
                };
                self.cache.insert(handle, cached);
            }
            let Some(effect) = &self.cache[&handle].effect else {
                continue;
            };
            list.files.push(handle);
            self.prepass |= full && (effect.inputs.depth || effect.inputs.normals);
            self.sample_depth |= !full && effect.inputs.depth && samples == Msaa::Off;
            if !full
                && samples != Msaa::Off
                && effect.inputs.depth
                && self.warned.insert(asset.shader().path().clone())
            {
                tracing::warn!("{} reads depth, but Standard has no frame depth with MSAA. Use FXAA on Standard.",asset.shader().path());
            }
        }
        let scene_size = config.target_size(size.0, size.1);
        self.before.targets.resize(
            device,
            scene_size,
            config.format,
            usize::from(!self.before.files.is_empty()),
        );
        self.after
            .targets
            .resize(device, size, format, self.after.files.len().min(2));
        if self.active() {
            queue.write_buffer(
                &self.uniform,
                0,
                bytemuck::bytes_of(&FrameUniform {
                    scene_size: [scene_size.0 as f32, scene_size.1 as f32],
                    near: frame.camera_3d.near,
                    far: frame.camera_3d.far,
                    time: frame.time,
                    depth: u32::from(full || samples == Msaa::Off),
                    normals: u32::from(full),
                    padding: 0,
                }),
            );
        }
    }

    pub(super) fn upload_images(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        images: &mut TextureStore,
    ) -> Result<(), RenderError> {
        for file in self.before.files.iter().chain(&self.after.files) {
            self.effect(file)
                .upload_images(device, queue, frame, images)?;
        }
        Ok(())
    }

    fn effect(&self, file: &Handle<GameMaterial>) -> &Effect {
        self.cache[file]
            .effect
            .as_ref()
            .expect("only ready effects are scheduled")
    }

    pub(super) fn active(&self) -> bool {
        !self.before.files.is_empty() || !self.after.files.is_empty()
    }
    fn stage(&self, stage: ScreenStage) -> &Stage {
        match stage {
            ScreenStage::BeforeTonemap => &self.before,
            ScreenStage::AfterTonemap => &self.after,
        }
    }
    pub(super) fn input<'a>(
        &'a self,
        stage: ScreenStage,
        output: &'a wgpu::TextureView,
    ) -> &'a wgpu::TextureView {
        let stage = self.stage(stage);
        stage.targets.input(stage.files.len(), output)
    }
    pub(super) fn states(&self, base: MaterialStates) -> MaterialStates {
        if self.cache.is_empty() {
            return base;
        }
        let effects = self.cache.values().map(|cached| {
            let state = match &cached.error {
                None => MaterialState::Ready,
                Some(error) => MaterialState::Failed(error.clone()),
            };
            (cached.source.path().clone(), state)
        });
        // The last state of a path wins, and `base` has the load errors of the material files.
        effects
            .chain(base.iter().map(|(p, s)| (p.clone(), s.clone())))
            .collect()
    }
    pub(super) fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        stage: ScreenStage,
        context: &ScreenContext<'_>,
        output: &wgpu::TextureView,
    ) -> Result<(), RenderError> {
        let stage = self.stage(stage);
        for (i, file) in stage.files.iter().enumerate() {
            let remaining = stage.files.len() - i;
            let effect = self.effect(file);
            let source = stage.targets.input(remaining, output);
            let destination = stage.targets.input(remaining - 1, output);
            let view = |binding, texture| wgpu::BindGroupEntry {
                binding,
                resource: wgpu::BindingResource::TextureView(texture),
            };
            let group = context
                .device
                .create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("phi_screen_frame"),
                    layout: &self.layout,
                    entries: &[
                        view(0, source),
                        view(1, context.depth.unwrap_or(&self.empty_depth)),
                        view(2, context.normals.unwrap_or(&self.black)),
                        wgpu::BindGroupEntry {
                            binding: 4,
                            resource: wgpu::BindingResource::Sampler(&self.nearest_depth),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: self.uniform.as_entire_binding(),
                        },
                    ],
                });
            let params = effect.bindings(self, context)?;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_screen"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: destination,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&effect.pipeline);
            pass.set_bind_group(0, &group, &[]);
            if let Some(params) = &params {
                pass.set_bind_group(3, params, &[]);
            }
            pass.draw(0..3, 0..1);
        }
        Ok(())
    }
}
