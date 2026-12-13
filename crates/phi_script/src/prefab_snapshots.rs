use std::collections::BTreeMap;

use phi_asset::{AssetKind, AssetRevision, AssetServer, LoadState};
use phi_core::World;
use phi_scene::{ExpandedPrefabNode, PrefabLibrary, SceneError};

use crate::wire_prefab::{WirePrefabNode, WirePrefabs};

#[derive(Default)]
pub(crate) struct PrefabSnapshots {
    revision: Option<AssetRevision>,
    library: PrefabLibrary,
    accepted: Option<BTreeMap<String, Vec<u32>>>,
    pending: bool,
}

pub(crate) struct PrefabSnapshot {
    prefabs: BTreeMap<String, Vec<ExpandedPrefabNode>>,
    versions: BTreeMap<String, Vec<u32>>,
}

impl PrefabSnapshot {
    pub(crate) fn wire(&self) -> WirePrefabs<'_> {
        self.prefabs
            .iter()
            .map(|(path, nodes)| {
                (
                    path.as_str(),
                    nodes.iter().map(WirePrefabNode::from).collect(),
                )
            })
            .collect()
    }
}

impl PrefabSnapshots {
    pub(crate) fn prepare(
        &mut self,
        world: &mut World,
    ) -> Result<Option<PrefabSnapshot>, SceneError> {
        let server = world.get_resource::<AssetServer>();
        let revision = server.map(AssetServer::revision);
        let library = world.get_resource::<PrefabLibrary>();
        let same_library = self
            .library
            .iter()
            .map(|(path, doc)| (path, std::ptr::from_ref(doc)))
            .eq(library
                .into_iter()
                .flat_map(PrefabLibrary::iter)
                .map(|(path, doc)| (path, std::ptr::from_ref(doc))));
        if !self.pending && self.accepted.is_some() && self.revision == revision && same_library {
            return Ok(None);
        }
        let versions: BTreeMap<_, _> = library
            .into_iter()
            .flat_map(PrefabLibrary::iter)
            .filter(|(_, prefab)| {
                prefab
                    .asset_paths()
                    .iter()
                    .filter(|path| path.kind() == Ok(AssetKind::Image))
                    .all(|path| {
                        matches!(
                            server.and_then(|server| server.state(path)),
                            Some(LoadState::Ready | LoadState::Failed(_))
                        )
                    })
            })
            .filter_map(|(path, prefab)| {
                prefab
                    .ready_model_versions(world)
                    .map(|versions| (path.to_owned(), versions))
            })
            .collect();
        let replaced = self
            .revision
            .zip(revision)
            .is_some_and(|(old, new)| !old.same_server(new));
        if !self.pending && !replaced && same_library && self.accepted.as_ref() == Some(&versions) {
            self.revision = revision;
            return Ok(None);
        }

        let library = library.cloned().unwrap_or_default();
        let mut prefabs = BTreeMap::new();
        for (path, prefab) in library.iter() {
            if versions.contains_key(path) {
                prefabs.insert(path.to_owned(), prefab.expanded_nodes(world)?);
            }
        }
        self.revision = revision;
        self.library = library;
        self.pending = true;
        Ok(Some(PrefabSnapshot { prefabs, versions }))
    }

    pub(crate) fn accept(&mut self, snapshot: PrefabSnapshot) {
        self.accepted = Some(snapshot.versions);
        self.pending = false;
    }
}
