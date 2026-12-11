use std::{collections::BTreeMap, sync::Arc};

use phi_asset::{AssetError, AssetPath};

use crate::ShaderError;

/// The state of a game material on the current renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialState {
    Ready,
    LoadFailed(AssetError),
    Failed(ShaderError),
}

/// A snapshot of the game material states for the host and agent tools.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MaterialStates(Arc<BTreeMap<AssetPath, MaterialState>>);

impl MaterialStates {
    pub fn get(&self, path: &AssetPath) -> Option<&MaterialState> {
        self.0.get(path)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&AssetPath, &MaterialState)> {
        self.0.iter()
    }
}

impl FromIterator<(AssetPath, MaterialState)> for MaterialStates {
    fn from_iter<T: IntoIterator<Item = (AssetPath, MaterialState)>>(iter: T) -> Self {
        Self(Arc::new(iter.into_iter().collect()))
    }
}
