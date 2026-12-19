use super::{
    forward_mesh::{mesh_vertex_layouts, ForwardMeshFactory},
    view_resources::ViewResources,
    ForwardPipelines, Pass3D,
};
use crate::{
    ambient_occlusion::AoPass,
    engine_shaders::EngineShaders,
    lighting_bindings::LightingBindings,
    local_light_gpu::LocalLightGpu,
    material_bindings::MaterialBindings,
    mesh_store::MeshStore,
    scene_mesh_bindings::SceneMeshBindings,
    shadow_pass::ShadowPass,
    sky_light::SkyLight,
    sky_pass::{SkyPass, SkyTargets},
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
        let lights_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_local_lights_buf"),
            size: std::mem::size_of::<[LocalLightGpu; MAX_FRAME_LIGHTS]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sky_light = SkyLight::new(device, shaders.level, shaders.sky_cube_filter, shaders.sky);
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
            let pbr_pipelines = ForwardMeshFactory::make(
                device,
                &mesh_layouts,
                &pbr_shaders,
                scene_format,
                msaa4_available,
            );
            ForwardPipelines { pbr: pbr_pipelines }
        };
        let pipelines = make_forward(scene_format, msaa4_available);
        let texture_format = crate::render_texture_targets::format(shaders.level);
        let texture_pipelines =
            (texture_format != scene_format).then(|| make_forward(texture_format, false));

        let meshes = MeshStore::new(device);
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        let vertex_factory = super::game_vertex_pipelines::GameVertexFactory {
            shadow: shadows.depth_layouts().clone(),
            ao: (shaders.level == phi_render::RenderLevel::Full)
                .then(|| main.scene_bindings.layouts.clone()),
        };

        let sky = SkyPass::new(
            device,
            queue,
            shaders,
            forward_bgl,
            SkyTargets {
                scene: scene_format,
                texture: (texture_format != scene_format).then_some(texture_format),
                msaa4_available,
                level: shaders.level,
            },
        );

        Self {
            sky,
            pipelines,
            texture_pipelines,
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
            game_materials: super::game_material_pipelines::GameMaterialPipelines::new(
                mesh_factory,
                vertex_factory,
                materials.layout.clone(),
                scene_format,
                texture_format,
                msaa4_available,
                shaders.level,
            ),
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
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
