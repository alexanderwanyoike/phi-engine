use std::{num::NonZeroUsize, ops::Range};

use phi_render::ShaderError;
use phi_scene::GameShaderSource;
use wesl::{
    error::Diagnostic,
    sourcemap::{BasicSourceMap, SourceMap},
    syntax::{GlobalDeclaration, Ident, TranslationUnit},
};

use super::engine_modules::module_path;

fn declaration_name(declaration: &GlobalDeclaration) -> Option<&Ident> {
    match declaration {
        GlobalDeclaration::Declaration(item) => Some(&item.ident),
        GlobalDeclaration::TypeAlias(item) => Some(&item.ident),
        GlobalDeclaration::Struct(item) => Some(&item.ident),
        GlobalDeclaration::Function(item) => Some(&item.ident),
        _ => None,
    }
}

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

pub(super) struct ShaderDiagnostics<'a> {
    shader: &'a GameShaderSource,
    active: &'a TranslationUnit,
}

impl<'a> ShaderDiagnostics<'a> {
    pub(super) fn new(shader: &'a GameShaderSource, active: &'a TranslationUnit) -> Self {
        Self { shader, active }
    }

    fn declaration_error(&self, name: &str, offset: Option<usize>, message: String) -> ShaderError {
        let declaration = self.active.global_declarations.iter().find(|item| {
            declaration_name(item.node()).is_some_and(|ident| ident.name().as_str() == name)
        });
        if let Some(item) = declaration {
            let start = item.span().start;
            if matches!(item.node(), GlobalDeclaration::Function(_)) {
                let (line, _) = line_column(self.shader.source(), start);
                return ShaderError {
                    function: Some(name.to_owned()),
                    line: NonZeroUsize::new(line),
                    ..ShaderError::at_file(self.shader.path(), message)
                };
            }
            return syntax_error(self.shader, offset.unwrap_or(start), message);
        }
        match offset {
            Some(offset) => syntax_error(self.shader, offset, message),
            None => ShaderError::at_file(self.shader.path(), message),
        }
    }

    pub(super) fn signature_error(&self) -> ShaderError {
        self.declaration_error(
            "surface",
            None,
            "fn surface must be fn surface(in: SurfaceInput) -> Surface".to_owned(),
        )
    }

    pub(super) fn source_error(&self, diagnostic: Diagnostic) -> ShaderError {
        let message = diagnostic.error.to_string();
        let offset = diagnostic.detail.span.map(|span| span.start);
        if let Some(name) = &diagnostic.detail.declaration {
            return self.declaration_error(name, offset, message);
        }
        match offset {
            Some(offset) => syntax_error(self.shader, offset, message),
            None => ShaderError::at_file(self.shader.path(), message),
        }
    }

    pub(super) fn composition_error(&self, error: wesl::Error) -> ShaderError {
        let diagnostic = Diagnostic::from(error);
        if diagnostic.detail.module_path.as_ref() == Some(&module_path("game", &["material"])) {
            return self.source_error(diagnostic);
        }
        ShaderError::at_file(self.shader.path(), diagnostic.error.to_string())
    }

    pub(super) fn validation_error(
        &self,
        wgsl: &str,
        map: Option<&BasicSourceMap>,
        ranges: impl Iterator<Item = Range<usize>>,
        message: String,
    ) -> ShaderError {
        let Some(map) = map else {
            return ShaderError::at_file(self.shader.path(), message);
        };
        let Ok(syntax) = wgsl.parse::<TranslationUnit>() else {
            return ShaderError::at_file(self.shader.path(), message);
        };
        let game_path = module_path("game", &["material"]);
        let shim_path = module_path("phi", &["material", "builtin_hooks"]);
        let mut shim_error = false;
        for range in ranges {
            for declaration in &syntax.global_declarations {
                if !declaration.span().range().contains(&range.start) {
                    continue;
                }
                let Some(entry) = declaration_name(declaration.node())
                    .and_then(|ident| map.item(ident.name().as_str()))
                else {
                    continue;
                };
                if entry.path == game_path {
                    return self.declaration_error(&entry.name, None, message);
                }
                shim_error |= entry.path == shim_path && entry.name == "hook_surface";
            }
        }
        if shim_error {
            return self.signature_error();
        }
        ShaderError::at_file(self.shader.path(), message)
    }
}
