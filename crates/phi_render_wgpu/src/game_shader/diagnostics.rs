use std::{num::NonZeroUsize, ops::Range};

use phi_render::ShaderError;
use phi_scene::GameShaderSource;
use wesl::{
    error::Diagnostic,
    sourcemap::{BasicSourceMap, SourceMap},
    syntax::{GlobalDeclaration, TranslationUnit},
};

use super::engine_modules::module_path;

pub(super) fn line_column(source: &str, offset: usize) -> (usize, usize) {
    let prefix = &source[..source.floor_char_boundary(offset.min(source.len()))];
    let line = prefix.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .map_or(1, |line| line.chars().count() + 1);
    (line, column)
}

pub(super) fn syntax_error(
    shader: &GameShaderSource,
    offset: usize,
    message: String,
) -> ShaderError {
    let (line, column) = line_column(shader.source(), offset);
    ShaderError {
        line: NonZeroUsize::new(line),
        column: NonZeroUsize::new(column),
        ..ShaderError::at_file(shader.path(), message)
    }
}

fn function_error(shader: &GameShaderSource, function: &str, message: String) -> ShaderError {
    let line = shader
        .source()
        .parse::<TranslationUnit>()
        .ok()
        .and_then(|syntax| {
            syntax.global_declarations.iter().find_map(|declaration| {
                let GlobalDeclaration::Function(candidate) = declaration.node() else {
                    return None;
                };
                (candidate.ident.name().as_str() == function)
                    .then(|| line_column(shader.source(), declaration.span().start).0)
            })
        });
    ShaderError {
        function: Some(function.to_owned()),
        line: line.and_then(NonZeroUsize::new),
        ..ShaderError::at_file(shader.path(), message)
    }
}

pub(super) fn signature_error(shader: &GameShaderSource) -> ShaderError {
    function_error(
        shader,
        "surface",
        "fn surface must be fn surface(in: SurfaceInput) -> Surface".to_owned(),
    )
}

pub(super) fn composition_error(shader: &GameShaderSource, error: wesl::Error) -> ShaderError {
    let diagnostic = Diagnostic::from(error);
    if diagnostic.detail.module_path.as_ref() == Some(&module_path("game", &["material"])) {
        if let Some(function) = &diagnostic.detail.declaration {
            return function_error(shader, function, diagnostic.error.to_string());
        }
        if let Some(span) = diagnostic.detail.span {
            return syntax_error(shader, span.start, diagnostic.error.to_string());
        }
    }
    ShaderError::at_file(shader.path(), diagnostic.to_string())
}

pub(super) fn validation_error(
    shader: &GameShaderSource,
    wgsl: &str,
    map: Option<&BasicSourceMap>,
    ranges: impl Iterator<Item = Range<usize>>,
    message: String,
) -> ShaderError {
    let Some(map) = map else {
        return ShaderError::at_file(shader.path(), message);
    };
    let Ok(syntax) = wgsl.parse::<TranslationUnit>() else {
        return ShaderError::at_file(shader.path(), message);
    };
    let game_path = module_path("game", &["material"]);
    let shim_path = module_path("phi", &["material", "builtin_hooks"]);
    let mut shim_error = false;
    for range in ranges {
        for declaration in &syntax.global_declarations {
            let span = declaration.span();
            if !span.range().contains(&range.start) {
                continue;
            }
            let GlobalDeclaration::Function(function) = declaration.node() else {
                continue;
            };
            let name = function.ident.name();
            let Some(entry) = map.item(name.as_str()) else {
                continue;
            };
            let diagnostic = Diagnostic::from(wesl::Error::Custom(message.clone()))
                .with_declaration(name.to_string())
                .with_sourcemap(map);
            if entry.path == game_path {
                return function_error(
                    shader,
                    diagnostic
                        .detail
                        .declaration
                        .as_deref()
                        .unwrap_or(&entry.name),
                    message,
                );
            }
            shim_error |= entry.path == shim_path && entry.name == "hook_surface";
        }
    }
    if shim_error {
        return signature_error(shader);
    }
    ShaderError::at_file(shader.path(), message)
}
