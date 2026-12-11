//! Desktop WESL composition for game materials.

mod diagnostics;
mod engine_modules;

use std::{borrow::Cow, error::Error as _};

use phi_render::RenderLevel;
pub use phi_render::ShaderError;
use phi_scene::GameShaderSource;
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
}

impl ComposedShader {
    pub fn wgsl(&self) -> &str {
        &self.wgsl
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
        match declaration.node() {
            GlobalDeclaration::Function(function) => {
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
                            format!("fn {name} is not supported yet; a game material can give a surface hook"),
                        ));
                    }
                    _ => {}
                }
            }
            GlobalDeclaration::Declaration(decl)
                if decl.attributes.iter().any(|attribute| {
                    matches!(
                        attribute.node(),
                        Attribute::Group(_) | Attribute::Binding(_)
                    )
                }) =>
            {
                return Err(ShaderError::at_file(
                    shader.path(),
                    "game shader bindings are not supported yet",
                ));
            }
            _ => {}
        }
    }
    Ok(surface)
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
    let composed = compiler
        .compile_module(&module_path("phi", &["material", "forward"]))
        .map_err(|error| diagnostics.composition_error(error))?;
    let wgsl = composed.to_string();
    let map = composed.sourcemap.as_ref();
    let module = naga::front::wgsl::parse_str(&wgsl).map_err(|error| {
        diagnostics.validation_error(
            &wgsl,
            map,
            error.labels().filter_map(|(span, _)| span.to_range()),
            error.message().to_owned(),
        )
    })?;
    naga::valid::Validator::new(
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
            &wgsl,
            map,
            error.spans().filter_map(|(span, _)| span.to_range()),
            message,
        )
    })?;
    Ok(ComposedShader { wgsl })
}
