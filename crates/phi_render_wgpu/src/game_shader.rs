//! Desktop WESL composition for game materials.

mod diagnostics;
mod engine_modules;

use std::{borrow::Cow, error::Error as _};

pub use phi_render::ShaderError;
use phi_render::{MaterialShaderLayout, RenderLevel};
use phi_scene::GameShaderSource;
use wesl::sourcemap::{BasicSourceMap, SourceMap};
use wesl::syntax::{Attribute, GlobalDeclaration, TranslationUnit};

use diagnostics::{syntax_error, ShaderDiagnostics};
use engine_modules::{module_path, ShaderResolver};

/// A forward mesh shader uses the rigid or skinned vertex layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderUse {
    Forward { skinned: bool },
}

/// Validated WGSL that can make a mesh render pipeline.
#[derive(Debug)]
pub struct ComposedShader {
    wgsl: String,
    material_layout: MaterialShaderLayout,
    active_textures: [bool; MaterialShaderLayout::TEXTURE_COUNT],
}

impl ComposedShader {
    pub fn wgsl(&self) -> &str {
        &self.wgsl
    }

    pub fn material_layout(&self) -> &MaterialShaderLayout {
        &self.material_layout
    }

    pub(crate) fn active_textures(&self) -> [bool; MaterialShaderLayout::TEXTURE_COUNT] {
        self.active_textures
    }
}

fn active_syntax(
    shader: &GameShaderSource,
    features: &wesl::Features,
) -> Result<TranslationUnit, ShaderError> {
    let mut syntax = shader
        .source()
        .parse::<TranslationUnit>()
        .map_err(|error| syntax_error(shader, error.span.start, error.to_string()))?;
    // The shim must select the same declarations as the composed template.
    wesl::pass::condcomp(&mut syntax, features).map_err(|error| {
        let diagnostic = wesl::error::Diagnostic::from(error);
        match diagnostic.detail.span {
            Some(span) => syntax_error(shader, span.start, diagnostic.error.to_string()),
            None => ShaderError::at_file(shader.path(), diagnostic.to_string()),
        }
    })?;
    wesl::pass::retarget_idents(&mut syntax);
    Ok(syntax)
}

fn surface_hook(
    shader: &GameShaderSource,
    syntax: &TranslationUnit,
    diagnostics: &ShaderDiagnostics<'_>,
) -> Result<bool, ShaderError> {
    let mut surface = false;
    for declaration in &syntax.global_declarations {
        let GlobalDeclaration::Function(function) = declaration.node() else {
            continue;
        };
        let name = function.ident.name();
        match name.as_str() {
            "surface" => {
                if function.parameters.len() != 1 || function.return_type.is_none() {
                    return Err(diagnostics.signature_error());
                }
                surface = true;
            }
            "vertex" | "light" => {
                return Err(ShaderError::at_file(
                    shader.path(),
                    format!(
                        "fn {name} is not supported yet; a game material can give a surface hook"
                    ),
                ));
            }
            _ => {}
        }
    }
    Ok(surface)
}

fn declares_bindings(syntax: &TranslationUnit) -> bool {
    syntax.global_declarations.iter().any(|declaration| {
        let GlobalDeclaration::Declaration(variable) = declaration.node() else {
            return false;
        };
        variable.attributes.iter().any(|attribute| {
            matches!(
                attribute.node(),
                Attribute::Group(_) | Attribute::Binding(_)
            )
        })
    })
}

fn shim(has_surface: bool) -> Cow<'static, str> {
    if !has_surface {
        return Cow::Borrowed(include_str!("shaders/material/builtin_hooks.wesl"));
    }
    Cow::Borrowed(
        r#"
import game::material::surface;
import super::hooks::{Vertex, Surface, SurfaceInput, LightInput, LightOutput, default_vertex, default_light};

fn hook_vertex(v: Vertex) -> Vertex { return default_vertex(v); }
fn hook_surface(s: SurfaceInput) -> Surface { return surface(s); }
fn hook_light(l: LightInput) -> LightOutput { return default_light(l); }
"#,
    )
}

/// Composes the built-in template with a game surface hook, then validates its WGSL.
pub fn compose_game_shader(
    shader: &GameShaderSource,
    use_: ShaderUse,
    level: RenderLevel,
) -> Result<ComposedShader, ShaderError> {
    if level == RenderLevel::Basic {
        return Err(ShaderError::at_file(
            shader.path(),
            "Basic uses the built-in material",
        ));
    }
    let ShaderUse::Forward { skinned } = use_;
    let mut features = wesl::Features::new();
    features.set("full_level", level == RenderLevel::Full);
    features.set("skinned", skinned);
    features.set("shadow_depth", false);

    let syntax = active_syntax(shader, &features)?;
    let diagnostics = ShaderDiagnostics::new(shader, &syntax);
    wesl::pass::validate_wesl(&syntax).map_err(|error| diagnostics.source_error(error))?;
    let has_surface = surface_hook(shader, &syntax, &diagnostics)?;
    let resolver = ShaderResolver::new(shader, shim(has_surface));
    let mut compiler = wesl::Compiler::default().with_resolver(resolver);
    compiler.options.features = features;
    // Game and engine files form one shader. Hooks do not need a WESL package export.
    compiler.options.visibility = false;
    let bindings = declares_bindings(&syntax);
    let layout = if bindings && !has_surface {
        // A file can declare parameters even when the default hook draws the mesh.
        compiler.options.keep_main = true;
        compiler.options.mangle_main = true;
        let game = compiler
            .compile_module(&module_path("game", &["material"]))
            .map_err(|error| diagnostics.composition_error(error))?;
        let map = game.sourcemap.as_ref();
        let (module, _) = checked_module(&game.to_string(), map, &diagnostics)?;
        compiler.options.keep_main = false;
        compiler.options.mangle_main = false;
        Some(material_layout(&module, map, &diagnostics)?)
    } else {
        None
    };
    // Parameter declarations are part of the file schema even when a hook does not use them.
    compiler.options.strip = !bindings || !has_surface;
    let composed = compiler
        .compile_module(&module_path("phi", &["material", "forward"]))
        .map_err(|error| diagnostics.composition_error(error))?;
    let wgsl = composed.to_string();
    let map = composed.sourcemap.as_ref();
    let (module, info) = checked_module(&wgsl, map, &diagnostics)?;
    let material_layout = match layout {
        Some(layout) => layout,
        None => material_layout(&module, map, &diagnostics)?,
    };
    Ok(ComposedShader {
        wgsl,
        material_layout,
        active_textures: crate::material_reflection::active_forward_textures(&module, &info),
    })
}

fn material_layout(
    module: &naga::Module,
    map: Option<&BasicSourceMap>,
    diagnostics: &ShaderDiagnostics<'_>,
) -> Result<MaterialShaderLayout, ShaderError> {
    let game = module_path("game", &["material"]);
    crate::material_reflection::material_layout(module, |name| {
        let declaration = map?.item(name)?;
        (declaration.path == game).then_some(declaration.name.as_str())
    })
    .map_err(|error| diagnostics.declaration_error(&error.declaration, None, error.message))
}

fn checked_module(
    wgsl: &str,
    map: Option<&BasicSourceMap>,
    diagnostics: &ShaderDiagnostics<'_>,
) -> Result<(naga::Module, naga::valid::ModuleInfo), ShaderError> {
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|error| {
        diagnostics.validation_error(
            wgsl,
            map,
            error.labels().filter_map(|(span, _)| span.to_range()),
            error.message().to_owned(),
        )
    })?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .map_err(|error| {
        let mut message = error.to_string();
        let mut cause = error.source();
        while let Some(next) = cause {
            message.push_str(": ");
            message.push_str(&next.to_string());
            cause = next.source();
        }
        diagnostics.validation_error(
            wgsl,
            map,
            error.spans().filter_map(|(span, _)| span.to_range()),
            message,
        )
    })?;
    Ok((module, info))
}
