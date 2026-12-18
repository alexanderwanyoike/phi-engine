use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer, Handle};
use phi_core::World;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{ParticleEffect, SceneError};

/// A `.vfx` effect file in the assets folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectPath(AssetPath);

impl EffectPath {
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        if path.kind()? != AssetKind::Effect || path.label().is_some() {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self(path))
    }

    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }

    pub(crate) fn resolve(&self, world: &mut World) -> Result<Handle<ParticleEffect>, SceneError> {
        let path = self.0.to_string();
        let server = world
            .get_resource_mut::<AssetServer>()
            .ok_or_else(|| SceneError::EffectAssetStore(path.clone()))?;
        Ok(server.load(&path)?)
    }

    pub(crate) fn from_runtime(
        handle: Handle<ParticleEffect>,
        server: Option<&AssetServer>,
    ) -> Result<Self, SceneError> {
        let path = server
            .and_then(|server| server.path(handle))
            .ok_or(SceneError::UnknownEffectHandle(handle.id()))?;
        Ok(Self::new(&path.to_string())?)
    }
}

impl Serialize for EffectPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for EffectPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
