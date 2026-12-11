use phi_render::{MaterialShaderLayout, RenderLevel, ShaderError};
use phi_scene::GameShaderSource;

use crate::{
    ambient_occlusion::{make_prepass_pipelines, AoPrepassPipelines},
    game_shader::{compose_game_shader, ComposedShader, ShaderUse},
    mesh_draw::MeshCull,
    shadow_pass::make_depth_pipelines,
};

use super::{forward_mesh::mesh_vertex_layouts, DepthPass};

type TextureUsage = [bool; MaterialShaderLayout::TEXTURE_COUNT];

// Bevy 0.20.0 ExtendedMaterial selects a separate vertex shader for depth and prepass draws.
// See THIRD_PARTY.md.
pub(super) struct GameVertexFactory {
    pub(super) shadow: [wgpu::BindGroupLayout; 2],
    pub(super) ao: Option<[wgpu::BindGroupLayout; 2]>,
}

pub(super) struct GameVertexShaders {
    shadow: [ComposedShader; 2],
    ao: Option<[ComposedShader; 2]>,
}

pub(super) struct GameVertexPipelines {
    shadow: [wgpu::RenderPipeline; 2],
    ao: Option<AoPrepassPipelines>,
    shadow_textures: [TextureUsage; 2],
    ao_textures: Option<[TextureUsage; 2]>,
}

impl GameVertexFactory {
    pub(super) fn compose(
        &self,
        source: &GameShaderSource,
        level: RenderLevel,
        parameters: &MaterialShaderLayout,
    ) -> Result<GameVertexShaders, ShaderError> {
        let variants = |pass| {
            let compose = |skinned| {
                let shader =
                    compose_game_shader(source, ShaderUse::Depth { pass, skinned }, level)?;
                if shader.material_layout() != parameters {
                    return Err(ShaderError::at_file(
                        source.path(),
                        "parameter bindings must match in forward and depth passes",
                    ));
                }
                Ok(shader)
            };
            Ok([compose(false)?, compose(true)?])
        };
        Ok(GameVertexShaders {
            shadow: variants(DepthPass::Shadow)?,
            ao: self
                .ao
                .as_ref()
                .map(|_| variants(DepthPass::AmbientOcclusion))
                .transpose()?,
        })
    }

    pub(super) fn make(
        &self,
        device: &wgpu::Device,
        shaders: GameVertexShaders,
        material: Option<&wgpu::BindGroupLayout>,
        base: &wgpu::BindGroupLayout,
    ) -> GameVertexPipelines {
        let vertices = mesh_vertex_layouts();
        let modules = |sources: &[ComposedShader; 2]| {
            sources.each_ref().map(|source| {
                device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("phi_game_vertex_depth_shader"),
                    source: wgpu::ShaderSource::Wgsl(source.wgsl().into()),
                })
            })
        };
        GameVertexPipelines {
            shadow: make_depth_pipelines(
                device,
                &modules(&shaders.shadow),
                &self.shadow,
                &vertices,
                material,
            ),
            ao: self
                .ao
                .as_ref()
                .zip(shaders.ao.as_ref())
                .map(|(layouts, sources)| {
                    make_prepass_pipelines(
                        device,
                        &modules(sources),
                        layouts,
                        &vertices,
                        material.unwrap_or(base),
                    )
                }),
            shadow_textures: shaders
                .shadow
                .each_ref()
                .map(ComposedShader::active_textures),
            ao_textures: shaders
                .ao
                .as_ref()
                .map(|sources| sources.each_ref().map(ComposedShader::active_textures)),
        }
    }
}

impl GameVertexPipelines {
    pub(super) fn pipeline(
        &self,
        pass: DepthPass,
        skinned: bool,
        cull: MeshCull,
    ) -> Option<&wgpu::RenderPipeline> {
        let variant = usize::from(skinned);
        match pass {
            DepthPass::Shadow => Some(&self.shadow[variant]),
            DepthPass::AmbientOcclusion => Some(&self.ao.as_ref()?[variant][cull as usize]),
        }
    }

    pub(super) fn active_textures(&self, pass: DepthPass, skinned: bool) -> Option<TextureUsage> {
        let slots = match pass {
            DepthPass::Shadow => &self.shadow_textures,
            DepthPass::AmbientOcclusion => self.ao_textures.as_ref()?,
        };
        Some(slots[usize::from(skinned)])
    }
}
