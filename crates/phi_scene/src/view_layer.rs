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
            for (field, selection) in [
                (
                    "texture_camera2d.layers",
                    node.texture_camera2d.as_ref().map(|camera| &camera.layers),
                ),
                (
                    "texture_camera3d.layers",
                    node.texture_camera3d.as_ref().map(|camera| &camera.layers),
                ),
                (
                    "point_light.shadow_caster_layers",
                    node.point_light
                        .as_ref()
                        .map(|light| &light.shadow_caster_layers),
                ),
                (
                    "spot_light.shadow_caster_layers",
                    node.spot_light
                        .as_ref()
                        .map(|light| &light.shadow_caster_layers),
                ),
            ] {
                if let Some(selection) = selection {
                    layers.mask(selection).map_err(|source| {
                        let entity = node.name.as_deref().unwrap_or(path);
                        source.at(format!("entity {entity:?} at {path}.{field}"))
                    })?;
                }
            }
        }
        SceneNode::Model(node) => {
            node.resolve_view_layer(layers, path)?;
        }
        SceneNode::Prefab(_) => {}
    }
    Ok(())
}
