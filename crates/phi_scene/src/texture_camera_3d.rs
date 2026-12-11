use phi_core::Color;
use serde::{Deserialize, Serialize};

use crate::{
    Camera3D, ClipPlane, ClipPlaneError, LayerMask, RenderTextureId, RenderTextures,
    ViewLayerNames, ViewLayerSelection,
};

/// The contents of a texture view before it draws meshes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraClear {
    #[default]
    Sky,
    Color(Color),
}

/// The shared camera fields. The file uses a name and the live camera uses a project-local ID.
/// Target, order and active follow Bevy 0.20.0 Camera (MIT or Apache 2.0). See THIRD_PARTY.md.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "T: Serialize, L: Serialize + Default + PartialEq",
        deserialize = "T: Deserialize<'de>, L: Deserialize<'de> + Default"
    )
)]
pub struct TextureCamera<T, L = LayerMask> {
    pub target: T,
    #[serde(default)]
    pub order: i32,
    #[serde(default = "active")]
    pub active: bool,
    #[serde(default = "fov")]
    pub fov_y_degrees: f32,
    #[serde(default = "near")]
    pub near: f32,
    #[serde(default = "far")]
    pub far: f32,
    #[serde(default)]
    pub clear: CameraClear,
    #[serde(
        default,
        skip_serializing_if = "crate::view_layer_selection::is_default"
    )]
    pub layers: L,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip_plane: Option<ClipPlane>,
}

/// An entity camera looks down its local -Z axis and draws into a named render texture.
pub type TextureCamera3D = TextureCamera<RenderTextureId>;
/// The camera in a scene or prefab file.
pub type TextureCamera3DFile = TextureCamera<String, ViewLayerSelection>;

const fn active() -> bool {
    true
}

fn fov() -> f32 {
    Camera3D::default().fov_y_degrees
}

fn near() -> f32 {
    Camera3D::default().near
}

fn far() -> f32 {
    Camera3D::default().far
}

impl<T, L> TextureCamera<T, L> {
    fn with_fields<U, M>(&self, target: U, layers: M) -> TextureCamera<U, M> {
        TextureCamera {
            target,
            order: self.order,
            active: self.active,
            fov_y_degrees: self.fov_y_degrees,
            near: self.near,
            far: self.far,
            clear: self.clear,
            layers,
            clip_plane: self.clip_plane,
        }
    }

    /// Checks the perspective limits and clip plane.
    ///
    /// # Errors
    /// Gives an error for invalid perspective limits or an invalid clip plane.
    pub fn validate_projection(&self) -> Result<(), TextureCameraError> {
        if !(self.fov_y_degrees > 0.0 && self.fov_y_degrees < 180.0) {
            return Err(TextureCameraError::FieldOfView(self.fov_y_degrees));
        }
        if !(self.near.is_finite()
            && self.far.is_finite()
            && self.near > 0.0
            && self.far > self.near)
        {
            return Err(TextureCameraError::ClipDistances {
                near: self.near,
                far: self.far,
            });
        }
        if let Some(plane) = self.clip_plane {
            plane.unit_normal()?;
        }
        Ok(())
    }
}

impl TextureCamera3D {
    /// Makes an active camera with the main camera's default projection.
    pub fn new(target: RenderTextureId) -> Self {
        Self {
            target,
            order: 0,
            active: true,
            fov_y_degrees: fov(),
            near: near(),
            far: far(),
            clear: CameraClear::Sky,
            layers: LayerMask::default(),
            clip_plane: None,
        }
    }

    pub(crate) fn to_file(
        self,
        textures: &RenderTextures,
        layers: &ViewLayerNames,
    ) -> Result<TextureCamera3DFile, TextureCameraError> {
        let (name, _) = textures
            .by_id(self.target)
            .ok_or(TextureCameraError::UnknownId(self.target.index()))?;
        Ok(self.with_fields(name.to_owned(), layers.selection(self.layers)?))
    }
}

impl TextureCamera3DFile {
    pub(crate) fn resolve(
        &self,
        textures: &RenderTextures,
        layers: &ViewLayerNames,
    ) -> Result<TextureCamera3D, TextureCameraError> {
        Ok(self.with_fields(self.target_id(textures)?, layers.mask(&self.layers)?))
    }

    fn target_id(&self, textures: &RenderTextures) -> Result<RenderTextureId, TextureCameraError> {
        let (id, _) =
            textures
                .get(&self.target)
                .ok_or_else(|| TextureCameraError::UnknownTarget {
                    name: self.target.clone(),
                    known: textures
                        .iter()
                        .map(|(_, name, _)| name.to_owned())
                        .collect(),
                })?;
        self.validate_projection()?;
        Ok(id)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TextureCameraError {
    #[error(transparent)]
    ViewLayer(#[from] crate::ViewLayerError),
    #[error(transparent)]
    ClipPlane(#[from] ClipPlaneError),
    #[error("unknown render texture {name:?}. Known names: {known:?}")]
    UnknownTarget { name: String, known: Vec<String> },
    #[error("render texture ID {0} has no project name")]
    UnknownId(u16),
    #[error("field of view must be between 0 and 180 degrees. It is {0}")]
    FieldOfView(f32),
    #[error("clipping distances need 0 < near < far. They are {near} and {far}")]
    ClipDistances { near: f32, far: f32 },
    #[error("entity {entity:?} at {path}.texture_camera3d: {source}")]
    Node {
        entity: String,
        path: String,
        #[source]
        source: Box<TextureCameraError>,
    },
    #[error("the prepared scene's render texture names or sizes changed")]
    PreparedMismatch,
}

pub(crate) fn validate_node(
    node: &crate::EntityNode,
    path: &str,
    textures: &RenderTextures,
) -> Result<(), TextureCameraError> {
    if let Some(camera) = &node.texture_camera3d {
        camera
            .target_id(textures)
            .map_err(|source| TextureCameraError::Node {
                entity: node.name.clone().unwrap_or_else(|| path.to_owned()),
                path: path.to_owned(),
                source: Box::new(source),
            })?;
    }
    Ok(())
}
