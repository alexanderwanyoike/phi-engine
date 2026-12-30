use std::collections::{BTreeMap, BTreeSet};

use crate::asset_revisions::AssetRevisions;
use phi_asset::{AssetPath, AssetServer, LoadState};
use phi_core::World;
use phi_scene::PrefabLibrary;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", content = "error", rename_all = "snake_case")]
enum State {
    Loading,
    Ready,
    Failed(String),
}

impl From<&LoadState> for State {
    fn from(state: &LoadState) -> Self {
        match state {
            LoadState::Loading => Self::Loading,
            LoadState::Ready => Self::Ready,
            LoadState::Failed(error) => Self::Failed(error.to_string()),
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct WireAssetState {
    path: String,
    #[serde(flatten)]
    state: State,
}

#[derive(Default)]
pub(crate) struct AssetStates {
    #[cfg(test)]
    scans: usize,
    revisions: Option<AssetRevisions>,
    accepted: BTreeMap<String, State>,
    pending: BTreeSet<String>,
}

pub(crate) struct AssetSnapshot {
    revisions: AssetRevisions,
    current: Option<BTreeMap<String, State>>,
    pub changes: Vec<WireAssetState>,
}

impl AssetStates {
    pub fn snapshot(&mut self, world: &World) -> AssetSnapshot {
        let revisions = AssetRevisions::read(world);
        if self.pending.is_empty() && self.revisions == Some(revisions) {
            return AssetSnapshot {
                revisions,
                current: None,
                changes: Vec::new(),
            };
        }
        let server = world.get_resource::<AssetServer>();
        #[cfg(test)]
        {
            self.scans += 1;
        }
        let mut current = BTreeMap::new();
        if let Some(server) = server {
            current.extend(server.list().into_iter().map(|asset| {
                let state = server.linked_state(&asset.path).unwrap_or(asset.state);
                (asset.path.to_string(), State::from(&state))
            }));
        }
        let prefab_assets: BTreeMap<_, _> = {
            world
                .get_resource::<PrefabLibrary>()
                .map_or_else(BTreeMap::new, |library| {
                    library
                        .iter()
                        .map(|(path, prefab)| (path.to_owned(), prefab.asset_paths()))
                        .collect()
                })
        };
        current.extend(
            prefab_assets
                .iter()
                .map(|(path, assets)| (path.clone(), prefab_state(server, assets))),
        );
        let changes: Vec<_> = current
            .iter()
            .filter(|(path, state)| {
                self.pending.contains(*path) || self.accepted.get(*path) != Some(*state)
            })
            .map(|(path, state)| WireAssetState {
                path: path.clone(),
                state: state.clone(),
            })
            .collect();
        // A failed step can have seen these states, even if a later load restores the accepted state.
        self.pending
            .extend(changes.iter().map(|change| change.path.clone()));
        AssetSnapshot {
            revisions,
            current: Some(current),
            changes,
        }
    }

    pub fn accept(&mut self, snapshot: AssetSnapshot) {
        if let Some(current) = snapshot.current {
            self.accepted = current;
            self.revisions = Some(snapshot.revisions);
        }
        self.pending.clear();
    }
}

fn prefab_state(server: Option<&AssetServer>, paths: &BTreeSet<AssetPath>) -> State {
    let mut state = State::Ready;
    for path in paths {
        match server.and_then(|server| server.linked_state(path)) {
            Some(LoadState::Ready) => {}
            Some(LoadState::Failed(error)) => return State::Failed(error.to_string()),
            Some(LoadState::Loading) | None => state = State::Loading,
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;
    use phi_asset::{
        AssetDependencies, AssetError, AssetLoader, DependencyBytes, LoadContext, MemoryReader,
    };

    struct Loader;
    impl AssetLoader for Loader {
        fn extensions(&self) -> &'static [&'static str] {
            &["png"]
        }

        fn load(
            &self,
            bytes: &[u8],
            _: &DependencyBytes,
            context: &mut LoadContext,
        ) -> Result<(), AssetError> {
            context.set_asset(bytes.to_vec());
            Ok(())
        }
    }

    /// A material file links the image whose path is its text.
    struct LinkLoader;
    impl AssetLoader for LinkLoader {
        fn extensions(&self) -> &'static [&'static str] {
            &["mat"]
        }

        fn discover_dependencies(
            &self,
            bytes: &[u8],
            _: &AssetPath,
        ) -> Result<AssetDependencies, AssetError> {
            let link = AssetPath::new(std::str::from_utf8(bytes).unwrap()).unwrap();
            Ok(AssetDependencies {
                bytes: Vec::new(),
                links: vec![link],
            })
        }

        fn load(
            &self,
            bytes: &[u8],
            _: &DependencyBytes,
            context: &mut LoadContext,
        ) -> Result<(), AssetError> {
            context.set_asset(bytes.to_vec());
            Ok(())
        }
    }

    fn state_of(snapshot: &AssetSnapshot, path: &AssetPath) -> State {
        let path = path.to_string();
        let change = snapshot.changes.iter().find(|change| change.path == path);
        change.expect("the state changed").state.clone()
    }

    #[test]
    fn a_file_fails_with_the_error_of_a_linked_image_until_a_good_save() {
        let material = AssetPath::new("assets/materials/glow.mat").unwrap();
        let image = AssetPath::new("assets/images/glow.png").unwrap();
        let reader = MemoryReader::default();
        reader
            .insert(&material.to_string(), image.to_string().into_bytes())
            .unwrap();
        let mut server = AssetServer::new(reader.clone());
        server.add_loader(Loader);
        server.add_loader(LinkLoader);
        server.hold([material.clone()]);
        server.poll();
        server.poll();
        let missing = State::Failed(format!("{image}: the file is not in the project"));
        assert_eq!(
            prefab_state(Some(&server), &BTreeSet::from([material.clone()])),
            missing
        );
        let mut world = World::new();
        world.insert_resource(server);
        let mut states = AssetStates::default();
        let snapshot = states.snapshot(&world);
        assert_eq!(state_of(&snapshot, &material), missing);
        states.accept(snapshot);

        reader.insert(&image.to_string(), vec![42]).unwrap();
        let server = world.get_resource_mut::<AssetServer>().unwrap();
        server.reload(image.file());
        server.poll();
        assert_eq!(state_of(&states.snapshot(&world), &material), State::Ready);
    }

    #[test]
    fn a_reverted_state_from_an_unaccepted_step_is_sent_again() {
        let path = AssetPath::new("assets/images/ready.png").unwrap();
        let reader = MemoryReader::default();
        reader.insert(&path.to_string(), vec![42]).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(Loader);
        server.hold([path.clone()]);
        server.poll();
        let mut world = World::new();
        world.insert_resource(server);
        let mut states = AssetStates::default();
        let snapshot = states.snapshot(&world);
        assert_eq!(snapshot.changes[0].state, State::Ready);
        states.accept(snapshot);

        world
            .get_resource_mut::<AssetServer>()
            .unwrap()
            .reload(path.file());
        let failed_step = states.snapshot(&world);
        assert_eq!(failed_step.changes[0].state, State::Loading);
        world.get_resource_mut::<AssetServer>().unwrap().poll();
        let retry = states.snapshot(&world);
        assert_eq!(retry.changes.len(), 1);
        assert_eq!(retry.changes[0].state, State::Ready);
        states.accept(retry);
        assert!(states.snapshot(&world).changes.is_empty());
    }

    #[test]
    fn prefab_readiness_requires_all_assets_and_reports_failure() {
        let ready = AssetPath::new("assets/images/ready.png").unwrap();
        let missing = AssetPath::new("assets/images/missing.png").unwrap();
        let reader = MemoryReader::default();
        reader.insert(&ready.to_string(), vec![42]).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(Loader);
        let assets = BTreeSet::from([ready.clone(), missing.clone()]);
        assert_eq!(prefab_state(Some(&server), &assets), State::Loading);
        server.hold([ready.clone()]);
        server.poll();
        assert_eq!(
            prefab_state(Some(&server), &BTreeSet::from([ready])),
            State::Ready
        );
        assert_eq!(prefab_state(Some(&server), &assets), State::Loading);
        server.hold([missing]);
        server.poll();
        assert!(matches!(
            prefab_state(Some(&server), &assets),
            State::Failed(_)
        ));
    }

    #[test]
    fn accepted_snapshots_need_no_scan_until_a_resource_changes() {
        let mut world = World::new();
        world.insert_resource(AssetServer::default());
        let mut states = AssetStates::default();
        let first = states.snapshot(&world);
        states.accept(first);
        for _ in 0..3 {
            let same = states.snapshot(&world);
            assert!(same.changes.is_empty());
            states.accept(same);
        }
        assert_eq!(states.scans, 1);
        world.insert_resource(AssetServer::default());
        let next = states.snapshot(&world);
        states.accept(next);
        assert_eq!(states.scans, 2);
        let path = "prefabs/room.pfb";
        let prefab =
            serde_json::from_str(include_str!("../tests/fixtures/prefab_spawn/room.pfb")).unwrap();
        world.insert_resource(PrefabLibrary::new([(path.to_owned(), prefab)].into()).unwrap());
        let snapshot = states.snapshot(&world);
        assert_eq!(snapshot.changes[0].path, path);
        assert_eq!(snapshot.changes[0].state, State::Ready);
        let retry = states.snapshot(&world);
        assert_eq!(retry.changes[0].path, path);
        states.accept(retry);
        assert!(states.snapshot(&world).changes.is_empty());
    }
}
