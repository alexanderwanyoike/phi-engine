use phi_asset::{AssetError, AssetKind, AssetPath};

/// Desktop WESL or the validated variants for the current browser level.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameShaderSource {
    path: AssetPath,
    #[cfg(not(target_arch = "wasm32"))]
    source: String,
    #[cfg(target_arch = "wasm32")]
    variants: std::collections::BTreeMap<String, serde_json::Value>,
}

impl GameShaderSource {
    pub(crate) fn is_shader_file(path: &AssetPath) -> bool {
        path.kind() == Ok(AssetKind::Shader) && path.label().is_none()
    }

    /// The browser reader supplies all uses in one asset load.
    pub fn from_bytes(path: &AssetPath, bytes: &[u8]) -> Result<Self, AssetError> {
        if !Self::is_shader_file(path) {
            return Err(AssetError::WrongType {
                path: path.to_string(),
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let source = std::str::from_utf8(bytes).map_err(|error| AssetError::Parse {
            path: path.to_string(),
            kind: AssetKind::Shader,
            cause: error.to_string(),
        })?;
        Ok(Self {
            path: path.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            source: source.to_owned(),
            #[cfg(target_arch = "wasm32")]
            variants: read_variants(path, bytes)?,
        })
    }

    pub fn path(&self) -> &AssetPath {
        &self.path
    }

    #[cfg(target_arch = "wasm32")]
    pub fn variant(&self, name: &str) -> Option<&serde_json::Value> {
        self.variants.get(name)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// The browser variants of a shader, by name, which the web build writes as one JSON file.
#[cfg(any(test, target_arch = "wasm32"))]
fn read_variants(
    path: &AssetPath,
    bytes: &[u8],
) -> Result<std::collections::BTreeMap<String, serde_json::Value>, AssetError> {
    serde_json::from_slice(bytes).map_err(|cause| AssetError::Parse {
        path: path.to_string(),
        kind: AssetKind::Shader,
        cause: cause.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variants_file_refuses_a_key_two_times_with_its_json_path() {
        let path = AssetPath::new("assets/shaders/stone.wesl").unwrap();
        let error = read_variants(&path, b"{\"full\": {},\n \"full\": {}}")
            .expect_err("a key two times is an error")
            .to_string();
        assert!(
            error.contains("full: the object has the key \"full\" two times at line 2"),
            "{error}"
        );
    }
}
