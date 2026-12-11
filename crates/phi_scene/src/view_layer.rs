use crate::{SceneNode, ViewLayerNames};

/// One project-local view layer. Layer 0 is the default layer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ViewLayer(pub(crate) u8);

impl ViewLayer {
    /// Gives the bit for this layer, as in Bevy RenderLayers.
    pub const fn bit(self) -> u32 {
        1 << self.0
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ViewLayerError {
    #[error("unknown view layer {name:?}. Known names: {known:?}")]
    UnknownName { name: String, known: Vec<String> },
    #[error("view layer index {0} has no project name")]
    UnknownIndex(u8),
    #[error("{location}: {source}")]
    At {
        location: String,
        #[source]
        source: Box<ViewLayerError>,
    },
    #[error("the prepared scene's view layer names changed")]
    PreparedMismatch,
}

impl ViewLayerError {
    pub(crate) fn at(self, location: String) -> Self {
        Self::At {
            location,
            source: Box::new(self),
        }
    }
}

pub(crate) fn validate_node(
    node: &SceneNode,
    path: &str,
    layers: &ViewLayerNames,
) -> Result<(), ViewLayerError> {
    match node {
        SceneNode::Entity(node) => {
            if let Some(name) = &node.view_layer {
                layers.layer(name).map_err(|source| {
                    let entity = node.name.as_deref().unwrap_or(path);
                    source.at(format!("entity {entity:?} at {path}.view_layer"))
                })?;
            }
            if let Some(camera) = &node.texture_camera3d {
                layers.mask(&camera.layers).map_err(|source| {
                    let entity = node.name.as_deref().unwrap_or(path);
                    source.at(format!(
                        "entity {entity:?} at {path}.texture_camera3d.layers"
                    ))
                })?;
            }
        }
        SceneNode::Model(node) => {
            node.resolve_view_layer(layers, path)?;
        }
        SceneNode::Prefab(_) => {}
    }
    Ok(())
}
