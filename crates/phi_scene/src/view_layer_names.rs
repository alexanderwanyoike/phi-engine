use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::layer_names::{LayerNames, LayerNamesError};
use crate::{LayerMask, ViewLayer, ViewLayerError, ViewLayerSelection};

/// Worlds without project settings have the default layer only.
pub fn view_layer_names(world: &phi_core::World) -> &ViewLayerNames {
    static DEFAULT: std::sync::LazyLock<ViewLayerNames> =
        std::sync::LazyLock::new(ViewLayerNames::default);
    world.get_resource::<ViewLayerNames>().unwrap_or(&DEFAULT)
}

/// The view layer names of a project. Layer 0 is always named default.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ViewLayerNames(LayerNames);

#[derive(Debug, thiserror::Error)]
pub enum ViewLayerNamesError {
    #[error("render.view_layers can have at most 31 names in addition to default")]
    Count,
    #[error("render.view_layers has an empty name")]
    EmptyName,
    #[error("duplicate render.view_layers name {0:?}")]
    Duplicate(String),
    #[error("default is a reserved view layer name; do not put it in render.view_layers")]
    DefaultReserved,
}

impl ViewLayerNames {
    /// Adds the given layer names after the default layer, in the given order.
    ///
    /// # Errors
    /// Returns an error for invalid, reserved, duplicate or too many names.
    pub fn new(names: Vec<String>) -> Result<Self, ViewLayerNamesError> {
        if names.iter().any(|name| name == "default") {
            return Err(ViewLayerNamesError::DefaultReserved);
        }
        // Bevy 0.20.0 RenderLayers (MIT or Apache-2.0) reserves layer 0 for the default.
        let names = std::iter::once("default".to_owned()).chain(names).collect();
        LayerNames::new(names)
            .map(Self)
            .map_err(|error| match error {
                LayerNamesError::Count => ViewLayerNamesError::Count,
                LayerNamesError::EmptyName => ViewLayerNamesError::EmptyName,
                LayerNamesError::Duplicate(name) => ViewLayerNamesError::Duplicate(name),
            })
    }

    /// Gives the names in bit order, including default.
    pub fn names(&self) -> &[String] {
        self.0.names()
    }

    /// Gives the bit of a known layer.
    pub fn bit(&self, name: &str) -> Option<u32> {
        self.0.bit(name)
    }

    /// Gives the layer with this project name.
    /// # Errors
    /// Returns an error for an unknown name.
    pub fn layer(&self, name: &str) -> Result<ViewLayer, ViewLayerError> {
        self.bit(name)
            .map(|bit| ViewLayer(bit.trailing_zeros() as u8))
            .ok_or_else(|| self.unknown_name(name))
    }

    /// Gives the project name of a layer.
    /// # Errors
    /// Returns an error if the layer is not in this project.
    pub fn name(&self, layer: ViewLayer) -> Result<&str, ViewLayerError> {
        self.names()
            .get(usize::from(layer.0))
            .map(String::as_str)
            .ok_or(ViewLayerError::UnknownIndex(layer.0))
    }

    /// Converts camera layer names to a project-local mask.
    /// # Errors
    /// Returns an error for an unknown layer name.
    pub fn mask(&self, selection: &ViewLayerSelection) -> Result<LayerMask, ViewLayerError> {
        match selection {
            ViewLayerSelection::All => Ok(LayerMask::ALL),
            ViewLayerSelection::Names(names) => self
                .bits(names)
                .map(LayerMask)
                .map_err(|name| self.unknown_name(name)),
        }
    }

    /// Gives the names of a camera mask in project order.
    /// # Errors
    /// Returns an error if a selected bit has no project name.
    pub fn selection(&self, mask: LayerMask) -> Result<ViewLayerSelection, ViewLayerError> {
        if mask == LayerMask::ALL {
            return Ok(ViewLayerSelection::All);
        }
        let names = (0..32)
            .map(ViewLayer)
            .filter(|layer| mask.includes(layer.bit()))
            .map(|layer| self.name(layer).map(str::to_owned))
            .collect::<Result<_, _>>()?;
        Ok(ViewLayerSelection::Names(names))
    }

    fn unknown_name(&self, name: &str) -> ViewLayerError {
        ViewLayerError::UnknownName {
            name: name.to_owned(),
            known: self.names().to_vec(),
        }
    }

    /// Gives the mask of the named layers.
    ///
    /// # Errors
    /// Returns the first unknown name.
    pub fn bits<'a>(&self, names: &'a [String]) -> Result<u32, &'a str> {
        self.0.bits(names)
    }
}

impl Serialize for ViewLayerNames {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.names()[1..].serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ViewLayerNames {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Vec::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
