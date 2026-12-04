use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use phi_core::{Mat4, Transform3D, World};
use phi_scene::{Camera3D, DirectionalLight, Mesh3D, MeshShape3D, PointLight};
use wgpu::util::DeviceExt;

use crate::mesh_gen::{generate_primitive, Vertex3D};
use crate::pipeline_hdr::HDR_FORMAT;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const MAX_INSTANCES_3D: usize = 4_096;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyUniform {
    zenith: [f32; 4],
    horizon: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PointLightGpu {
    pos_radius: [f32; 4],
    color_intensity: [f32; 4],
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
    point_light_count: u32,
    _pad: [u32; 3],
    point_lights: [PointLightGpu; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MeshInstance3D {
    model: [[f32; 4]; 4],
    albedo: [f32; 4],
    emissive_str: [f32; 4],
    pbr_params: [f32; 4],
}

struct GpuMesh {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    index_count: u32,
}

/// 3D Forward+ PBR pass rendering into the shared `Rgba16Float` HDR target and depth buffer.
pub struct Pass3D {
    sky_buf: wgpu::Buffer,
    sky_bg: wgpu::BindGroup,
    sky_pipeline: wgpu::RenderPipeline,

    scene_buf: wgpu::Buffer,
    scene_bg: wgpu::BindGroup,
    pbr_pipeline: wgpu::RenderPipeline,

    instance_buf: wgpu::Buffer,
    meshes: HashMap<MeshShape3D, GpuMesh>,
}

impl Pass3D {
    pub fn new(device: &wgpu::Device) -> Self {
        let sky_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_sky3d_buf"),
            contents: bytemuck::bytes_of(&SkyUniform {
                zenith: [0.03, 0.045, 0.12, 1.0],
                horizon: [0.11, 0.08, 0.22, 1.0],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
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
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/sky3d.wgsl").into()),
        });

        let sky_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sky3d_layout"),
            bind_group_layouts: &[Some(&sky_bgl)],
            immediate_size: 0,
        });

        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
                    format: HDR_FORMAT,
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
        });

        let scene_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_scene3d_buf"),
            size: std::mem::size_of::<Scene3DUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let scene_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_scene3d_bgl"),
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

        let scene_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_scene3d_bg"),
            layout: &scene_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: scene_buf.as_entire_binding(),
            }],
        });

        let pbr_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_pbr3d_shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/pbr3d.wgsl").into()),
        });

        let pbr_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_pbr3d_layout"),
            bind_group_layouts: &[Some(&scene_bgl)],
            immediate_size: 0,
        });

        let pbr_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_pbr3d_pipeline"),
            layout: Some(&pbr_layout),
            vertex: wgpu::VertexState {
                module: &pbr_shader,
                entry_point: Some("vs_main"),
                buffers: &[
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
                        ],
                    }),
                ],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &pbr_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: HDR_FORMAT,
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
        });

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
            scene_buf,
            scene_bg,
            pbr_pipeline,
            instance_buf,
            meshes,
        }
    }

    pub fn has_3d_content(world: &World) -> bool {
        world.query::<Mesh3D>().iter().any(|(_, m)| m.visible)
    }

    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        queue: &wgpu::Queue,
        world: &World,
        hdr_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        aspect: f32,
    ) {
        let cam = world
            .get_resource::<Camera3D>()
            .copied()
            .unwrap_or_default();
        let sun = world
            .get_resource::<DirectionalLight>()
            .copied()
            .unwrap_or_default();

        queue.write_buffer(
            &self.sky_buf,
            0,
            bytemuck::bytes_of(&SkyUniform {
                zenith: cam.sky_zenith.to_array(),
                horizon: cam.sky_horizon.to_array(),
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

        let mut point_lights = [PointLightGpu {
            pos_radius: [0.0; 4],
            color_intensity: [0.0; 4],
        }; 16];
        let mut pl_count = 0u32;
        for (entity, pl) in world.query::<PointLight>() {
            if pl_count >= 16 {
                break;
            }
            if let Some(tr) = world.get_component::<Transform3D>(entity) {
                point_lights[pl_count as usize] = PointLightGpu {
                    pos_radius: [tr.position.x, tr.position.y, tr.position.z, pl.radius],
                    color_intensity: [pl.color.r, pl.color.g, pl.color.b, pl.intensity],
                };
                pl_count += 1;
            }
        }

        let dir = sun.direction.normalize_or_zero();
        let uniform = Scene3DUniform {
            view_proj: view_proj.to_cols_array_2d(),
            camera_pos: [cam.position.x, cam.position.y, cam.position.z, 1.0],
            sun_dir_intensity: [dir.x, dir.y, dir.z, sun.intensity],
            sun_color: sun.color.to_array(),
            sky_ambient: sun.sky_ambient.to_array(),
            ground_ambient: sun.ground_ambient.to_array(),
            point_light_count: pl_count,
            _pad: [0; 3],
            point_lights,
        };
        queue.write_buffer(&self.scene_buf, 0, bytemuck::bytes_of(&uniform));

        // Batch 3D mesh instances by primitive shape
        let mut grouped: HashMap<MeshShape3D, Vec<MeshInstance3D>> = HashMap::new();
        for (entity, mesh) in world.query::<Mesh3D>() {
            if !mesh.visible {
                continue;
            }
            let Some(tr) = world.get_component::<Transform3D>(entity) else {
                continue;
            };
            let is_floor_plane = if mesh.shape == MeshShape3D::Plane {
                1.0
            } else {
                0.0
            };
            grouped.entry(mesh.shape).or_default().push(MeshInstance3D {
                model: tr.matrix().to_cols_array_2d(),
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
                    is_floor_plane,
                    0.0,
                ],
            });
        }

        let mut flat_instances = Vec::new();
        let mut draw_ranges: Vec<(MeshShape3D, std::ops::Range<u32>)> = Vec::new();
        for (shape, list) in grouped {
            let start = flat_instances.len() as u32;
            for inst in list {
                if flat_instances.len() >= MAX_INSTANCES_3D {
                    break;
                }
                flat_instances.push(inst);
            }
            let end = flat_instances.len() as u32;
            if end > start {
                draw_ranges.push((shape, start..end));
            }
        }

        if !flat_instances.is_empty() {
            queue.write_buffer(&self.instance_buf, 0, bytemuck::cast_slice(&flat_instances));
        }

        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_3d_pbr_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: hdr_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        // Sky dome background
        rpass.set_pipeline(&self.sky_pipeline);
        rpass.set_bind_group(0, &self.sky_bg, &[]);
        rpass.draw(0..3, 0..1);

        // Instanced PBR meshes
        rpass.set_pipeline(&self.pbr_pipeline);
        rpass.set_bind_group(0, &self.scene_bg, &[]);
        rpass.set_vertex_buffer(1, self.instance_buf.slice(..));
        for (shape, range) in draw_ranges {
            if let Some(gpu_mesh) = self.meshes.get(&shape) {
                rpass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
                rpass.set_index_buffer(gpu_mesh.ib.slice(..), wgpu::IndexFormat::Uint16);
                rpass.draw_indexed(0..gpu_mesh.index_count, 0, range);
            }
        }
    }
}
