use std::any::Any;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{AssetError, AssetPath, AssetPathError, Handle};

pub trait Asset: Send + Sync + 'static {}
impl<T: Send + Sync + 'static> Asset for T {}
pub(crate) type AssetData = Arc<dyn Any + Send + Sync>;

pub type DependencyBytes = BTreeMap<AssetPath, Vec<u8>>;

/// Files a loader reads directly and paths it uses through their published asset handles.
#[derive(Default)]
pub struct AssetDependencies {
    pub bytes: Vec<AssetPath>,
    pub links: Vec<AssetPath>,
}

/// A format-specific loader. The server owns the file reads and typed IDs.
pub trait AssetLoader: Send + Sync + 'static {
    fn extensions(&self) -> &'static [&'static str];

    fn dependencies(&self, _bytes: &[u8], _path: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        Ok(Vec::new())
    }

    fn discover_dependencies(
        &self,
        bytes: &[u8],
        path: &AssetPath,
    ) -> Result<AssetDependencies, AssetError> {
        Ok(AssetDependencies {
            bytes: self.dependencies(bytes, path)?,
            links: Vec::new(),
        })
    }

    fn load(
        &self,
        bytes: &[u8],
        dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError>;
}

/// A file and all parts that the loader writes as one result.
pub struct LoadContext {
    pub(crate) path: AssetPath,
    pub(crate) parts: BTreeMap<AssetPath, AssetData>,
    pub(crate) warnings: Vec<String>,
    linked_assets: BTreeMap<AssetPath, u32>,
}

impl LoadContext {
    pub(crate) fn new(path: AssetPath, linked_assets: BTreeMap<AssetPath, u32>) -> Self {
        Self {
            path,
            parts: BTreeMap::new(),
            warnings: Vec::new(),
            linked_assets,
        }
    }

    pub fn path(&self) -> &AssetPath {
        &self.path
    }

    /// Gives the handle of a path the loader declared as a link.
    /// # Errors
    /// Returns an error if the loader did not declare the path.
    pub fn linked_asset<T: Asset>(&self, path: &AssetPath) -> Result<Handle<T>, AssetError> {
        self.linked_assets
            .get(path)
            .copied()
            .map(Handle::new)
            .ok_or_else(|| AssetError::InvalidOutput {
                path: self.path.to_string(),
                cause: format!("the loader did not declare the linked asset {path}"),
            })
    }

    pub fn set_asset<T: Asset>(&mut self, asset: T) {
        self.parts.insert(self.path.clone(), Arc::new(asset));
    }

    pub fn add_label<T: Asset>(&mut self, label: &str, asset: T) -> Result<(), AssetPathError> {
        self.parts
            .insert(self.path.with_label(label)?, Arc::new(asset));
        Ok(())
    }

    pub fn warn(&mut self, warning: impl Into<String>) {
        self.warnings.push(warning.into());
    }
}
