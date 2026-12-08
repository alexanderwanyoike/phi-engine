use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use phi_core::Mat4;
use phi_render::{
    generate_primitive, FrameDesc, RenderLevel, Vertex3D, MAX_FRAME_LIGHTS, MAX_MESH_LIGHTS,
};
use phi_scene::MeshShape3D;
use wgpu::util::DeviceExt;

use crate::ambient_occlusion::AoPass;
use crate::engine_shaders::EngineShaders;
use crate::pipeline_hdr::scene_bind_groups;
use crate::sampled_pipeline::SampledPipeline;
use crate::shadow_pass::ShadowPass;
use crate::sky_light::SkyLight;
use phi_render::Msaa;

use crate::local_light_gpu::LocalLightGpu;
use phi_render::LightList;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const MAX_INSTANCES_3D: usize = 4_096;

pub(crate) struct MeshDrawRange {
    shape: MeshShape3D,
    instances: std::ops::Range<u32>,
    casters: Vec<std::ops::Range<u32>>,
}

// The shader reads the light indices of a mesh from one vec4<u32>, and its light loop stops
// at 16.
const _: () = assert!(MAX_MESH_LIGHTS == 16);
const LIGHT_INDEX_WORDS: usize = MAX_MESH_LIGHTS / 4;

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

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MeshInstance3D {
    model: [[f32; 4]; 4],
    albedo: [f32; 4],
    emissive_str: [f32; 4],
    pbr_params: [f32; 4],
    /// The light list of the mesh, with four 8-bit light indices in each word.
    light_indices: [u32; LIGHT_INDEX_WORDS],
    light_count: u32,
}

struct GpuMesh {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    index_count: u32,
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
    pbr_pipeline: SampledPipeline,
    shadows: ShadowPass,
    ao: Option<AoPass>,
    level: RenderLevel,

    instance_buf: wgpu::Buffer,
    meshes: HashMap<MeshShape3D, GpuMesh>,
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
                ],
            }),
        ];
        let shadows = ShadowPass::new(device, shaders.shadow_depth, &mesh_vertices);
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

        let pbr_pipeline = SampledPipeline::new(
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
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            },
            msaa4_available,
        );

        let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_instances_3d"),
            size: (MAX_INSTANCES_3D * std::mem::size_of::<MeshInstance3D>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut meshes = HashMap::new();
        for shape in [
            MeshShape3D::Cube,
            MeshShape3D::Sphere,
            MeshShape3D::Plane,
            MeshShape3D::Cylinder,
            MeshShape3D::Pyramid,
        ] {
            let data = generate_primitive(shape);
            let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("phi_mesh3d_vb"),
                contents: bytemuck::cast_slice(&data.vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("phi_mesh3d_ib"),
                contents: bytemuck::cast_slice(&data.indices),
                usage: wgpu::BufferUsages::INDEX,
            });
            meshes.insert(
                shape,
                GpuMesh {
                    vb,
                    ib,
                    index_count: data.indices.len() as u32,
                },
            );
        }

        Self {
            sky_buf,
            sky_bg,
            sky_pipeline,
            sky_light,
            scene_buf,
            lights_buf,
            scene_bg,
            pbr_pipeline,
            shadows,
            ao,
            level: shaders.level,
            instance_buf,
            meshes,
        }
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        size: (u32, u32),
    ) -> Vec<MeshDrawRange> {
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

        // Batch 3D mesh instances by primitive shape
        let mut grouped: HashMap<MeshShape3D, Vec<(MeshInstance3D, bool)>> = HashMap::new();
        let light_lists = LightList::for_frame(frame);
        for (mesh, light_list) in frame.meshes.iter().zip(&light_lists) {
            let instance = MeshInstance3D {
                model: mesh.transform.to_cols_array_2d(),
                albedo: mesh.material.albedo.to_array(),
                emissive_str: [
                    mesh.material.emissive.r,
                    mesh.material.emissive.g,
                    mesh.material.emissive.b,
                    mesh.material.emissive_strength,
                ],
                pbr_params: [
                    mesh.material.metallic,
                    mesh.material.roughness,
                    f32::from(u8::from(mesh.not_shadow_receiver)),
                    0.0,
                ],
                light_indices: packed_light_indices(light_list),
                light_count: light_list.indices().len() as u32,
            };
            grouped
                .entry(mesh.shape)
                .or_default()
                .push((instance, !mesh.not_shadow_caster));
        }

        let mut flat_instances = Vec::new();
        let mut draw_ranges = Vec::new();
        for (shape, list) in grouped {
            let start = flat_instances.len() as u32;
            let mut casters: Vec<std::ops::Range<u32>> = Vec::new();
            for (inst, casts_shadows) in list {
                if flat_instances.len() >= MAX_INSTANCES_3D {
                    break;
                }
                let index = flat_instances.len() as u32;
                if casts_shadows {
                    if let Some(range) = casters.last_mut().filter(|range| range.end == index) {
                        range.end += 1;
                    } else {
                        casters.push(index..index + 1);
                    }
                }
                flat_instances.push(inst);
            }
            let end = flat_instances.len() as u32;
            if end > start {
                draw_ranges.push(MeshDrawRange {
                    shape,
                    instances: start..end,
                    casters,
                });
            }
        }

        if !flat_instances.is_empty() {
            queue.write_buffer(&self.instance_buf, 0, bytemuck::cast_slice(&flat_instances));
        }

        draw_ranges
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
        rpass.set_pipeline(self.pbr_pipeline.for_samples(samples));
        rpass.set_bind_group(0, &self.scene_bg, &[]);
        if let Some(bg) = forward_bg {
            rpass.set_bind_group(1, bg, &[]);
        }
        rpass.set_bind_group(2, &self.shadows.sample_group, &[]);
        if let Some(ao) = &self.ao {
            rpass.set_bind_group(3, ao.sample_group(), &[]);
        }
        self.draw_meshes(rpass, draw_ranges, false);
    }

    pub(crate) fn draw_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        draw_ranges: &[MeshDrawRange],
    ) {
        if let Some(mut pass) = self.shadows.begin(encoder) {
            for index in 0..self.shadows.slot_count() {
                self.shadows.set_slot(&mut pass, index);
                self.draw_meshes(&mut pass, draw_ranges, true);
            }
        }
    }

    pub(crate) fn update_sky_light(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.sky_light.update(encoder);
    }

    pub(crate) fn draw_ao(&self, encoder: &mut wgpu::CommandEncoder, ranges: &[MeshDrawRange]) {
        if let Some(ao) = &self.ao {
            if let Some(mut pass) = ao.begin(encoder) {
                pass.set_bind_group(0, &self.scene_bg, &[]);
                self.draw_meshes(&mut pass, ranges, false);
            }
            ao.compute(encoder);
        }
    }

    fn draw_meshes(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw_ranges: &[MeshDrawRange],
        shadows_only: bool,
    ) {
        rpass.set_vertex_buffer(1, self.instance_buf.slice(..));
        for draw in draw_ranges {
            if let Some(gpu_mesh) = self.meshes.get(&draw.shape) {
                let ranges: &[_] = if shadows_only {
                    &draw.casters
                } else {
                    std::slice::from_ref(&draw.instances)
                };
                rpass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
                rpass.set_index_buffer(gpu_mesh.ib.slice(..), wgpu::IndexFormat::Uint16);
                for range in ranges {
                    rpass.draw_indexed(0..gpu_mesh.index_count, 0, range.clone());
                }
            }
        }
    }
}

// The design comes from Godot Engine 4.4-stable (MIT). See THIRD_PARTY.md.
fn packed_light_indices(light_list: &LightList) -> [u32; LIGHT_INDEX_WORDS] {
    let mut words = [0; LIGHT_INDEX_WORDS];
    for (i, &index) in light_list.indices().iter().enumerate() {
        words[i / 4] |= u32::from(index) << ((i % 4) * 8);
    }
    words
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
