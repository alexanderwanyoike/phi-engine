use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{Asset, Handle};

/// A typed view of available data. Clones share the asset values.
#[derive(Debug)]
pub struct Assets<T> {
    pub(crate) entries: BTreeMap<Handle<T>, (u32, Arc<T>)>,
}

impl<T> Default for Assets<T> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }
}

impl<T> Clone for Assets<T> {
    fn clone(&self) -> Self {
        Self {
            entries: self.entries.clone(),
        }
    }
}

impl<T: Asset> Assets<T> {
    pub fn get(&self, handle: Handle<T>) -> Option<&Arc<T>> {
        self.entries.get(&handle).map(|(_, data)| data)
    }

    pub fn version(&self, handle: Handle<T>) -> Option<u32> {
        self.entries.get(&handle).map(|(version, _)| *version)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Handle<T>, u32, &Arc<T>)> {
        self.entries
            .iter()
            .map(|(handle, (version, data))| (*handle, *version, data))
    }
}
