use std::collections::{BTreeMap, BTreeSet};

use phi_asset::{AssetServer, Handle, LoadState, ProjectPath};
use phi_scene::Model;

#[derive(Default)]
pub(crate) struct ModelReloadNotices {
    pending: BTreeMap<Handle<Model>, u32>,
    reported: BTreeSet<Handle<Model>>,
}

impl ModelReloadNotices {
    pub(crate) fn track(&mut self, server: &AssetServer, changes: &BTreeSet<ProjectPath>) {
        for (handle, version, _) in server.assets::<Model>().iter() {
            if self.reported.contains(&handle) {
                continue;
            }
            let Some(path) = server.path(handle) else {
                continue;
            };
            if path.label().is_none()
                && changes
                    .iter()
                    .any(|change| path.file().as_path().starts_with(change.as_path()))
            {
                self.pending.entry(handle).or_insert(version);
            }
        }
    }

    pub(crate) fn report(&mut self, server: &AssetServer) {
        if self.pending.is_empty() {
            return;
        }
        let models = server.assets::<Model>();
        let reported = &mut self.reported;
        self.pending.retain(|handle, before| match server.handle_state(*handle) {
            Some(LoadState::Ready)
                if models.version(*handle).is_some_and(|version| version > *before) =>
            {
                if let Some(path) = server.path(*handle) {
                    tracing::info!(%path, "Model material values and node transforms update on the next scene load");
                    reported.insert(*handle);
                }
                false
            }
            Some(LoadState::Failed(_)) | None => false,
            _ => true,
        });
    }
}
