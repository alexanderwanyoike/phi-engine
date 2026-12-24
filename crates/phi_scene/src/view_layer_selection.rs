use serde::{de::Error as _, Deserialize, Deserializer, Serialize, Serializer};

/// A set of project view layers, as bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerMask(pub(crate) u32);

impl LayerMask {
    pub const ALL: Self = Self(u32::MAX);

    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Tests a layer bit against the mask, as in Bevy RenderLayers.
    pub const fn includes(self, layer_bit: u32) -> bool {
        self.0 & layer_bit != 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl Default for LayerMask {
    fn default() -> Self {
        Self::ALL
    }
}

/// The layer selection in a scene or prefab file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum ViewLayerSelection {
    #[default]
    All,
    Names(Vec<String>),
}

impl ViewLayerSelection {
    pub fn is_all(&self) -> bool {
        *self == Self::All
    }
}

impl Serialize for ViewLayerSelection {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::All => serializer.serialize_str("all"),
            Self::Names(names) => names.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for ViewLayerSelection {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Input {
            Name(String),
            Names(Vec<String>),
        }
        match Input::deserialize(deserializer)? {
            Input::Name(name) if name == "all" => Ok(Self::All),
            Input::Names(names) => Ok(Self::Names(names)),
            Input::Name(_) => Err(D::Error::custom(
                "layers must be \"all\" or a list of view layer names",
            )),
        }
    }
}

pub(crate) fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}
