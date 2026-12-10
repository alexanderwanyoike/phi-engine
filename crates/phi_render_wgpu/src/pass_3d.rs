use crate::mesh_store::MeshStore;
use bytemuck::{Pod, Zeroable};
use phi_core::Mat4;
use phi_render::{FrameDesc, RenderLevel, Vertex3D, MAX_FRAME_LIGHTS};

use crate::ambient_occlusion::AoPass;
use crate::engine_shaders::EngineShaders;
use crate::pipeline_hdr::scene_bind_groups;
use crate::sampled_pipeline::SampledPipeline;
use crate::shadow_pass::ShadowPass;
use crate::sky_light::SkyLight;
use phi_render::Msaa;

use crate::local_light_gpu::LocalLightGpu;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
use crate::mesh_draw::{
    MeshBatches, MeshCull, MeshDrawRange, MeshInstance3D, ShadowInstance3D, MAX_INSTANCES_3D,
};

const INITIAL_SHADOW_INSTANCES: usize = 1024;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyUniform {
    zenith: [f32; 4],
    horizon: [f32; 4],
    horizon_glow: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene3DUniform {
    view_proj: [[f32; 4]; 4],
    camera_pos: [f32; 4],
    sun_dir_intensity: [f32; 4],
    sun_color: [f32; 4],
    sky_ambient: [f32; 4],
    ground_ambient: [f32; 4],
    fog_color: [f32; 4],
    /// x is the fog density. y, z and w are not used.
    fog_params: [f32; 4],
    sky_light: [f32; 4],
}

/// Forward PBR pass for both GPU levels.
pub struct Pass3D {
    sky_buf: wgpu::Buffer,
    sky_bg: wgpu::BindGroup,
    sky_pipeline: SampledPipeline,
    sky_light: SkyLight,

    scene_buf: wgpu::Buffer,
    lights_buf: wgpu::Buffer,
    scene_bg: wgpu::BindGroup,
    pbr_pipelines: [[SampledPipeline; 3]; 2],
    shadows: ShadowPass,
    ao: Option<AoPass>,
    level: RenderLevel,

    instance_buf: wgpu::Buffer,
    shadow_instance_buf: wgpu::Buffer,
    shadow_instance_capacity: usize,
    batches: MeshBatches,
    meshes: MeshStore,
}

impl Pass3D {
    pub fn new(
        device: &wgpu::Device,
        shaders: &EngineShaders,
        scene_format: wgpu::TextureFormat,
        forward_bgl: Option<&wgpu::BindGroupLayout>,
        msaa4_available: bool,
    ) -> Self {
        let sky_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_sky3d_buf"),
            size: std::mem::size_of::<SkyUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sky_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_sky3d_bgl"),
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
        });

        let sky_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_sky3d_bg"),
            layout: &sky_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: sky_buf.as_entire_binding(),
            }],
        });

        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sky3d_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.sky3d.into()),
        });

        let sky_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sky3d_layout"),
            bind_group_layouts: &scene_bind_groups(&sky_bgl, forward_bgl),
            immediate_size: 0,
        });

        let sky_pipeline = SampledPipeline::new(
            device,
            wgpu::RenderPipelineDescriptor {
                label: Some("phi_sky3d_pipeline"),
                layout: Some(&sky_layout),
                vertex: wgpu::VertexState {
                    module: &sky_shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &sky_shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: scene_format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
            msaa4_available,
        );

        let scene_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_scene3d_buf"),
            size: std::mem::size_of::<Scene3DUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let lights_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_local_lights_buf"),
            size: std::mem::size_of::<[LocalLightGpu; MAX_FRAME_LIGHTS]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sky_light = SkyLight::new(device, shaders.level, shaders.sky_cube_filter);
        let scene_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_scene3d_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ]
            .into_iter()
            .chain(SkyLight::sample_layout_entries())
            .collect::<Vec<_>>(),
        });

        let scene_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_scene3d_bg"),
            layout: &scene_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: lights_buf.as_entire_binding(),
                },
            ]
            .into_iter()
            .chain(sky_light.sample_entries())
            .collect::<Vec<_>>(),
        });

        let pbr_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_pbr3d_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.pbr3d.into()),
        });

        let mesh_vertices = [
            Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex3D>() as wgpu::BufferAddress,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x3,
                    1 => Float32x3,
                    11 => Float32x2,
                    12 => Float32x4,
                ],
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<MeshInstance3D>() as wgpu::BufferAddress,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![
                    2 => Float32x4,
                    3 => Float32x4,
                    4 => Float32x4,
                    5 => Float32x4,
                    6 => Float32x4,
                    7 => Float32x4,
                    8 => Float32x4,
                    9 => Uint32x4,
                    10 => Uint32,
                    13 => Uint32x2,
                ],
            }),
        ];
        let shadow_vertices = [
            mesh_vertices[0].clone(),
            Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<ShadowInstance3D>() as wgpu::BufferAddress,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![
                    2 => Float32x4,
                    3 => Float32x4,
                    4 => Float32x4,
                    5 => Float32x4,
                ],
            }),
        ];
        let shadows = ShadowPass::new(device, shaders.shadow_depth, &shadow_vertices);
        let ao = (shaders.level == RenderLevel::Full)
            .then(|| AoPass::new(device, &pbr_shader, &scene_bgl, &mesh_vertices));
        let mut shadowed_scene_layout =
            vec![Some(&scene_bgl), forward_bgl, Some(&shadows.sample_layout)];
        if let Some(ao) = &ao {
            shadowed_scene_layout.push(Some(&ao.sample_layout));
        }
        let pbr_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_pbr3d_layout"),
            bind_group_layouts: &shadowed_scene_layout,
            immediate_size: 0,
        });

        let pbr_pipelines = [false, true].map(|transparent| {
            MeshCull::ALL.map(|cull| {
                SampledPipeline::new(
                    device,
                    wgpu::RenderPipelineDescriptor {
                        label: Some("phi_pbr3d_pipeline"),
                        layout: Some(&pbr_layout),
                        vertex: wgpu::VertexState {
                            module: &pbr_shader,
                            entry_point: Some("vs_main"),
                            buffers: &mesh_vertices,
                            compilation_options: Default::default(),
                        },
                        fragment: Some(wgpu::FragmentState {
                            module: &pbr_shader,
                            entry_point: Some("fs_main"),
                            targets: &[Some(wgpu::ColorTargetState {
                                format: scene_format,
                                blend: transparent.then_some(wgpu::BlendState::ALPHA_BLENDING),
                                write_mask: wgpu::ColorWrites::ALL,
                            })],
                            compilation_options: Default::default(),
                        }),
                        primitive: wgpu::PrimitiveState {
                            topology: wgpu::PrimitiveTopology::TriangleList,
                            cull_mode: cull.face(),
                            ..Default::default()
                        },
                        depth_stencil: Some(wgpu::DepthStencilState {
                            format: DEPTH_FORMAT,
                            depth_write_enabled: Some(!transparent),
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
            })
        });

        let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_instances_3d"),
            size: (MAX_INSTANCES_3D * std::mem::size_of::<MeshInstance3D>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let shadow_instance_buf =
            Self::create_shadow_instance_buf(device, INITIAL_SHADOW_INSTANCES);
        let meshes = MeshStore::new(device);

        Self {
            sky_buf,
            sky_bg,
            sky_pipeline,
            sky_light,
            scene_buf,
            lights_buf,
            scene_bg,
            pbr_pipelines,
            shadows,
            ao,
            level: shaders.level,
            instance_buf,
            shadow_instance_buf,
            shadow_instance_capacity: INITIAL_SHADOW_INSTANCES,
            batches: MeshBatches::default(),
            meshes,
        }
    }

    fn create_shadow_instance_buf(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_shadow_instances_3d"),
            size: (capacity * std::mem::size_of::<ShadowInstance3D>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        size: (u32, u32),
    ) {
        self.meshes.prepare(device, frame);
        let aspect = size.0 as f32 / size.1 as f32;
        self.shadows
            .prepare(device, queue, frame, self.level, aspect);
        let cam = &frame.camera_3d;
        let sun = &frame.sun;
        let environment = &frame.environment;

        queue.write_buffer(
            &self.sky_buf,
            0,
            bytemuck::bytes_of(&SkyUniform {
                zenith: environment.sky_zenith.to_array(),
                horizon: environment.sky_horizon.to_array(),
                horizon_glow: environment.sky_horizon_glow.to_array(),
            }),
        );

        let view = Mat4::look_at_rh(cam.position, cam.target, cam.up);
        let proj = Mat4::perspective_rh(
            cam.fov_y_degrees.to_radians(),
            aspect.max(0.1),
            cam.near,
            cam.far,
        );
        let view_proj = proj * view;
        if let Some(ao) = &mut self.ao {
            ao.prepare(device, queue, frame, size, (view, proj));
        }

        let mut lights = [LocalLightGpu::zeroed(); MAX_FRAME_LIGHTS];
        for (slot, light) in lights.iter_mut().zip(frame.local_lights()) {
            *slot = light.into();
        }
        queue.write_buffer(&self.lights_buf, 0, bytemuck::cast_slice(&lights));

        let dir = sun.direction.normalize_or_zero();
        let uniform = Scene3DUniform {
            view_proj: view_proj.to_cols_array_2d(),
            camera_pos: [cam.position.x, cam.position.y, cam.position.z, 1.0],
            sun_dir_intensity: [dir.x, dir.y, dir.z, sun.intensity],
            sun_color: sun.color.to_array(),
            sky_ambient: environment.sky_ambient.to_array(),
            ground_ambient: environment.ground_ambient.to_array(),
            fog_color: environment.fog_color.to_array(),
            fog_params: [environment.fog_density, 0.0, 0.0, 0.0],
            sky_light: self.sky_light.prepare(queue, environment),
        };
        queue.write_buffer(&self.scene_buf, 0, bytemuck::bytes_of(&uniform));

        self.batches.prepare(
            frame,
            &self.meshes,
            view,
            view_proj,
            self.shadows.slot_frustums(),
        );
        if !self.batches.instances.is_empty() {
            queue.write_buffer(
                &self.instance_buf,
                0,
                bytemuck::cast_slice(&self.batches.instances),
            );
        }
        if !self.batches.shadow_instances.is_empty() {
            let needed = self.batches.shadow_instances.len();
            if needed > self.shadow_instance_capacity {
                let new_capacity = needed.next_power_of_two();
                self.shadow_instance_buf = Self::create_shadow_instance_buf(device, new_capacity);
                self.shadow_instance_capacity = new_capacity;
            }
            queue.write_buffer(
                &self.shadow_instance_buf,
                0,
                bytemuck::cast_slice(&self.batches.shadow_instances),
            );
        }
    }

    pub fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        forward_bg: Option<&wgpu::BindGroup>,
        samples: Msaa,
    ) {
        // Sky dome background
        rpass.set_pipeline(self.sky_pipeline.for_samples(samples));
        rpass.set_bind_group(0, &self.sky_bg, &[]);
        if let Some(bg) = forward_bg {
            rpass.set_bind_group(1, bg, &[]);
        }
        rpass.draw(0..3, 0..1);

        // Instanced PBR meshes
        if self.batches.ranges.is_empty() {
            return;
        }
        rpass.set_bind_group(0, &self.scene_bg, &[]);
        if let Some(bg) = forward_bg {
            rpass.set_bind_group(1, bg, &[]);
        }
        rpass.set_bind_group(2, &self.shadows.sample_group, &[]);
        if let Some(ao) = &self.ao {
            rpass.set_bind_group(3, ao.sample_group(), &[]);
        }
        rpass.set_vertex_buffer(1, self.instance_buf.slice(..));
        let mut current_pass = None;
        for draw in &self.batches.ranges {
            if current_pass != Some(draw.pass) {
                rpass.set_pipeline(
                    self.pbr_pipelines[usize::from(draw.pass.transparent)][draw.pass.cull as usize]
                        .for_samples(samples),
                );
                current_pass = Some(draw.pass);
            }
            self.draw_mesh(rpass, draw);
        }
    }

    pub(crate) fn draw_shadow(&self, encoder: &mut wgpu::CommandEncoder) {
        if let Some(mut pass) = self.shadows.begin(encoder) {
            if !self.batches.shadow_instances.is_empty() {
                pass.set_vertex_buffer(1, self.shadow_instance_buf.slice(..));
                let slot_count = self.shadows.slot_count();
                for (index, slot_draws) in
                    self.batches.shadow_slots[..slot_count].iter().enumerate()
                {
                    if slot_draws.is_empty() {
                        continue;
                    }
                    self.shadows.set_slot(&mut pass, index);
                    for draw in slot_draws {
                        if let Some(gpu_mesh) = self.meshes.get(draw.mesh) {
                            pass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
                            pass.set_index_buffer(gpu_mesh.ib.slice(..), gpu_mesh.index_format);
                            pass.draw_indexed(0..gpu_mesh.index_count, 0, draw.instances.clone());
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn update_sky_light(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.sky_light.update(encoder);
    }

    pub(crate) fn draw_ao(&self, encoder: &mut wgpu::CommandEncoder) {
        if let Some(ao) = &self.ao {
            if let Some(mut pass) = ao.begin(encoder) {
                pass.set_bind_group(0, &self.scene_bg, &[]);
                pass.set_vertex_buffer(1, self.instance_buf.slice(..));
                let mut current_cull = None;
                for draw in self
                    .batches
                    .ranges
                    .iter()
                    .filter(|draw| !draw.pass.transparent)
                {
                    if current_cull != Some(draw.pass.cull) {
                        if let Some(pipeline) = ao.prepass_pipeline(draw.pass.cull) {
                            pass.set_pipeline(pipeline);
                            current_cull = Some(draw.pass.cull);
                        } else {
                            continue;
                        }
                    }
                    self.draw_mesh(&mut pass, draw);
                }
            }
            ao.compute(encoder);
        }
    }

    fn draw_mesh(&self, rpass: &mut wgpu::RenderPass<'_>, draw: &MeshDrawRange) {
        if let Some(gpu_mesh) = self.meshes.get(draw.mesh) {
            rpass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
            rpass.set_index_buffer(gpu_mesh.ib.slice(..), gpu_mesh.index_format);
            rpass.draw_indexed(0..gpu_mesh.index_count, 0, draw.instances.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Scene3DUniform;

    #[test]
    fn the_scene_uniform_has_the_size_of_the_shader_struct() {
        let module = wgpu::naga::front::wgsl::parse_str(include_str!(concat!(
            env!("OUT_DIR"),
            "/pbr3d-standard.wgsl"
        )))
        .expect("the 3D shader parses");
        let (_, scene) = module
            .global_variables
            .iter()
            .find(|(_, variable)| variable.name.as_deref() == Some("scene"))
            .expect("the 3D shader has the scene uniform");
        let size = module.types[scene.ty].inner.size(module.to_ctx());
        assert_eq!(size as usize, std::mem::size_of::<Scene3DUniform>());
    }
}
