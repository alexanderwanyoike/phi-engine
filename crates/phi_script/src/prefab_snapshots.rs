use std::collections::BTreeMap;

use phi_asset::{AssetKind, AssetServer, LoadState};
use phi_core::World;
use phi_scene::{ExpandedPrefabNode, PrefabLibrary, SceneError};

use crate::wire_prefab::{WirePrefabNode, WirePrefabs};

#[derive(Default)]
pub(crate) struct PrefabSnapshots {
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
        let versions: BTreeMap<_, _> = world
            .get_resource::<PrefabLibrary>()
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
        if !self.pending && self.accepted.as_ref() == Some(&versions) {
            return Ok(None);
        }

        let library = world
            .get_resource::<PrefabLibrary>()
            .cloned()
            .unwrap_or_default();
        let mut prefabs = BTreeMap::new();
        for (path, prefab) in library.iter() {
            if versions.contains_key(path) {
                prefabs.insert(path.to_owned(), prefab.expanded_nodes(world)?);
            }
        }
        self.pending = true;
        Ok(Some(PrefabSnapshot { prefabs, versions }))
    }

    pub(crate) fn accept(&mut self, snapshot: PrefabSnapshot) {
        self.accepted = Some(snapshot.versions);
        self.pending = false;
    }
}
