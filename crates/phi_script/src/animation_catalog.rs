use std::collections::BTreeMap;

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
    targets: Vec<String>,
    clips: Vec<WireClip>,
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
        let ready_models: Vec<_> = models
            .iter()
            .filter_map(|(handle, version, model)| {
                let path = server.path(handle)?;
                (server.ready_version(path) == Some(version)).then_some((path, version, model))
            })
            .collect();
        let ready_clips: BTreeMap<_, _> = clips
            .iter()
            .filter_map(|(handle, version, clip)| {
                let path = server.path(handle)?;
                (server.ready_version(path) == Some(version)).then_some((path, (version, clip)))
            })
            .collect();
        let versions = ready_models
            .iter()
            .map(|(path, version, _)| (path.to_string(), *version))
            .chain(
                ready_clips
                    .iter()
                    .map(|(path, (version, _))| (path.to_string(), *version)),
            )
            .collect();
        let changed = self.pending || versions != self.accepted;
        self.pending |= changed;
        let models = changed.then(|| {
            ready_models
                .into_iter()
                .map(|(path, _, model)| {
                    let targets = model
                        .nodes()
                        .iter()
                        .map(|node| node.bone_path.to_string())
                        .collect();
                    let clips = model
                        .clips
                        .iter()
                        .filter_map(|(name, label)| {
                            let (_, clip) = ready_clips.get(label)?;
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
                    (path.to_string(), WireAnimationModel { targets, clips })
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
