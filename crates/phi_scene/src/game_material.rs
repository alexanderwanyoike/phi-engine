use phi_asset::AssetPath;

use crate::GameShaderSource;

/// A loaded mesh material and its shader dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameMaterial {
    path: AssetPath,
    shader: GameShaderSource,
}

impl GameMaterial {
    pub(crate) fn new(path: AssetPath, shader: GameShaderSource) -> Self {
        Self { path, shader }
    }

    pub fn path(&self) -> &AssetPath {
        &self.path
    }

    pub fn shader(&self) -> &GameShaderSource {
        &self.shader
    }
}
