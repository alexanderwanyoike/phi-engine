use super::{view_resources::ViewResources, ForwardPipelines, Pass3D, SkyUniform, DEPTH_FORMAT};
use crate::{
    ambient_occlusion::AoPass,
    engine_shaders::EngineShaders,
    lighting_bindings::LightingBindings,
    local_light_gpu::LocalLightGpu,
    material_bindings::MaterialBindings,
    mesh_draw::{MeshCull, MeshInstance3D},
    mesh_store::MeshStore,
    pipeline_hdr::scene_bind_groups,
    sampled_pipeline::SampledPipeline,
    scene_mesh_bindings::SceneMeshBindings,
    shadow_pass::ShadowPass,
    skin_vertex::SkinVertex,
    sky_light::SkyLight,
};
use phi_render::{SkinningWarnings, Vertex3D, MAX_FRAME_LIGHTS};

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

        let lights_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_local_lights_buf"),
            size: std::mem::size_of::<[LocalLightGpu; MAX_FRAME_LIGHTS]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sky_light = SkyLight::new(device, shaders.level, shaders.sky_cube_filter);
        let main = ViewResources::new(
            device,
            &lights_buf,
            &sky_light,
            shaders.level,
            SceneMeshBindings::layouts(device, shaders.level),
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
                    11 => Float32x4,
                    12 => Float32x4,
                    10 => Float32x4,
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
                    13 => Uint32x4,
                ],
            }),
            Some(SkinVertex::layout()),
        ];
        let shadows = ShadowPass::new(
            device,
            shaders.shadow_depth,
            &mesh_vertices,
            &main.joints,
            shaders.level,
        );
        let materials = MaterialBindings::new(device, queue);
        let ao = shaders.ao_prepass.map(|sources| {
            let modules = sources.map(|source| {
                device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("phi_ao_prepass_shader"),
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                })
            });
            AoPass::new(
                device,
                &modules,
                &main.scene_bindings.layouts,
                &mesh_vertices,
                &materials.layout,
            )
        });
        let lighting = LightingBindings::new(device, &shadows, ao.as_ref());
        let make_forward = |scene_format, msaa4_available| {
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
            let pbr_pipelines = [false, true].map(|skinned| {
                let variant = usize::from(skinned);
                let shadowed_scene_layout = [
                    Some(&main.scene_bindings.layouts[variant]),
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
                                        blend: transparent
                                            .then_some(wgpu::BlendState::ALPHA_BLENDING),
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
            ForwardPipelines {
                sky: sky_pipeline,
                pbr: pbr_pipelines,
            }
        };
        let pipelines = make_forward(scene_format, msaa4_available);
        let texture_format = crate::render_texture_targets::format(shaders.level);
        let texture_pipelines =
            (texture_format != scene_format).then(|| make_forward(texture_format, false));

        let meshes = MeshStore::new(device);

        Self {
            sky_buf,
            sky_bg,
            pipelines,
            texture_pipelines,
            sky_light,
            main,
            views: Default::default(),
            lights_buf,
            shadows,
            lighting,
            materials,
            ao,
            level: shaders.level,
            meshes,
            skin_warnings: SkinningWarnings::default(),
        }
    }
}
