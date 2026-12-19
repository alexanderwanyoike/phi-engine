use std::{fmt, marker::PhantomData};

use phi_asset::{Asset, AssetKind, AssetPath, AssetPathError, AssetServer, Handle};
use phi_core::World;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::SceneError;

/// An asset that a scene names by one file of its own kind.
pub trait FileAsset: Asset {
    const KIND: AssetKind;

    /// The error when the world has no `AssetServer` to load `path`.
    fn no_asset_store(path: String) -> SceneError;

    /// The error when the `AssetServer` has no path for the handle `id`.
    fn unknown_handle(id: u32) -> SceneError;
}

/// A file of the asset kind of `A` in the assets folder.
pub struct FilePath<A> {
    path: AssetPath,
    asset: PhantomData<fn() -> A>,
}

impl<A: FileAsset> FilePath<A> {
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        if path.kind()? != A::KIND || path.label().is_some() {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self {
            path,
            asset: PhantomData,
        })
    }

    pub fn asset_path(&self) -> &AssetPath {
        &self.path
    }

    pub(crate) fn resolve(&self, world: &mut World) -> Result<Handle<A>, SceneError> {
        let path = self.path.to_string();
        let server = world
            .get_resource_mut::<AssetServer>()
            .ok_or_else(|| A::no_asset_store(path.clone()))?;
        Ok(server.load(&path)?)
    }

    pub(crate) fn from_runtime(
        handle: Handle<A>,
        server: Option<&AssetServer>,
    ) -> Result<Self, SceneError> {
        let path = server
            .and_then(|server| server.path(handle))
            .ok_or(A::unknown_handle(handle.id()))?;
        Ok(Self::new(&path.to_string())?)
    }
}

impl<A> fmt::Debug for FilePath<A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("FilePath").field(&self.path).finish()
    }
}

impl<A> Clone for FilePath<A> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            asset: PhantomData,
        }
    }
}

impl<A> PartialEq for FilePath<A> {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path
    }
}

impl<A> Eq for FilePath<A> {}

impl<A> Serialize for FilePath<A> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.path.to_string())
    }
}

impl<'de, A: FileAsset> Deserialize<'de> for FilePath<A> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
