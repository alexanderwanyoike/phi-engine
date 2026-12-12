use phi_asset::{AssetPath, Handle};

use crate::{GameShaderSource, Image, MaterialParams, TextureFileLink};

/// A loaded mesh material and its shader dependency.
#[derive(Debug, Clone, PartialEq)]
pub struct GameMaterial {
    path: AssetPath,
    shader: GameShaderSource,
    params: MaterialParams<TextureFileLink<Handle<Image>>>,
}

impl GameMaterial {
    pub(crate) fn new(
        path: AssetPath,
        shader: GameShaderSource,
        params: MaterialParams<TextureFileLink<Handle<Image>>>,
    ) -> Self {
        Self {
            path,
            shader,
            params,
        }
    }

    pub fn path(&self) -> &AssetPath {
        &self.path
    }

    pub fn shader(&self) -> &GameShaderSource {
        &self.shader
    }

    pub fn params(&self) -> &MaterialParams<TextureFileLink<Handle<Image>>> {
        &self.params
    }
}
