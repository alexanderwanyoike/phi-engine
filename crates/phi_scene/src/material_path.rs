use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer, Handle};
use phi_core::World;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{GameMaterial, SceneError};

/// A mesh material file in the assets folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialPath(AssetPath);

impl MaterialPath {
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        if path.kind()? != AssetKind::Material || path.label().is_some() {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self(path))
    }

    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }

    pub(crate) fn resolve(&self, world: &mut World) -> Result<Handle<GameMaterial>, SceneError> {
        let path = self.0.to_string();
        let server = world
            .get_resource_mut::<AssetServer>()
            .ok_or_else(|| SceneError::MaterialAssetStore(path.clone()))?;
        Ok(server.load(&path)?)
    }

    pub(crate) fn from_runtime(
        handle: Handle<GameMaterial>,
        server: Option<&AssetServer>,
    ) -> Result<Self, SceneError> {
        let path = server
            .and_then(|server| server.path(handle))
            .ok_or(SceneError::UnknownMaterialHandle(handle.id()))?;
        Ok(Self::new(&path.to_string())?)
    }
}

impl Serialize for MaterialPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for MaterialPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
