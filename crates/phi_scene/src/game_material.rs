use phi_asset::{AssetPath, Handle};
use serde::Deserialize;

use crate::{GameShaderSource, Image, MaterialParams, TextureFileLink};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PassCull {
    #[default]
    Back,
    Front,
    None,
}

/// One forward draw after the opaque meshes, as in Godot's next_pass (MIT).
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialPass {
    pub shader: GameShaderSource,
    pub cull: PassCull,
}

/// A loaded material. All passes share one set of named values.
#[derive(Debug, Clone, PartialEq)]
pub struct GameMaterial {
    pub(crate) path: AssetPath,
    pub(crate) shader: GameShaderSource,
    pub(crate) params: MaterialParams<TextureFileLink<Handle<Image>>>,
    pub(crate) stage: Option<crate::ScreenStage>,
    pub(crate) passes: Vec<MaterialPass>,
}

impl GameMaterial {
    pub fn path(&self) -> &AssetPath {
        &self.path
    }

    pub fn shader(&self) -> &GameShaderSource {
        &self.shader
    }

    pub fn stage(&self) -> Option<crate::ScreenStage> {
        self.stage
    }

    pub fn passes(&self) -> &[MaterialPass] {
        &self.passes
    }

    pub fn params(&self) -> &MaterialParams<TextureFileLink<Handle<Image>>> {
        &self.params
    }
}
