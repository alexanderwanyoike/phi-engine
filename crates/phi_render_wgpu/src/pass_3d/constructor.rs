use super::{
    forward_mesh::{mesh_vertex_layouts, ForwardMeshFactory},
    view_resources::ViewResources,
    ForwardPipelines, Pass3D, SkyUniform, DEPTH_FORMAT,
};
use crate::{
    ambient_occlusion::AoPass, engine_shaders::EngineShaders, lighting_bindings::LightingBindings,
    local_light_gpu::LocalLightGpu, material_bindings::MaterialBindings, mesh_store::MeshStore,
    pipeline_hdr::scene_bind_groups, sampled_pipeline::SampledPipeline,
    scene_mesh_bindings::SceneMeshBindings, shadow_pass::ShadowPass, sky_light::SkyLight,
};
use phi_render::{SkinningWarnings, MAX_FRAME_LIGHTS};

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

        let mesh_vertices = mesh_vertex_layouts();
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
        let mesh_factory =
            ForwardMeshFactory::new(&main.scene_bindings.layouts, forward_bgl, &lighting.layout);
        let mesh_layouts = mesh_factory.layouts(device, &materials.layout);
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
            let pbr_pipelines = ForwardMeshFactory::make(
                device,
                &mesh_layouts,
                &pbr_shaders,
                scene_format,
                msaa4_available,
            );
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
        #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
        let vertex_factory = super::game_vertex_pipelines::GameVertexFactory {
            shadow: shadows.depth_layouts().clone(),
            ao: crate::ambient_occlusion::available(shaders.level, &device.limits())
                .then(|| main.scene_bindings.layouts.clone()),
        };

        Self {
            sky_buf,
            sky_bg,
            pipelines,
            texture_pipelines,
            #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
            game_materials: super::game_material_pipelines::GameMaterialPipelines::new(
                mesh_factory,
                vertex_factory,
                materials.layout.clone(),
                scene_format,
                texture_format,
                msaa4_available,
                shaders.level,
            ),
            #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
            game_groups: super::game_material_groups::GameMaterialGroups::new(device, queue),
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
