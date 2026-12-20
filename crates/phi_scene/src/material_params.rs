use std::collections::BTreeMap;

use phi_asset::AssetServer;
use phi_core::World;
use serde::{Deserialize, Serialize};
use serde_json::Number;

use crate::{RenderTextures, SceneError, TextureFileLink, TextureLink};

/// Named values supplied by a material file or one mesh.
pub type MaterialParams<T> = BTreeMap<String, MaterialParamValue<T>>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MaterialParamValue<T> {
    Number(Number),
    Vec2([f64; 2]),
    Vec3([f64; 3]),
    Color([f64; 4]),
    Texture(T),
}

impl<T> MaterialParamValue<T> {
    pub fn texture(&self) -> Option<&T> {
        match self {
            Self::Texture(texture) => Some(texture),
            _ => None,
        }
    }

    pub(crate) fn try_map_texture<U, E>(
        self,
        convert: impl FnOnce(T) -> Result<U, E>,
    ) -> Result<MaterialParamValue<U>, E> {
        Ok(match self {
            Self::Number(value) => MaterialParamValue::Number(value),
            Self::Vec2(value) => MaterialParamValue::Vec2(value),
            Self::Vec3(value) => MaterialParamValue::Vec3(value),
            Self::Color(value) => MaterialParamValue::Color(value),
            Self::Texture(value) => MaterialParamValue::Texture(convert(value)?),
        })
    }
}

/// Gives the file form of live values in the same world.
pub(crate) fn params_to_file(
    world: &World,
    params: &MaterialParams<TextureLink>,
) -> Result<MaterialParams<TextureFileLink>, SceneError> {
    let server = world.get_resource::<AssetServer>();
    let empty = RenderTextures::default();
    let textures = world.get_resource::<RenderTextures>().unwrap_or(&empty);
    params
        .iter()
        .map(|(name, value)| {
            let value = value
                .clone()
                .try_map_texture(|link| TextureFileLink::from_runtime(link, server, textures))?;
            Ok((name.clone(), value))
        })
        .collect()
}
