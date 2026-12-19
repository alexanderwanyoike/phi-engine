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
    Sky,
    Forward { skinned: bool },
    Pass { skinned: bool },
    Depth { pass: DepthPass, skinned: bool },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameInputs {
    pub depth: bool,
    pub normals: bool,
}

impl ShaderUse {
    pub fn name(self) -> &'static str {
        let (rigid, skinned, is_skinned) = match self {
            Self::Screen => return "screen",
            Self::Sky => return "sky",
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

/// WESL names and declarations that can be absent from a compiled variant.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ShaderSymbols {
    names: std::collections::BTreeMap<String, String>,
    declares_vertex_hook: bool,
}

/// Validated WGSL for a material pipeline.
#[derive(Debug)]
pub struct ComposedShader {
    symbols: ShaderSymbols,
    wgsl: String,
    frame_inputs: FrameInputs,
    material_layout: MaterialShaderLayout,
    active_textures: [bool; MaterialShaderLayout::TEXTURE_COUNT],
    vertex_reads: [bool; MaterialShaderLayout::TEXTURE_COUNT],
}

impl FrameInputs {
    fn reflect(module: &naga::Module, info: &naga::valid::ModuleInfo) -> Self {
        let mut inputs = Self::default();
        for (index, entry) in module.entry_points.iter().enumerate() {
            if entry.stage != naga::ShaderStage::Fragment {
                continue;
            }
            for (id, global) in module.global_variables.iter() {
                let Some(binding) = global.binding else {
                    continue;
                };
                if binding.group != 0 || info.get_entry_point(index)[id].is_empty() {
                    continue;
                }
                match binding.binding {
                    1 => inputs.depth = true,
                    2 => inputs.normals = true,
                    _ => {}
                }
            }
        }
        inputs
    }
}

impl ComposedShader {
    pub fn symbols(&self) -> &ShaderSymbols {
        &self.symbols
    }

    fn reflect(
        wgsl: String,
        symbols: ShaderSymbols,
        usage: ShaderUse,
        module: &naga::Module,
        info: &naga::valid::ModuleInfo,
    ) -> Result<Self, crate::material_reflection::MaterialReflectionError> {
        use crate::material_reflection::{active_material_textures, material_layout};
        let fragment = match usage {
            ShaderUse::Screen => Some("fs_screen"),
            ShaderUse::Sky => Some("fs_sky"),
            ShaderUse::Forward { .. } | ShaderUse::Pass { .. } => {
                Some(crate::pass_3d::MESH_FORWARD_FRAGMENT)
            }
            ShaderUse::Depth {
                pass: DepthPass::Shadow,
                ..
            } => None,
            ShaderUse::Depth {
                pass: DepthPass::AmbientOcclusion,
                ..
            } => Some("fs_ao_prepass"),
        };
        let material_layout =
            material_layout(module, |name| symbols.names.get(name).map(String::as_str))?;
        Ok(Self {
            wgsl,
            symbols,
            material_layout,
            frame_inputs: if usage == ShaderUse::Screen {
                FrameInputs::reflect(module, info)
            } else {
                FrameInputs::default()
            },
            active_textures: active_material_textures(module, info, fragment),
            vertex_reads: active_material_textures(module, info, None),
        })
    }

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
        self.symbols.declares_vertex_hook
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
    #[derive(serde::Deserialize)]
    struct WebShader {
        wgsl: String,
        #[serde(flatten)]
        symbols: ShaderSymbols,
    }

    let WebShader { wgsl, symbols } = serde::Deserialize::deserialize(variant)
        .map_err(|cause: serde_json::Error| error(cause.to_string()))?;
    let module =
        naga::front::wgsl::parse_str(&wgsl).map_err(|cause| error(cause.emit_to_string(&wgsl)))?;
    let info = validator()
        .validate(&module)
        .map_err(|cause| error(cause.emit_to_string(&wgsl)))?;
    ComposedShader::reflect(wgsl, symbols, usage, &module, &info)
        .map_err(|cause| error(format!("{}: {}", cause.declaration, cause.message)))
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

fn validator() -> naga::valid::Validator {
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
}
