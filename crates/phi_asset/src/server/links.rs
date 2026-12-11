use std::collections::{BTreeMap, BTreeSet};

use super::AssetServer;
use crate::{AssetError, AssetPath};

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
