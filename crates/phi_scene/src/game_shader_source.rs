use phi_asset::{AssetError, AssetKind, AssetPath};

/// UTF-8 text of a game shader. The renderer checks the shader for each render level.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameShaderSource {
    path: AssetPath,
    source: String,
}

impl GameShaderSource {
    pub(crate) fn is_shader_file(path: &AssetPath) -> bool {
        path.kind() == Ok(AssetKind::Shader) && path.label().is_none()
    }

    /// Reads a WESL file without composing or compiling it.
    pub fn from_bytes(path: &AssetPath, bytes: &[u8]) -> Result<Self, AssetError> {
        if !Self::is_shader_file(path) {
            return Err(AssetError::WrongType {
                path: path.to_string(),
            });
        }
        let source = std::str::from_utf8(bytes).map_err(|error| AssetError::Parse {
            path: path.to_string(),
            kind: AssetKind::Shader,
            cause: error.to_string(),
        })?;
        Ok(Self {
            path: path.clone(),
            source: source.to_owned(),
        })
    }

    pub fn path(&self) -> &AssetPath {
        &self.path
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}
