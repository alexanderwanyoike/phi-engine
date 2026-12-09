use std::collections::BTreeSet;

use crate::ProjectPath;

use super::AssetServer;

impl AssetServer {
    pub fn reload(&mut self, file: &ProjectPath) {
        self.reload_changed([file]);
    }

    /// Reloads each affected source once for a batch of file or folder changes.
    pub fn reload_changed<'a>(&mut self, files: impl IntoIterator<Item = &'a ProjectPath>) {
        let files: Vec<_> = files.into_iter().collect();
        let changed = |path: &ProjectPath| {
            files
                .iter()
                .any(|file| path.as_path().starts_with(file.as_path()))
        };
        let affected = self
            .dependencies
            .iter()
            .filter(|(path, deps)| {
                changed(path.file()) || deps.iter().any(|dep| changed(dep.file()))
            })
            .map(|(path, _)| path.clone());
        let direct = self
            .entries
            .keys()
            .filter(|path| path.label().is_none() && changed(path.file()))
            .cloned();
        let paths: BTreeSet<_> = affected.chain(direct).collect();
        for path in paths {
            if self.pending.contains_key(&path) {
                self.reload_after.insert(path);
            } else {
                self.start(path);
            }
        }
    }
}
