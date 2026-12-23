//! Desktop WESL composition for game materials.

use std::{borrow::Cow, error::Error as _};

use super::{ComposedShader, DepthPass, ShaderSymbols, ShaderUse};
use phi_render::ShaderError;
use phi_render::{MaterialShaderLayout, RenderLevel};
use phi_scene::GameShaderSource;
use wesl::sourcemap::{BasicSourceMap, SourceMap};
use wesl::syntax::{Attribute, Function, GlobalDeclaration, TranslationUnit};
use wgsl_parse::SyntaxNode;

use super::diagnostics::{syntax_error, ShaderDiagnostics};
use super::engine_modules::{module_path, ShaderResolver};
use super::hooks::{GameHook, GameHooks, SKY_SHIM};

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

fn functions(syntax: &TranslationUnit) -> impl Iterator<Item = &Function> {
    syntax
        .global_declarations
        .iter()
        .filter_map(|declaration| match declaration.node() {
            GlobalDeclaration::Function(function) => Some(function),
            _ => None,
        })
}

/// The game declares `name` with one parameter and a return value, as `fn screen` and
/// `fn sky` need.
fn has_entry_function(syntax: &TranslationUnit, name: &str) -> bool {
    functions(syntax).any(|function| {
        function.ident.name().as_str() == name
            && function.parameters.len() == 1
            && function.return_type.is_some()
    })
}

/// A sky shader has `fn sky` and none of the mesh hooks.
fn check_sky_functions(
    shader: &GameShaderSource,
    syntax: &TranslationUnit,
) -> Result<(), ShaderError> {
    if !has_entry_function(syntax, "sky") {
        return Err(ShaderError::at_file(
            shader.path(),
            "a sky shader needs fn sky(input: SkyInput) -> vec3<f32>",
        ));
    }
    if functions(syntax).any(|function| GameHook::named(function.ident.name().as_str()).is_some()) {
        return Err(ShaderError::at_file(
            shader.path(),
            "a sky shader has only fn sky",
        ));
    }
    Ok(())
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
    let (skinned, template, shadow_depth) = match use_ {
        ShaderUse::Screen => (false, "screen", false),
        ShaderUse::Sky => (false, "sky", false),
        ShaderUse::Forward { skinned } | ShaderUse::Pass { skinned } => (skinned, "forward", false),
        ShaderUse::Depth { skinned, pass } => (skinned, "depth", pass == DepthPass::Shadow),
    };
    let mut features = wesl::Features::new();
    features.set("full_level", level == RenderLevel::Full);
    features.set("skinned", skinned);
    features.set("shadow_depth", shadow_depth);

    let (syntax, declares_vertex_hook) = active_syntax(shader, &features)?;
    let diagnostics = ShaderDiagnostics::new(shader, &syntax);
    wesl::pass::validate_wesl(&syntax).map_err(|error| diagnostics.source_error(error))?;
    let screen = use_ == ShaderUse::Screen;
    let sky = use_ == ShaderUse::Sky;
    if screen && !has_entry_function(&syntax, "screen") {
        return Err(ShaderError::at_file(
            shader.path(),
            "a screen shader needs fn screen(in: ScreenInput) -> vec4<f32>",
        ));
    }
    if sky {
        check_sky_functions(shader, &syntax)?;
    }
    let mut hooks = if screen || sky {
        GameHooks::default()
    } else {
        game_hooks(&syntax, &diagnostics, use_)?
    };
    let bindings = declares_bindings(&syntax);
    let mut game = shader.source().to_owned();
    if bindings && !screen && !sky && hooks.is_empty() {
        // WESL only links modules reached by a declaration. Keep the parameter schema
        // in the WGSL even when the game uses every default hook.
        hooks.link_default_vertex(&mut game);
    }
    let shim = if sky {
        (SKY_SHIM.0, Cow::Borrowed(SKY_SHIM.1))
    } else {
        (&["material", "builtin_hooks"][..], hooks.shim())
    };
    let resolver = ShaderResolver::new(shader, game, shim);
    let mut compiler = wesl::Compiler::default().with_resolver(resolver);
    compiler.options.features = features;
    // Game and engine files form one shader. Hooks do not need a WESL package export.
    compiler.options.visibility = false;
    compiler.options.strip = !bindings;
    let mut composed = compiler
        .compile_module(&module_path("phi", &["material", template]))
        .map_err(|error| diagnostics.composition_error(error))?;
    order_declarations(&mut composed.syntax);
    let mut wgsl = composed.to_string();
    let map = composed.sourcemap.as_ref();
    let (mut module, mut info) = checked_module(&wgsl, map, &diagnostics)?;
    if level == RenderLevel::Standard && align_uniform(&mut composed.syntax, &module) {
        wgsl = composed.syntax.to_string();
        (module, info) = checked_module(&wgsl, map, &diagnostics)?;
    }
    let game = module_path("game", &["material"]);
    let names = module
        .global_variables
        .iter()
        .filter_map(|(_, variable)| {
            let name = variable.name.as_deref()?;
            let declaration = map?.item(name)?;
            (declaration.path == game).then(|| (name.to_owned(), declaration.name.clone()))
        })
        .collect();
    let symbols = ShaderSymbols {
        names,
        declares_vertex_hook,
    };
    ComposedShader::reflect(wgsl, symbols, use_, &module, &info)
        .map_err(|error| diagnostics.declaration_error(&error.declaration, None, error.message))
}

/// wesl 0.6.0 links the declarations in the order of its `HashMap`s, which changes from one
/// map to the next (wesl-rs issue #292). WGSL allows any order of module-scope declarations, so an
/// order by the mangled name gives the same text each time. Declarations with no name, such as
/// `const_assert`, keep their place before the named ones.
fn order_declarations(syntax: &mut TranslationUnit) {
    syntax
        .global_declarations
        .sort_by_cached_key(|declaration| {
            declaration
                .ident()
                .map(|ident| ident.name().as_str().to_owned())
        });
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
    let info = super::validator().validate(&module).map_err(|error| {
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
