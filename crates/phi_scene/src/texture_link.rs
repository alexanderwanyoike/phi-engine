use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer, Handle};
use serde::de::{self, value::MapAccessDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

use crate::{Image, RenderTextureId, RenderTextures, SceneError};

/// A texture used by a live material in the same asset store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureLink {
    Image(Handle<Image>),
    Render(RenderTextureId),
}

/// An image file or a texture label in a glTF model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexturePath(AssetPath);

impl TexturePath {
    /// Makes an image link from a project path.
    ///
    /// # Errors
    /// Returns an error for an invalid path, a non-image type or an invalid texture label.
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        let valid = match path.kind()? {
            AssetKind::Image => path.label().is_none(),
            AssetKind::Model => path.label().is_some_and(|label| {
                label
                    .strip_prefix("Texture")
                    .and_then(|index| index.parse::<u32>().ok())
                    .is_some_and(|index| label == format!("Texture{index}"))
            }),
            _ => false,
        };
        if !valid {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self(path))
    }

    /// The path and optional glTF texture label.
    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }
}

impl Serialize for TexturePath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for TexturePath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// Texture links in scene and prefab files use paths or project render texture names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum TextureFileLink {
    Image(TexturePath),
    Render { render_texture: String },
}

impl<'de> Deserialize<'de> for TextureFileLink {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(TextureLinkVisitor)
    }
}

struct TextureLinkVisitor;

impl<'de> Visitor<'de> for TextureLinkVisitor {
    type Value = TextureFileLink;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an image path or an object with a render_texture name")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        TexturePath::new(value)
            .map(TextureFileLink::Image)
            .map_err(E::custom)
    }

    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RenderName {
            render_texture: String,
        }

        let name = RenderName::deserialize(MapAccessDeserializer::new(map))?;
        Ok(TextureFileLink::Render {
            render_texture: name.render_texture,
        })
    }
}

impl From<TexturePath> for TextureFileLink {
    fn from(path: TexturePath) -> Self {
        Self::Image(path)
    }
}

impl TextureFileLink {
    /// Gives the asset path for an image link.
    pub fn image_path(&self) -> Option<&AssetPath> {
        match self {
            Self::Image(path) => Some(path.asset_path()),
            Self::Render { .. } => None,
        }
    }

    pub(crate) fn resolve_render(
        name: &str,
        textures: &RenderTextures,
    ) -> Result<TextureLink, TextureLinkError> {
        textures
            .get(name)
            .map(|(id, _)| TextureLink::Render(id))
            .ok_or_else(|| TextureLinkError::UnknownName {
                name: name.to_owned(),
                known: textures
                    .iter()
                    .map(|(_, name, _)| name.to_owned())
                    .collect(),
            })
    }

    pub(crate) fn resolve(
        &self,
        textures: &RenderTextures,
        image: impl FnOnce(&AssetPath) -> Result<Handle<Image>, SceneError>,
    ) -> Result<TextureLink, SceneError> {
        match self {
            Self::Image(path) => Ok(TextureLink::Image(image(path.asset_path())?)),
            Self::Render { render_texture } => Ok(Self::resolve_render(render_texture, textures)?),
        }
    }

    pub(crate) fn from_runtime(
        link: TextureLink,
        server: Option<&AssetServer>,
        textures: &RenderTextures,
    ) -> Result<Self, SceneError> {
        match link {
            TextureLink::Image(handle) => {
                let path = server
                    .and_then(|server| server.path(handle))
                    .ok_or(SceneError::UnknownImageHandle(handle.id()))?;
                Ok(Self::Image(TexturePath::new(&path.to_string())?))
            }
            TextureLink::Render(id) => {
                let (name, _) = textures
                    .by_id(id)
                    .ok_or(TextureLinkError::UnknownId(id.index()))?;
                Ok(Self::Render {
                    render_texture: name.to_owned(),
                })
            }
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TextureLinkError {
    #[error("unknown render texture {name:?}. Known names: {known:?}")]
    UnknownName { name: String, known: Vec<String> },
    #[error("render texture ID {0} has no project name")]
    UnknownId(u16),
    #[error("entity {entity:?} at {path}: {source}")]
    Node {
        entity: String,
        path: String,
        #[source]
        source: Box<TextureLinkError>,
    },
}

pub(crate) fn validate_material_node(
    node: &crate::EntityNode,
    path: &str,
    textures: &RenderTextures,
) -> Result<(), TextureLinkError> {
    if let Some(mesh) = &node.mesh3d {
        for (field, link) in [
            ("base_color_texture", &mesh.material.base_color_texture),
            ("emissive_texture", &mesh.material.emissive_texture),
        ] {
            if let Some(TextureFileLink::Render { render_texture }) = link {
                TextureFileLink::resolve_render(render_texture, textures).map_err(|source| {
                    TextureLinkError::Node {
                        entity: node.name.clone().unwrap_or_else(|| path.to_owned()),
                        path: format!("{path}.mesh3d.material.{field}"),
                        source: Box::new(source),
                    }
                })?;
            }
        }
    }
    Ok(())
}
