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
    clips: Vec<WireClip>,
    /// A layer names its bones with these node names. Each name selects its first node.
    bones: Vec<String>,
}

pub(crate) type WireAnimationModels = BTreeMap<String, WireAnimationModel>;

#[derive(Default)]
pub(crate) struct AnimationCatalog {
    #[cfg(test)]
    scans: usize,
    accepted: Option<u64>,
    has_models: bool,
    pending: bool,
}

pub(crate) struct AnimationCatalogSnapshot {
    revision: Option<u64>,
    pub models: Option<WireAnimationModels>,
}

impl AnimationCatalog {
    pub fn prepare(&mut self, world: &World) -> AnimationCatalogSnapshot {
        let server = world.get_resource::<AssetServer>();
        let revision = server.map(AssetServer::revision);
        if !self.pending && self.accepted == revision {
            return AnimationCatalogSnapshot {
                revision,
                models: None,
            };
        }
        #[cfg(test)]
        {
            self.scans += 1;
        }
        let Some(server) = server else {
            self.pending |= self.has_models;
            return AnimationCatalogSnapshot {
                revision,
                models: self.pending.then(BTreeMap::new),
            };
        };
        let models = server.assets::<Model>();
        let clips = server.assets::<AnimationClip>();
        let available_models: Vec<_> = models
            .iter()
            .filter_map(|(handle, _, model)| {
                let path = server.path(handle)?;
                Some((path, model))
            })
            .collect();
        let available_clips: BTreeMap<_, _> = clips
            .iter()
            .filter_map(|(handle, _, clip)| {
                let path = server.path(handle)?;
                Some((path, clip))
            })
            .collect();
        // Equal local model versions can refer to different data after server replacement.
        self.pending |= self.has_models || !available_models.is_empty();
        let models = self.pending.then(|| {
            available_models
                .into_iter()
                .map(|(path, model)| {
                    let clips = model
                        .clips
                        .iter()
                        .filter_map(|(name, label)| {
                            let clip = available_clips.get(label)?;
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
                    let bones = model.bone_names();
                    (path.to_string(), WireAnimationModel { clips, bones })
                })
                .collect()
        });
        AnimationCatalogSnapshot { revision, models }
    }

    pub fn accept(&mut self, snapshot: AnimationCatalogSnapshot) {
        self.accepted = snapshot.revision;
        if let Some(models) = snapshot.models {
            self.has_models = !models.is_empty();
        }
        self.pending = false;
    }
}

#[test]
fn repeated_steps_do_not_scan_assets_after_acceptance() {
    let mut world = World::new();
    world.insert_resource(AssetServer::default());
    let mut catalog = AnimationCatalog::default();
    let first = catalog.prepare(&world);
    catalog.accept(first);
    let _same = catalog.prepare(&world);
    assert_eq!(catalog.scans, 1);
    world.insert_resource(AssetServer::default());
    let _replaced = catalog.prepare(&world);
    assert_eq!(catalog.scans, 2);
}
