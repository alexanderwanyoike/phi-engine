use std::collections::{BTreeMap, BTreeSet};

use phi_asset::Handle;

use crate::{AnimationClip, AnimatorFile, ClipMarkers, ModelPath, ProjectPath};

/// The markers of one animator, on the model root next to its `Animator`. They stay out of
/// `Animator` because each play clones the whole `Animator`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimatorMarkers {
    /// The key is the clip file and the clip name. The placed model is a clip file too.
    clips: BTreeMap<(ModelPath, String), ClipMarkers>,
    source: Option<MarkerSource>,
    /// The clip versions that the marker pass gave the "after the end" warning for.
    warned_after_end: BTreeSet<(Handle<AnimationClip>, u32)>,
    /// The clips that the marker pass gave the "not in the file" warning for.
    warned_missing: BTreeSet<(ModelPath, String)>,
}

/// The file and the JSON path of the placement that gave the markers, for agents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkerSource {
    pub file: MarkerFile,
    pub node: String,
}

/// The file of a placement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkerFile {
    /// The current scene, which `SceneSourcePath` names. The scene loader does not know it.
    Scene,
    /// A prefab, by its project path.
    Prefab(ProjectPath),
}

impl AnimatorMarkers {
    /// Gives the live form of a checked file. `model` is the placed model.
    pub(crate) fn from_file(
        file: Option<&AnimatorFile>,
        model: &ModelPath,
        source: Option<MarkerSource>,
    ) -> Self {
        let mut clips = BTreeMap::new();
        if let Some(file) = file {
            let files = std::iter::once((model, &file.markers)).chain(&file.clip_files);
            for (path, markers) in files {
                for (clip, times) in markers {
                    let markers = ClipMarkers::from_times(times);
                    if !markers.is_empty() {
                        clips.insert((path.clone(), clip.clone()), markers);
                    }
                }
            }
        }
        Self {
            clips,
            source,
            ..Self::default()
        }
    }

    /// Gives the file form, or `None` if no clip has markers. `model` is the placed model.
    pub fn to_file(&self, model: &ModelPath) -> Option<AnimatorFile> {
        let mut file = AnimatorFile::default();
        for ((path, clip), markers) in &self.clips {
            let clips = if path == model {
                &mut file.markers
            } else {
                file.clip_files.entry(path.clone()).or_default()
            };
            clips.insert(clip.clone(), markers.to_times());
        }
        (!self.clips.is_empty()).then_some(file)
    }

    pub fn clip(&self, file: &ModelPath, clip: &str) -> Option<&ClipMarkers> {
        self.clips.get(&(file.clone(), clip.to_owned()))
    }

    pub fn source(&self) -> Option<&MarkerSource> {
        self.source.as_ref()
    }

    /// Gives `true` the first time for each clip version.
    pub fn warn_after_end(&mut self, clip: Handle<AnimationClip>, version: u32) -> bool {
        self.warned_after_end.insert((clip, version))
    }

    /// Gives `true` the first time for each clip.
    pub fn warn_missing(&mut self, file: &ModelPath, clip: &str) -> bool {
        self.warned_missing.insert((file.clone(), clip.to_owned()))
    }
}
