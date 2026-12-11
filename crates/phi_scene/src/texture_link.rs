use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer, Handle};
use phi_core::World;
use serde::de::{
    self,
    value::{MapAccessDeserializer, StrDeserializer},
    MapAccess, Visitor,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{fmt, marker::PhantomData};

use crate::{Image, RenderTextureId, RenderTextures, SceneError};

/// A texture used by a live material or sprite in the same world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextureLink {
    Image(Handle<Image>),
    Render(RenderTextureId),
}

impl TextureLink {
    /// The asset handle of an image link.
    pub fn image_handle(self) -> Option<Handle<Image>> {
        match self {
            Self::Image(handle) => Some(handle),
            Self::Render(_) => None,
        }
    }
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

impl AsRef<AssetPath> for TexturePath {
    fn as_ref(&self) -> &AssetPath {
        self.asset_path()
    }
}

impl TryFrom<&str> for TexturePath {
    type Error = AssetPathError;

    fn try_from(path: &str) -> Result<Self, Self::Error> {
        Self::new(path)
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
pub enum TextureFileLink<P = TexturePath> {
    Image(P),
    Render(RenderTextureName),
}

/// A reference to a named render texture in a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenderTextureName {
    pub render_texture: String,
}

impl<'de, P: Deserialize<'de>> Deserialize<'de> for TextureFileLink<P> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(TextureLinkVisitor(PhantomData))
    }
}

struct TextureLinkVisitor<P>(PhantomData<P>);

impl<'de, P: Deserialize<'de>> Visitor<'de> for TextureLinkVisitor<P> {
    type Value = TextureFileLink<P>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an image path or an object with a render_texture name")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        P::deserialize(StrDeserializer::<E>::new(value)).map(TextureFileLink::Image)
    }

    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
        RenderTextureName::deserialize(MapAccessDeserializer::new(map)).map(TextureFileLink::Render)
    }
}

impl<P> From<P> for TextureFileLink<P> {
    fn from(path: P) -> Self {
        Self::Image(path)
    }
}

impl RenderTextureName {
    /// Finds the ID of the named target in this project.
    ///
    /// # Errors
    /// Returns the known names if this name is not part of the project.
    pub fn resolve(&self, textures: &RenderTextures) -> Result<RenderTextureId, TextureLinkError> {
        textures
            .get(&self.render_texture)
            .map(|(id, _)| id)
            .ok_or_else(|| TextureLinkError::UnknownName {
                name: self.render_texture.clone(),
                known: textures
                    .iter()
                    .map(|(_, name, _)| name.to_owned())
                    .collect(),
            })
    }

    /// Gives the project name of a live target.
    ///
    /// # Errors
    /// Returns an error if the ID is not part of the project.
    pub fn from_id(
        id: RenderTextureId,
        textures: &RenderTextures,
    ) -> Result<Self, TextureLinkError> {
        let (name, _) = textures
            .by_id(id)
            .ok_or(TextureLinkError::UnknownId(id.index()))?;
        Ok(Self {
            render_texture: name.to_owned(),
        })
    }
}

impl<P: AsRef<AssetPath>> TextureFileLink<P> {
    /// Gives the asset path for an image link.
    pub fn image_path(&self) -> Option<&AssetPath> {
        match self {
            Self::Image(path) => Some(path.as_ref()),
            Self::Render(_) => None,
        }
    }

    /// Starts an image load or finds the named render texture in this world.
    /// # Errors
    /// Returns an error if the asset request or render texture name is invalid.
    pub fn load(&self, world: &mut World) -> Result<TextureLink, TextureLinkError> {
        match self {
            Self::Image(path) => Ok(TextureLink::Image(
                world
                    .resource_or_default::<AssetServer>()
                    .load::<Image>(&path.as_ref().to_string())?,
            )),
            Self::Render(name) => Ok(TextureLink::Render(
                name.resolve(
                    world
                        .get_resource::<RenderTextures>()
                        .unwrap_or(&RenderTextures::default()),
                )?,
            )),
        }
    }

    pub(crate) fn resolve(
        &self,
        textures: &RenderTextures,
        image: impl FnOnce(&AssetPath) -> Result<Handle<Image>, SceneError>,
    ) -> Result<TextureLink, SceneError> {
        match self {
            Self::Image(path) => Ok(TextureLink::Image(image(path.as_ref())?)),
            Self::Render(name) => Ok(TextureLink::Render(name.resolve(textures)?)),
        }
    }
}

impl<P: for<'a> TryFrom<&'a str, Error = AssetPathError>> TextureFileLink<P> {
    /// Gives a file link from a live texture in the same world.
    /// # Errors
    /// Returns an error if the handle or target ID has no valid path or name.
    pub fn from_runtime(
        link: TextureLink,
        server: Option<&AssetServer>,
        textures: &RenderTextures,
    ) -> Result<Self, SceneError> {
        match link {
            TextureLink::Image(handle) => {
                let path = server
                    .and_then(|server| server.path(handle))
                    .ok_or(SceneError::UnknownImageHandle(handle.id()))?;
                Ok(Self::Image(P::try_from(path.to_string().as_str())?))
            }
            TextureLink::Render(id) => Ok(Self::Render(RenderTextureName::from_id(id, textures)?)),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TextureLinkError {
    #[error("a texture link needs an image path or a render_texture name; got {0}")]
    InvalidValue(String),
    #[error(transparent)]
    Path(#[from] AssetPathError),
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

pub(crate) fn validate_texture_node(
    node: &crate::EntityNode,
    path: &str,
    textures: &RenderTextures,
) -> Result<(), TextureLinkError> {
    let check = |field: String, name: &RenderTextureName| {
        name.resolve(textures)
            .map(|_| ())
            .map_err(|source| TextureLinkError::Node {
                entity: node.name.clone().unwrap_or_else(|| path.to_owned()),
                path: format!("{path}.{field}"),
                source: Box::new(source),
            })
    };
    if let Some(sprite) = &node.sprite2d {
        if let Some(TextureFileLink::Render(name)) = &sprite.image {
            check("sprite2d.image".to_owned(), name)?;
        }
    }
    if let Some(mesh) = &node.mesh3d {
        for (field, link) in mesh.material.texture_links() {
            if let TextureFileLink::Render(name) = link {
                check(format!("mesh3d.material.{field}"), name)?;
            }
        }
        for (field, value) in mesh.material.params.iter().flatten() {
            if let Some(TextureFileLink::Render(name)) = value.texture() {
                check(format!("mesh3d.material.params.{field}"), name)?;
            }
        }
    }
    Ok(())
}
