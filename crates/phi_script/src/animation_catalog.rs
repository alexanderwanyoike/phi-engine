use std::collections::{BTreeMap, BTreeSet};

use phi_asset::AssetServer;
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
    accepted: BTreeMap<String, u32>,
    pending: bool,
}

pub(crate) struct AnimationCatalogSnapshot {
    versions: BTreeMap<String, u32>,
    pub models: Option<WireAnimationModels>,
}

impl AnimationCatalog {
    pub fn prepare(&mut self, world: &World) -> AnimationCatalogSnapshot {
        let Some(server) = world.get_resource::<AssetServer>() else {
            let versions = BTreeMap::new();
            let models = (self.pending || versions != self.accepted).then(BTreeMap::new);
            self.pending |= models.is_some();
            return AnimationCatalogSnapshot { versions, models };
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
        let changed = self.pending || versions != self.accepted;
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
        AnimationCatalogSnapshot { versions, models }
    }

    pub fn accept(&mut self, snapshot: AnimationCatalogSnapshot) {
        self.accepted = snapshot.versions;
        self.pending = false;
    }
}
