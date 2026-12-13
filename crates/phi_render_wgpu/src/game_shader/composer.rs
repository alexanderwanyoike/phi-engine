//! Desktop WESL composition for game materials.

use std::error::Error as _;

use super::{ComposedShader, DepthPass, FrameInputs, ShaderUse};
use phi_render::ShaderError;
use phi_render::{MaterialShaderLayout, RenderLevel};
use phi_scene::GameShaderSource;
use wesl::sourcemap::{BasicSourceMap, SourceMap};
use wesl::syntax::{Attribute, GlobalDeclaration, TranslationUnit};

use super::diagnostics::{syntax_error, ShaderDiagnostics};
use super::engine_modules::{module_path, ShaderResolver};
use super::hooks::{GameHook, GameHooks};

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

fn active_syntax(
    shader: &GameShaderSource,
    features: &wesl::Features,
) -> Result<(TranslationUnit, bool), ShaderError> {
    let mut syntax = shader
        .source()
        .parse::<TranslationUnit>()
        .map_err(|error| syntax_error(shader, error.span.start, error.to_string()))?;
    // A hook declaration can be inactive in the forward pass and active in a depth pass.
    let declares_vertex_hook = syntax.global_declarations.iter().any(|declaration| {
        matches!(
            declaration.node(),
            GlobalDeclaration::Function(function)
                if function.ident.name().as_str() == GameHook::Vertex.name()
        )
    });
    // The shim must select the same declarations as the composed template.
    wesl::pass::condcomp(&mut syntax, features).map_err(|error| {
        let diagnostic = wesl::error::Diagnostic::from(error);
        match diagnostic.detail.span {
            Some(span) => syntax_error(shader, span.start, diagnostic.error.to_string()),
            None => ShaderError::at_file(shader.path(), diagnostic.to_string()),
        }
    })?;
    wesl::pass::retarget_idents(&mut syntax);
    Ok((syntax, declares_vertex_hook))
}

fn game_hooks(
    syntax: &TranslationUnit,
    diagnostics: &ShaderDiagnostics<'_>,
    use_: ShaderUse,
) -> Result<GameHooks, ShaderError> {
    let mut hooks = GameHooks::default();
    for declaration in &syntax.global_declarations {
        let GlobalDeclaration::Function(function) = declaration.node() else {
            continue;
        };
        let name = function.ident.name();
        if let Some(hook) = GameHook::named(name.as_str()) {
            if matches!(use_, ShaderUse::Depth { .. }) && !matches!(hook, GameHook::Vertex) {
                continue;
            }
            if function.parameters.len() != 1 || function.return_type.is_none() {
                return Err(diagnostics.signature_error(hook));
            }
            hooks.enable(hook);
        }
    }
    Ok(hooks)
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

/// Composes the built-in template with game hooks, then validates its WGSL.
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
    let (skinned, template, fragment, shadow_depth) = match use_ {
        ShaderUse::Screen => (false, "screen", Some("fs_screen"), false),
        ShaderUse::Forward { skinned } | ShaderUse::Pass { skinned } => (
            skinned,
            "forward",
            Some(crate::pass_3d::MESH_FORWARD_FRAGMENT),
            false,
        ),
        ShaderUse::Depth {
            pass: DepthPass::Shadow,
            skinned,
        } => (skinned, "depth", None, true),
        ShaderUse::Depth {
            pass: DepthPass::AmbientOcclusion,
            skinned,
        } => (skinned, "depth", Some("fs_ao_prepass"), false),
    };
    let mut features = wesl::Features::new();
    features.set("full_level", level == RenderLevel::Full);
    features.set("skinned", skinned);
    features.set("shadow_depth", shadow_depth);

    let (syntax, declares_vertex_hook) = active_syntax(shader, &features)?;
    let diagnostics = ShaderDiagnostics::new(shader, &syntax);
    wesl::pass::validate_wesl(&syntax).map_err(|error| diagnostics.source_error(error))?;
    let screen = use_ == ShaderUse::Screen;
    if screen && !syntax.global_declarations.iter().any(|declaration| matches!(
        declaration.node(), GlobalDeclaration::Function(f) if f.ident.name().as_str() == "screen" && f.parameters.len() == 1 && f.return_type.is_some()
    )) {
        return Err(ShaderError::at_file(shader.path(), "a screen shader needs fn screen(in: ScreenInput) -> vec4<f32>"));
    }
    let hooks = if screen {
        GameHooks::default()
    } else {
        game_hooks(&syntax, &diagnostics, use_)?
    };
    let resolver = ShaderResolver::new(shader, hooks.shim());
    let mut compiler = wesl::Compiler::default().with_resolver(resolver);
    compiler.options.features = features;
    // Game and engine files form one shader. Hooks do not need a WESL package export.
    compiler.options.visibility = false;
    let bindings = declares_bindings(&syntax);
    let use_defaults = !screen && hooks.is_empty();
    let layout = if bindings && use_defaults {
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
    compiler.options.strip = !bindings || use_defaults;
    let mut composed = compiler
        .compile_module(&module_path("phi", &["material", template]))
        .map_err(|error| diagnostics.composition_error(error))?;
    let mut wgsl = composed.to_string();
    let map = composed.sourcemap.as_ref();
    let (mut module, mut info) = checked_module(&wgsl, map, &diagnostics)?;
    if level == RenderLevel::Standard && align_uniform(&mut composed.syntax, &module) {
        wgsl = composed.syntax.to_string();
        (module, info) = checked_module(&wgsl, map, &diagnostics)?;
    }
    let material_layout = match layout {
        Some(layout) => layout,
        None => material_layout(&module, map, &diagnostics)?,
    };
    Ok(ComposedShader {
        frame_inputs: if screen {
            FrameInputs::reflect(&module, &info)
        } else {
            FrameInputs::default()
        },
        wgsl,
        material_layout,
        active_textures: crate::material_reflection::active_material_textures(
            &module, &info, fragment,
        ),
        vertex_reads: crate::material_reflection::active_material_textures(&module, &info, None),
        declares_vertex_hook,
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

// WebGL2 requires the struct span itself to match the 16-byte buffer alignment.
// The first field always starts at zero, so its alignment leaves every offset intact.
fn align_uniform(syntax: &mut TranslationUnit, module: &naga::Module) -> bool {
    use wesl::syntax::{Expression, LiteralExpression};
    let name = module.global_variables.iter().find_map(|(_, var)| {
        let binding = var.binding?;
        if binding.group != MaterialShaderLayout::GROUP
            || binding.binding != MaterialShaderLayout::UNIFORM_BINDING
        {
            return None;
        }
        let ty = &module.types[var.ty];
        match ty.inner {
            naga::TypeInner::Struct { span, .. } if span % 16 != 0 => ty.name.as_deref(),
            _ => None,
        }
    });
    let Some(name) = name else { return false };
    for declaration in &mut syntax.global_declarations {
        let GlobalDeclaration::Struct(ty) = declaration.node_mut() else {
            continue;
        };
        if ty.ident.name().as_str() == name {
            let attributes = &mut ty.members[0].attributes;
            attributes.retain(|attr| !matches!(attr.node(), Attribute::Align(_)));
            attributes.push(
                Attribute::Align(Expression::Literal(LiteralExpression::AbstractInt(16)).into())
                    .into(),
            );
            return true;
        }
    }
    false
}
