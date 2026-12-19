use bytemuck::{Pod, Zeroable};
use phi_core::Mat4;
use phi_render::{AmbientOcclusion, FrameDesc, RenderLevel};

use crate::{mesh_draw::MeshCull, pass_3d::DEPTH_FORMAT};

mod targets;
use targets::{AoTargets, PrepassTargets};

const MIN_STORAGE_TEXTURES: u32 = 5;
const NORMAL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const FLOAT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
const EDGE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Uint;

pub(crate) fn available(level: RenderLevel, limits: &wgpu::Limits) -> bool {
    level == RenderLevel::Full
        && limits.max_storage_textures_per_shader_stage >= MIN_STORAGE_TEXTURES
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct AoView {
    inverse_projection: [[f32; 4]; 4],
    view: [[f32; 4]; 4],
    viewport: [u32; 2],
    projection_x: f32,
    projection_y: f32,
    slices: u32,
    samples: u32,
    far_depth: f32,
    padding: u32,
}

struct ComputePass {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl ComputePass {
    fn new(
        device: &wgpu::Device,
        source: &str,
        entry: &str,
        bindings: &[wgpu::BindingType],
    ) -> Self {
        let entries: Vec<_> = bindings
            .iter()
            .enumerate()
            .map(|(index, &ty)| wgpu::BindGroupLayoutEntry {
                binding: index as u32,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty,
                count: None,
            })
            .collect();
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(entry),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(entry),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(entry),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(entry),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        });
        Self { pipeline, layout }
    }

    fn dispatch(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        group: &wgpu::BindGroup,
        workgroups: (u32, u32),
    ) {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.dispatch_workgroups(workgroups.0, workgroups.1, 1);
    }
}

fn sampled(sample_type: wgpu::TextureSampleType) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type,
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn storage(format: wgpu::TextureFormat) -> wgpu::BindingType {
    wgpu::BindingType::StorageTexture {
        access: wgpu::StorageTextureAccess::WriteOnly,
        format,
        view_dimension: wgpu::TextureViewDimension::D2,
    }
}

fn uniform() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

struct AoCompute {
    depth: ComputePass,
    visibility: ComputePass,
    denoise: ComputePass,
    view: wgpu::Buffer,
    targets: Option<AoTargets>,
}

pub(crate) type AoPrepassPipelines = [[wgpu::RenderPipeline; 3]; 2];

pub(crate) fn make_prepass_pipelines(
    device: &wgpu::Device,
    shaders: &[wgpu::ShaderModule; 2],
    scene_layouts: &[wgpu::BindGroupLayout; 2],
    mesh_vertices: &[Option<wgpu::VertexBufferLayout<'_>>],
    material_layout: &wgpu::BindGroupLayout,
) -> AoPrepassPipelines {
    [0, 1].map(|variant| {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_ao_prepass"),
            bind_group_layouts: &[
                Some(&scene_layouts[variant]),
                None,
                None,
                Some(material_layout),
            ],
            immediate_size: 0,
        });
        let shader = &shaders[variant];
        MeshCull::ALL.map(|cull| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("phi_ao_prepass"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some("vs_main"),
                    buffers: &mesh_vertices[..2 + variant],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some("fs_ao_prepass"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: NORMAL_FORMAT,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull.face(),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        })
    })
}

impl AoCompute {
    fn new(device: &wgpu::Device) -> Self {
        let float = sampled(wgpu::TextureSampleType::Float { filterable: false });
        let uint = sampled(wgpu::TextureSampleType::Uint);
        let float_output = storage(FLOAT_FORMAT);
        let edge_output = storage(EDGE_FORMAT);
        Self {
            depth: ComputePass::new(
                device,
                include_str!(concat!(env!("OUT_DIR"), "/ao_depth-full.wgsl")),
                "preprocess_depth",
                &[
                    sampled(wgpu::TextureSampleType::Depth),
                    float_output,
                    float_output,
                    float_output,
                    float_output,
                    float_output,
                    uniform(),
                ],
            ),
            visibility: ComputePass::new(
                device,
                include_str!(concat!(env!("OUT_DIR"), "/ao_visibility-full.wgsl")),
                "ssao",
                &[float, float, float_output, edge_output, uniform()],
            ),
            denoise: ComputePass::new(
                device,
                include_str!(concat!(env!("OUT_DIR"), "/ao_denoise-full.wgsl")),
                "denoise",
                &[float, uint, float_output],
            ),
            view: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("phi_ao_view"),
                size: size_of::<AoView>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            targets: None,
        }
    }
}

pub(crate) struct AoPass {
    prepass: AoPrepassPipelines,
    targets: Option<PrepassTargets>,
    pub(crate) screen_reads: bool,
    fallback: wgpu::TextureView,
    compute: Option<AoCompute>,
    active: bool,
}

impl AoPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        shaders: &[wgpu::ShaderModule; 2],
        scene_layouts: &[wgpu::BindGroupLayout; 2],
        mesh_vertices: &[Option<wgpu::VertexBufferLayout<'_>>],
        material_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let fallback = targets::texture(
            device,
            (1, 1),
            1,
            FLOAT_FORMAT,
            wgpu::TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let compute =
            available(RenderLevel::Full, &device.limits()).then(|| AoCompute::new(device));
        Self {
            prepass: make_prepass_pipelines(
                device,
                shaders,
                scene_layouts,
                mesh_vertices,
                material_layout,
            ),
            targets: None,
            screen_reads: false,
            fallback,
            compute,
            active: false,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        size: (u32, u32),
        matrices: (Mat4, Mat4),
    ) {
        let quality = frame
            .graphics
            .effective_ambient_occlusion(RenderLevel::Full, self.compute.is_some());
        self.active = quality != AmbientOcclusion::Off
            && frame
                .meshes
                .iter()
                .any(|mesh| frame.camera_3d.layer_mask.includes(mesh.layer_bit));
        if !self.active && !self.screen_reads {
            return;
        }
        if self
            .targets
            .as_ref()
            .is_none_or(|targets| targets.size != size)
        {
            self.targets = Some(PrepassTargets::new(device, size));
            if let Some(compute) = &mut self.compute {
                compute.targets = None;
            }
        }
        if !self.active {
            return;
        }
        let Some(compute) = &mut self.compute else {
            return;
        };
        if compute.targets.is_none() {
            compute.targets = Some(AoTargets::new(
                device,
                compute,
                self.targets.as_ref().expect("active prepass"),
            ));
        }
        let (slices, samples) = sample_counts(quality);
        let camera = &frame.camera_3d;
        let (view, projection) = matrices;
        queue.write_buffer(
            &compute.view,
            0,
            bytemuck::bytes_of(&AoView {
                inverse_projection: projection.inverse().to_cols_array_2d(),
                view: view.to_cols_array_2d(),
                viewport: [size.0, size.1],
                projection_x: projection.x_axis.x,
                projection_y: projection.y_axis.y,
                slices,
                samples,
                far_depth: camera.far,
                padding: 0,
            }),
        );
    }

    pub(crate) fn begin<'a>(
        &'a self,
        encoder: &'a mut wgpu::CommandEncoder,
    ) -> Option<wgpu::RenderPass<'a>> {
        if !self.active && !self.screen_reads {
            return None;
        }
        let targets = self.targets.as_ref()?;
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_ao_prepass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &targets.normals,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        Some(pass)
    }

    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    pub(crate) fn is_active(&self) -> bool {
        self.active || self.screen_reads
    }

    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    pub(crate) fn screen_views(&self) -> Option<(&wgpu::TextureView, &wgpu::TextureView)> {
        let targets = self.targets.as_ref()?;
        self.screen_reads
            .then_some((&targets.depth, &targets.normals))
    }

    /// The depth of the opaque meshes from the prepass of this frame, when the prepass runs.
    pub(crate) fn depth_view(&self) -> Option<&wgpu::TextureView> {
        let targets = self.targets.as_ref()?;
        (self.active || self.screen_reads).then_some(&targets.depth)
    }

    pub(crate) fn prepass_pipeline(&self, cull: MeshCull, skinned: bool) -> &wgpu::RenderPipeline {
        &self.prepass[usize::from(skinned)][cull as usize]
    }

    pub(crate) fn compute(&self, encoder: &mut wgpu::CommandEncoder) {
        if !self.active {
            return;
        }
        let Some(compute) = &self.compute else {
            return;
        };
        let Some(targets) = &compute.targets else {
            return;
        };
        let (w, h) = self.targets.as_ref().expect("active prepass").size;
        compute.depth.dispatch(
            encoder,
            &targets.depth_group,
            (w.div_ceil(16), h.div_ceil(16)),
        );
        compute.visibility.dispatch(
            encoder,
            &targets.visibility_group,
            (w.div_ceil(8), h.div_ceil(8)),
        );
        compute.denoise.dispatch(
            encoder,
            &targets.denoise_group,
            (w.div_ceil(8), h.div_ceil(8)),
        );
    }

    pub(crate) fn sample_layout_entry() -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry {
            binding: 3,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: sampled(wgpu::TextureSampleType::Float { filterable: false }),
            count: None,
        }
    }

    pub(crate) fn fallback_view(&self) -> &wgpu::TextureView {
        &self.fallback
    }

    pub(crate) fn sample_view(&self) -> &wgpu::TextureView {
        if self.active {
            if let Some(targets) = self
                .compute
                .as_ref()
                .and_then(|compute| compute.targets.as_ref())
            {
                return &targets.visibility;
            }
        }
        &self.fallback
    }
}

fn sample_counts(quality: AmbientOcclusion) -> (u32, u32) {
    match quality {
        AmbientOcclusion::Off => (0, 0),
        AmbientOcclusion::Low => (1, 2),
        AmbientOcclusion::Medium => (2, 2),
        AmbientOcclusion::High => (3, 3),
        AmbientOcclusion::Ultra => (9, 3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ao_needs_full_and_five_storage_textures() {
        let mut limits = wgpu::Limits {
            max_storage_textures_per_shader_stage: 4,
            ..Default::default()
        };
        assert!(!available(RenderLevel::Full, &limits));
        limits.max_storage_textures_per_shader_stage = 5;
        assert!(available(RenderLevel::Full, &limits));
        assert!(!available(RenderLevel::Standard, &limits));
        assert!(!available(RenderLevel::Basic, &limits));
    }
}
