use std::collections::{BTreeMap, BTreeSet};

use super::AssetServer;
use crate::{AssetError, AssetPath, LoadState};

impl AssetServer {
    pub fn hold(&mut self, paths: impl IntoIterator<Item = AssetPath>) {
        for path in paths {
            match self.request(&path, None) {
                Ok(_) => self.hold_requested(path),
                Err(error) => tracing::error!(%path, %error),
            }
        }
    }

    pub(super) fn link_assets(
        &mut self,
        path: &AssetPath,
        links: Vec<AssetPath>,
    ) -> Result<BTreeMap<AssetPath, u32>, AssetError> {
        let mut handles = BTreeMap::new();
        for link in links {
            let id = self
                .request(&link, None)
                .map_err(|error| AssetError::InvalidOutput {
                    path: path.to_string(),
                    cause: error.to_string(),
                })?;
            handles.insert(link, id);
        }
        if handles.is_empty() {
            self.asset_links.remove(path);
        } else {
            self.asset_links
                .insert(path.clone(), handles.keys().cloned().collect());
            if self.held.contains(path) {
                for link in handles.keys() {
                    self.hold_requested(link.clone());
                }
            }
        }
        Ok(handles)
    }

    /// The state of the file together with the assets that it links, at each depth, as a hold
    /// of the file waits for them. The first failure in link order gives the state, else a load
    /// of one of them. A file with no request gives `None`.
    pub fn linked_state(&self, path: &AssetPath) -> Option<LoadState> {
        let mut state = LoadState::Ready;
        for path in self.with_links(path)? {
            match self.state(&path) {
                Some(LoadState::Ready) => {}
                Some(LoadState::Failed(error)) => return Some(LoadState::Failed(error.clone())),
                Some(LoadState::Loading) | None => state = LoadState::Loading,
            }
        }
        Some(state)
    }

    /// The load error of the file, or else the first load error of an asset that it links, at
    /// each depth. As with `load_error`, a retry keeps the error until its load is ready.
    pub fn linked_load_error(&self, path: &AssetPath) -> Option<AssetError> {
        self.with_links(path)?.iter().find_map(|path| {
            self.entries
                .get(path)
                .and_then(|entry| entry.load_error().cloned())
        })
    }

    fn with_links(&self, path: &AssetPath) -> Option<Vec<AssetPath>> {
        self.entries.get(path)?;
        let mut paths = vec![path.clone()];
        self.include_asset_links(&mut paths);
        Some(paths)
    }

    fn hold_requested(&mut self, path: AssetPath) {
        let mut paths = vec![path];
        self.include_asset_links(&mut paths);
        self.held.extend(paths);
    }

    pub(super) fn include_asset_links(&self, paths: &mut Vec<AssetPath>) {
        let mut seen: BTreeSet<_> = paths.iter().cloned().collect();
        let mut index = 0;
        while index < paths.len() {
            if let Some(links) = self.asset_links.get(&paths[index].without_label()) {
                paths.extend(
                    links
                        .iter()
                        .filter(|&link| seen.insert(link.clone()))
                        .cloned(),
                );
            }
            index += 1;
        }
    }
}
