use crate::joint_buffer::JointBuffer;
use crate::mesh_store::MeshStore;
use crate::scene_mesh_bindings::SceneMeshBindings;
use crate::skin_vertex::SkinVertex;
use bytemuck::{Pod, Zeroable};
use phi_core::{Mat4, Vec4};
use phi_render::{FrameDesc, RenderLevel, SkinningWarnings, Vertex3D, MAX_FRAME_LIGHTS};

use crate::ambient_occlusion::AoPass;
use crate::engine_shaders::EngineShaders;
use crate::lighting_bindings::LightingBindings;
use crate::material_bindings::MaterialBindings;
use crate::pipeline_hdr::scene_bind_groups;
use crate::sampled_pipeline::SampledPipeline;
use crate::shadow_pass::ShadowPass;
use crate::sky_light::SkyLight;
use crate::{ImageColorSpace, RenderError, TextureStore};
use phi_render::Msaa;
use phi_scene::TextureLink;

use crate::local_light_gpu::LocalLightGpu;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub(crate) use crate::mesh_draw::MeshDrawRange;
use crate::mesh_draw::{MeshBatches, MeshCull, MeshInstance3D, MAX_INSTANCES_3D};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyUniform {
    zenith: [f32; 4],
    horizon: [f32; 4],
    horizon_glow: [f32; 4],
    inverse_sky: [[f32; 4]; 4],
    procedural: u32,
    padding: [u32; 3],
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
    scene_bindings: SceneMeshBindings,
    joints: JointBuffer,
    pbr_pipelines: [[[SampledPipeline; 3]; 2]; 2],
    shadows: ShadowPass,
    lighting: LightingBindings,
    materials: MaterialBindings,
    ao: Option<AoPass>,
    level: RenderLevel,

    instance_buf: wgpu::Buffer,
    meshes: MeshStore,
    skin_warnings: SkinningWarnings,
}

impl Pass3D {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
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
        let joints = JointBuffer::new(device, shaders.level);
        let scene_bindings = SceneMeshBindings::new(
            device,
            &scene_buf,
            &lights_buf,
            &sky_light,
            &joints,
            shaders.level,
        );

        let pbr_shaders = shaders.pbr3d.map(|source| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("phi_pbr3d_shader"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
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
            Some(SkinVertex::layout()),
        ];
        let shadows = ShadowPass::new(
            device,
            shaders.shadow_depth,
            &mesh_vertices,
            &joints,
            shaders.level,
        );
        let materials = MaterialBindings::new(device, queue);
        let ao = (shaders.level == RenderLevel::Full).then(|| {
            AoPass::new(
                device,
                &pbr_shaders,
                &scene_bindings.layouts,
                &mesh_vertices,
                &materials.layout,
            )
        });
        let lighting = LightingBindings::new(device, &shadows, ao.as_ref());
        let pbr_pipelines = [false, true].map(|skinned| {
            let variant = usize::from(skinned);
            let shadowed_scene_layout = [
                Some(&scene_bindings.layouts[variant]),
                forward_bgl,
                Some(&lighting.layout),
                Some(&materials.layout),
            ];
            let pbr_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("phi_pbr3d_layout"),
                bind_group_layouts: &shadowed_scene_layout,
                immediate_size: 0,
            });
            let pbr_shader = &pbr_shaders[variant];
            [false, true].map(|transparent| {
                MeshCull::ALL.map(|cull| {
                    SampledPipeline::new(
                        device,
                        wgpu::RenderPipelineDescriptor {
                            label: Some("phi_pbr3d_pipeline"),
                            layout: Some(&pbr_layout),
                            vertex: wgpu::VertexState {
                                module: pbr_shader,
                                entry_point: Some("vs_main"),
                                buffers: &mesh_vertices[..2 + variant],
                                compilation_options: Default::default(),
                            },
                            fragment: Some(wgpu::FragmentState {
                                module: pbr_shader,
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
            })
        });

        let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_instances_3d"),
            size: (MAX_INSTANCES_3D * std::mem::size_of::<MeshInstance3D>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let meshes = MeshStore::new(device);

        Self {
            sky_buf,
            sky_bg,
            sky_pipeline,
            sky_light,
            scene_buf,
            lights_buf,
            scene_bindings,
            joints,
            pbr_pipelines,
            shadows,
            lighting,
            materials,
            ao,
            level: shaders.level,
            instance_buf,
            meshes,
            skin_warnings: SkinningWarnings::default(),
        }
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        size: (u32, u32),
        textures: &mut TextureStore,
    ) -> Result<Vec<MeshDrawRange>, RenderError> {
        self.meshes.prepare(device, frame);
        let aspect = size.0 as f32 / size.1 as f32;
        self.shadows
            .prepare(device, queue, frame, self.level, aspect);
        let cam = &frame.camera_3d;
        let sun = &frame.sun;
        let environment = &frame.environment;

        let view = Mat4::look_at_rh(cam.position, cam.target, cam.up);
        let proj = Mat4::perspective_rh(
            cam.fov_y_degrees.to_radians(),
            aspect.max(0.1),
            cam.near,
            cam.far,
        );
        let inverse_sky = if environment.procedural_sky {
            let rotation = Mat4 {
                w_axis: Vec4::W,
                ..view
            };
            (proj * rotation).inverse()
        } else {
            Mat4::IDENTITY
        };
        queue.write_buffer(
            &self.sky_buf,
            0,
            bytemuck::bytes_of(&SkyUniform {
                zenith: environment.sky_zenith.to_array(),
                horizon: environment.sky_horizon.to_array(),
                horizon_glow: environment.sky_horizon_glow.to_array(),
                inverse_sky: inverse_sky.to_cols_array_2d(),
                procedural: environment.procedural_sky.into(),
                padding: [0; 3],
            }),
        );

        let view_proj = proj * view;
        if let Some(ao) = &mut self.ao {
            ao.prepare(device, queue, frame, size, (view, proj));
        }
        self.lighting
            .refresh(device, &self.shadows, self.ao.as_ref());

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

        let batches = MeshBatches::prepare(frame, &self.meshes, view, &mut self.skin_warnings);
        for range in &batches.ranges {
            for link in [range.pass.maps.base, range.pass.maps.emissive]
                .into_iter()
                .flatten()
            {
                let TextureLink::Image(handle) = link;
                textures.upload(
                    device,
                    queue,
                    &frame.assets.images,
                    handle,
                    ImageColorSpace::Srgb,
                )?;
            }
        }
        self.materials.prepare(
            device,
            textures,
            batches.ranges.iter().map(|draw| draw.pass.maps),
        );
        if self.joints.upload(device, queue, &batches.joints) {
            self.scene_bindings.replace_skin_group(
                device,
                &self.scene_buf,
                &self.lights_buf,
                &self.sky_light,
                &self.joints,
            );
            self.shadows.replace_skin_groups(device, &self.joints);
        }
        if !batches.instances.is_empty() {
            queue.write_buffer(
                &self.instance_buf,
                0,
                bytemuck::cast_slice(&batches.instances),
            );
        }
        Ok(batches.ranges)
    }

    pub fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw_ranges: &[MeshDrawRange],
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
        if let Some(bg) = forward_bg {
            rpass.set_bind_group(1, bg, &[]);
        }
        rpass.set_bind_group(2, &self.lighting.group, &[]);
        rpass.set_vertex_buffer(1, self.instance_buf.slice(..));
        for draw in draw_ranges {
            rpass.set_pipeline(
                self.pbr_pipelines[usize::from(draw.joint_offset.is_some())]
                    [usize::from(draw.pass.transparent)][draw.pass.cull as usize]
                    .for_samples(samples),
            );
            self.scene_bindings.bind(rpass, draw.joint_offset);
            self.materials.bind(rpass, draw.pass.maps);
            self.draw_mesh(rpass, draw, std::slice::from_ref(&draw.instances));
        }
    }

    pub(crate) fn draw_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        draw_ranges: &[MeshDrawRange],
    ) {
        if let Some(mut pass) = self.shadows.begin(encoder) {
            for index in 0..self.shadows.slot_count() {
                self.shadows.set_slot(&mut pass, index);
                pass.set_vertex_buffer(1, self.instance_buf.slice(..));
                for draw in draw_ranges.iter().filter(|draw| !draw.casters.is_empty()) {
                    self.shadows.bind_draw(&mut pass, index, draw.joint_offset);
                    self.draw_mesh(&mut pass, draw, &draw.casters);
                }
            }
        }
    }

    pub(crate) fn update_sky_light(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.sky_light.update(encoder);
    }

    pub(crate) fn draw_ao(&self, encoder: &mut wgpu::CommandEncoder, ranges: &[MeshDrawRange]) {
        if let Some(ao) = &self.ao {
            if let Some(mut pass) = ao.begin(encoder) {
                pass.set_vertex_buffer(1, self.instance_buf.slice(..));
                for draw in ranges.iter().filter(|draw| !draw.pass.transparent) {
                    if let Some(pipeline) =
                        ao.prepass_pipeline(draw.pass.cull, draw.joint_offset.is_some())
                    {
                        pass.set_pipeline(pipeline);
                        self.scene_bindings.bind(&mut pass, draw.joint_offset);
                        self.materials.bind(&mut pass, draw.pass.maps);
                        self.draw_mesh(&mut pass, draw, std::slice::from_ref(&draw.instances));
                    }
                }
            }
            ao.compute(encoder);
        }
    }

    fn draw_mesh(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw: &MeshDrawRange,
        ranges: &[std::ops::Range<u32>],
    ) {
        if let Some(gpu_mesh) = self.meshes.get(draw.mesh) {
            rpass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
            if draw.joint_offset.is_some() {
                let skin = gpu_mesh
                    .skin
                    .as_ref()
                    .expect("a prepared skin draw has a skin vertex buffer");
                rpass.set_vertex_buffer(2, skin.buffer.slice(..));
            }
            rpass.set_index_buffer(gpu_mesh.ib.slice(..), gpu_mesh.index_format);
            for range in ranges {
                rpass.draw_indexed(0..gpu_mesh.index_count, 0, range.clone());
            }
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
