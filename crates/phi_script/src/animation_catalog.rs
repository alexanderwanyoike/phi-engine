use std::collections::{BTreeMap, BTreeSet};

use phi_asset::{AssetRevision, AssetServer};
use phi_core::World;
use phi_scene::{AnimationClip, Model};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct WireClip {
    name: String,
    label: String,
    length: f32,
    tracks: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct WireAnimationModel {
    clips: Vec<WireClip>,
    /// A layer names its bones with these node names. Each name selects its first node.
    bones: Vec<String>,
}

pub(crate) type WireAnimationModels = BTreeMap<String, WireAnimationModel>;

#[derive(Default)]
pub(crate) struct AnimationCatalog {
    revision: Option<AssetRevision>,
    accepted: BTreeMap<String, u32>,
    pending: bool,
}

pub(crate) struct AnimationCatalogSnapshot {
    revision: Option<AssetRevision>,
    versions: Option<BTreeMap<String, u32>>,
    pub models: Option<WireAnimationModels>,
}

impl AnimationCatalog {
    pub fn prepare(&mut self, world: &World) -> AnimationCatalogSnapshot {
        let server = world.get_resource::<AssetServer>();
        let revision = server.map(AssetServer::revision);
        if !self.pending && self.revision == revision {
            return AnimationCatalogSnapshot {
                revision,
                versions: None,
                models: None,
            };
        }
        let Some(server) = server else {
            let versions = BTreeMap::new();
            let models = (self.pending || versions != self.accepted).then(BTreeMap::new);
            self.pending |= models.is_some();
            return AnimationCatalogSnapshot {
                revision,
                versions: Some(versions),
                models,
            };
        };
        let models = server.assets::<Model>();
        let clips = server.assets::<AnimationClip>();
        let available_models: Vec<_> = models
            .iter()
            .filter_map(|(handle, version, model)| {
                let path = server.path(handle)?;
                Some((path, version, model))
            })
            .collect();
        let available_clips: BTreeMap<_, _> = clips
            .iter()
            .filter_map(|(handle, version, clip)| {
                let path = server.path(handle)?;
                Some((path, (version, clip)))
            })
            .collect();
        let versions = available_models
            .iter()
            .map(|(path, version, _)| (path.to_string(), *version))
            .chain(
                available_clips
                    .iter()
                    .map(|(path, (version, _))| (path.to_string(), *version)),
            )
            .collect();
        let replaced = self
            .revision
            .is_some_and(|old| !old.same_server(server.revision()));
        let changed =
            self.pending || versions != self.accepted || (replaced && !self.accepted.is_empty());
        self.pending |= changed;
        let models = changed.then(|| {
            available_models
                .into_iter()
                .map(|(path, _, model)| {
                    let clips = model
                        .clips
                        .iter()
                        .filter_map(|(name, label)| {
                            let (_, clip) = available_clips.get(label)?;
                            Some(WireClip {
                                name: name.clone(),
                                label: label.to_string(),
                                length: clip.length,
                                tracks: clip
                                    .tracks
                                    .iter()
                                    .map(|(id, track)| (id.to_string(), track.path.clone()))
                                    .collect(),
                            })
                        })
                        .collect();
                    let mut seen = BTreeSet::new();
                    let bones = model
                        .nodes()
                        .iter()
                        .filter(|node| !node.name.is_empty() && seen.insert(node.name.as_str()))
                        .map(|node| node.name.clone())
                        .collect();
                    (path.to_string(), WireAnimationModel { clips, bones })
                })
                .collect()
        });
        AnimationCatalogSnapshot {
            revision,
            versions: Some(versions),
            models,
        }
    }

    pub fn accept(&mut self, snapshot: AnimationCatalogSnapshot) {
        if let Some(versions) = snapshot.versions {
            self.revision = snapshot.revision;
            self.accepted = versions;
            self.pending = false;
        }
    }
}
