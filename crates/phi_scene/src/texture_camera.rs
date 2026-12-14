use crate::{ClipPlaneError, EntityNode, RenderTextureId, RenderTextures};

pub(crate) const fn active() -> bool {
    true
}

pub(crate) fn target_id(
    name: &str,
    textures: &RenderTextures,
) -> Result<RenderTextureId, TextureCameraError> {
    textures
        .get(name)
        .map(|(id, _)| id)
        .ok_or_else(|| TextureCameraError::UnknownTarget {
            name: name.to_owned(),
            known: textures
                .iter()
                .map(|(_, name, _)| name.to_owned())
                .collect(),
        })
}

pub(crate) fn target_name(
    id: RenderTextureId,
    textures: &RenderTextures,
) -> Result<String, TextureCameraError> {
    textures
        .by_id(id)
        .map(|(name, _)| name.to_owned())
        .ok_or(TextureCameraError::UnknownId(id.index()))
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
    #[error("half_height must be finite and above 0, such as 3. It is {0}")]
    HalfHeight(f32),
    #[error("clipping distances need 0 < near < far. They are {near} and {far}")]
    ClipDistances { near: f32, far: f32 },
    #[error("entity {entity:?} at {path}: {source}")]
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
    node: &EntityNode,
    path: &str,
    textures: &RenderTextures,
) -> Result<(), TextureCameraError> {
    let at = |field, source| TextureCameraError::Node {
        entity: node.name.clone().unwrap_or_else(|| path.to_owned()),
        path: format!("{path}.{field}"),
        source: Box::new(source),
    };
    if let Some(camera) = &node.texture_camera2d {
        camera
            .target_id(textures)
            .map_err(|source| at("texture_camera2d", source))?;
    }
    if let Some(camera) = &node.texture_camera3d {
        camera
            .target_id(textures)
            .map_err(|source| at("texture_camera3d", source))?;
    }
    Ok(())
}
