use std::collections::{BTreeMap, BTreeSet};

use crate::{AnimatorFile, ClipMarkers, ModelPath, ProjectPath};

/// The markers of one animator, on the model root next to its `Animator`. They stay out of
/// `Animator` because each play clones the whole `Animator`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimatorMarkers {
    /// The key is the clip file and the clip name. The placed model is a clip file too.
    clips: BTreeMap<(ModelPath, String), ClipMarkers>,
    /// The names of `clips`, kept with each change, because the script wire compares them in
    /// each phase.
    names: Vec<String>,
    source: Option<MarkerSource>,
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
            names: marker_names(&clips),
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

    /// The names of all markers of all clips, sorted, each one time.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn source(&self) -> Option<&MarkerSource> {
        self.source.as_ref()
    }

    /// Replaces the markers of one clip. No markers removes the clip.
    pub(crate) fn set_clip(&mut self, file: ModelPath, clip: String, markers: ClipMarkers) {
        if markers.is_empty() {
            self.clips.remove(&(file, clip));
        } else {
            self.clips.insert((file, clip), markers);
        }
        self.names = marker_names(&self.clips);
    }

    /// Gives `true` the first time for each clip.
    pub fn warn_missing(&mut self, file: &ModelPath, clip: &str) -> bool {
        self.warned_missing.insert((file.clone(), clip.to_owned()))
    }
}

fn marker_names(clips: &BTreeMap<(ModelPath, String), ClipMarkers>) -> Vec<String> {
    let names: BTreeSet<&str> = clips
        .values()
        .flat_map(|markers| markers.iter().map(|marker| &*marker.name))
        .collect();
    names.into_iter().map(str::to_owned).collect()
}
