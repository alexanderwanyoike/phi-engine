use crate::asset_revisions::AssetRevisions;
use std::collections::BTreeMap;

use phi_asset::{AssetKind, AssetServer, LoadState};
use phi_core::World;
use phi_scene::{ExpandedPrefabNode, PrefabLibrary, SceneError};

use crate::wire_prefab::{WirePrefabNode, WirePrefabs};

#[derive(Default)]
pub(crate) struct PrefabSnapshots {
    #[cfg(test)]
    scans: usize,
    accepted: Option<BTreeMap<String, Vec<u32>>>,
    pending: bool,
    revisions: Option<AssetRevisions>,
}

pub(crate) struct PrefabSnapshot {
    revisions: AssetRevisions,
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
        let revisions = AssetRevisions::read(world);
        if !self.pending && self.revisions == Some(revisions) {
            return Ok(None);
        }
        #[cfg(test)]
        {
            self.scans += 1;
        }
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
        if !self.pending
            && self.revisions.is_some_and(|last| last.library == revisions.library)
            // A replacement server can reuse the model versions of the previous server.
            && versions.values().all(Vec::is_empty)
            && self.accepted.as_ref() == Some(&versions)
        {
            self.revisions = Some(revisions);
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
        Ok(Some(PrefabSnapshot {
            prefabs,
            versions,
            revisions,
        }))
    }

    pub(crate) fn accept(&mut self, snapshot: PrefabSnapshot) {
        self.revisions = Some(snapshot.revisions);
        self.accepted = Some(snapshot.versions);
        self.pending = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_a_library_at_the_same_path_retries_until_accepted() {
        let mut world = World::new();
        let mut snapshots = PrefabSnapshots::default();
        let path = "prefabs/room.pfb";
        for name in ["room", "hall"] {
            let document = include_str!("../tests/fixtures/prefab_spawn/room.pfb")
                .replace("\"room\"", &format!("\"{name}\""));
            let prefab = serde_json::from_str(&document).unwrap();
            world.insert_resource(PrefabLibrary::new([(path.to_owned(), prefab)].into()).unwrap());
            for _ in 0..2 {
                let snapshot = snapshots
                    .prepare(&mut world)
                    .unwrap()
                    .expect("a new library");
                let wire = serde_json::to_value(snapshot.wire()).unwrap();
                assert_eq!(wire[path][0]["name"], name);
            }
            let snapshot = snapshots.prepare(&mut world).unwrap().unwrap();
            snapshots.accept(snapshot);
            assert!(snapshots.prepare(&mut world).unwrap().is_none());
        }
    }
}

#[test]
fn repeated_steps_do_not_scan_assets_after_acceptance() {
    let mut world = World::new();
    world.insert_resource(AssetServer::default());
    let mut catalog = PrefabSnapshots::default();
    let first = catalog.prepare(&mut world).unwrap().unwrap();
    catalog.accept(first);
    let _same = catalog.prepare(&mut world).unwrap();
    assert_eq!(catalog.scans, 1);
    world.insert_resource(AssetServer::default());
    let _replaced = catalog.prepare(&mut world).unwrap();
    assert_eq!(catalog.scans, 2);
}
