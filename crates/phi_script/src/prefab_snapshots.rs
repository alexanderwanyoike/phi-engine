use std::collections::{BTreeMap, BTreeSet};

use phi_core::World;
use phi_scene::{ExpandedPrefabNode, PrefabLibrary, SceneError};

use crate::wire_prefab::{WirePrefabNode, WirePrefabs};

#[derive(Default)]
pub(crate) struct PrefabSnapshots {
    accepted: Option<BTreeSet<String>>,
    pending: bool,
}

pub(crate) struct PrefabSnapshot {
    prefabs: BTreeMap<String, Vec<ExpandedPrefabNode>>,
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
        let ready: BTreeSet<_> = world
            .get_resource::<PrefabLibrary>()
            .into_iter()
            .flat_map(PrefabLibrary::iter)
            .filter(|(_, prefab)| prefab.models_ready(world))
            .map(|(path, _)| path.to_owned())
            .collect();
        if !self.pending && self.accepted.as_ref() == Some(&ready) {
            return Ok(None);
        }

        let library = world
            .get_resource::<PrefabLibrary>()
            .cloned()
            .unwrap_or_default();
        let mut prefabs = BTreeMap::new();
        for (path, prefab) in library.iter() {
            if ready.contains(path) {
                prefabs.insert(path.to_owned(), prefab.expanded_nodes(world)?);
            }
        }
        self.pending = true;
        Ok(Some(PrefabSnapshot { prefabs }))
    }

    pub(crate) fn accept(&mut self, snapshot: PrefabSnapshot) {
        self.accepted = Some(snapshot.prefabs.into_keys().collect());
        self.pending = false;
    }
}
