//! Game shaders shared by the desktop renderer, web build and browser.

pub use crate::pass_3d::DepthPass;
use phi_render::MaterialShaderLayout;
pub use phi_render::ShaderError;

#[cfg(not(target_arch = "wasm32"))]
mod composer;
#[cfg(not(target_arch = "wasm32"))]
mod diagnostics;
#[cfg(not(target_arch = "wasm32"))]
mod engine_modules;
#[cfg(not(target_arch = "wasm32"))]
mod hooks;
#[cfg(not(target_arch = "wasm32"))]
pub use composer::compose_game_shader;

/// The mesh pipeline and its vertex layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderUse {
    Screen,
    Forward { skinned: bool },
    Pass { skinned: bool },
    Depth { pass: DepthPass, skinned: bool },
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameInputs {
    pub depth: bool,
    pub normals: bool,
}

impl ShaderUse {
    pub fn name(self) -> &'static str {
        let (rigid, skinned, is_skinned) = match self {
            Self::Screen => return "screen",
            Self::Forward { skinned } => ("forward", "forward-skinned", skinned),
            Self::Pass { skinned } => ("pass", "pass-skinned", skinned),
            Self::Depth {
                pass: DepthPass::Shadow,
                skinned,
            } => ("shadow", "shadow-skinned", skinned),
            Self::Depth {
                pass: DepthPass::AmbientOcclusion,
                skinned,
            } => ("ao", "ao-skinned", skinned),
        };
        if is_skinned {
            skinned
        } else {
            rigid
        }
    }
}

/// Validated WGSL for a material pipeline.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ComposedShader {
    #[serde(skip_serializing)]
    wgsl: String,
    frame_inputs: FrameInputs,
    material_layout: MaterialShaderLayout,
    active_textures: [bool; MaterialShaderLayout::TEXTURE_COUNT],
    vertex_reads: [bool; MaterialShaderLayout::TEXTURE_COUNT],
    declares_vertex_hook: bool,
}

impl ComposedShader {
    pub fn frame_inputs(&self) -> FrameInputs {
        self.frame_inputs
    }

    pub fn wgsl(&self) -> &str {
        &self.wgsl
    }

    pub fn material_layout(&self) -> &MaterialShaderLayout {
        &self.material_layout
    }

    pub(crate) fn active_textures(&self) -> [bool; MaterialShaderLayout::TEXTURE_COUNT] {
        self.active_textures
    }

    pub(crate) fn vertex_reads(&self) -> [bool; MaterialShaderLayout::TEXTURE_COUNT] {
        self.vertex_reads
    }

    pub fn declares_vertex_hook(&self) -> bool {
        self.declares_vertex_hook
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use compose_game_shader as shader_for;

#[cfg(target_arch = "wasm32")]
pub(crate) fn shader_for(
    source: &phi_scene::GameShaderSource,
    usage: ShaderUse,
    level: phi_render::RenderLevel,
) -> Result<ComposedShader, ShaderError> {
    let error = |message: String| ShaderError::at_file(source.path(), message);
    let variant = source
        .variant(usage.name())
        .ok_or_else(|| error(format!("no {} shader for {level:?}", usage.name())))?;
    serde::Deserialize::deserialize(variant)
        .map_err(|cause: serde_json::Error| error(cause.to_string()))
}

/// Loads a variant that must share the rigid mesh's parameter bindings.
///
/// # Errors
/// Returns a shader error if the variant is invalid or changes the bindings.
pub fn shader_variant(
    source: &phi_scene::GameShaderSource,
    usage: ShaderUse,
    level: phi_render::RenderLevel,
    parameters: &MaterialShaderLayout,
) -> Result<ComposedShader, ShaderError> {
    let shader = shader_for(source, usage, level)?;
    if shader.material_layout() != parameters {
        let message = match usage {
            ShaderUse::Depth { .. } => "parameter bindings must match in forward and depth passes",
            _ => "parameter bindings must match on rigid and skinned meshes",
        };
        return Err(ShaderError::at_file(source.path(), message));
    }
    Ok(shader)
}
