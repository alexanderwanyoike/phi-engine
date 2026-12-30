use std::collections::BTreeMap;
use std::path::PathBuf;

use phi_scene::{
    parse_scene_json, ModelInstanceNode, PrefabDocument, SceneDocument, SceneLoadError,
};

use crate::project::{parse_prefab, ProjectError};

/// The parsed scene and prefab files of a project, for the names of their model placements.
pub(crate) struct PlacementFiles {
    scenes: Vec<(String, SceneDocument)>,
    prefabs: Vec<(String, PrefabDocument)>,
}

impl PlacementFiles {
    /// Parses the scene and prefab files, each a path and its text.
    /// # Errors
    /// Gives the file and the JSON path of a scene or prefab file that does not parse.
    pub(crate) fn read(
        scenes: &BTreeMap<String, String>,
        prefabs: &BTreeMap<String, String>,
    ) -> Result<Self, ProjectError> {
        let mut scene_files = Vec::with_capacity(scenes.len());
        for (path, text) in scenes {
            let scene: SceneDocument =
                parse_scene_json(text.as_bytes()).map_err(|source| SceneLoadError::Json {
                    path: PathBuf::from(path),
                    source,
                })?;
            scene_files.push((path.clone(), scene));
        }
        let mut prefab_files = Vec::with_capacity(prefabs.len());
        for (path, text) in prefabs {
            prefab_files.push((path.clone(), parse_prefab(path, text)?));
        }
        Ok(Self {
            scenes: scene_files,
            prefabs: prefab_files,
        })
    }

    /// Each model placement with the path of its file. One path order for both kinds keeps the
    /// warnings the same on each run.
    pub(crate) fn placements(&self) -> Vec<(&str, &ModelInstanceNode)> {
        let mut files: BTreeMap<&str, Vec<&ModelInstanceNode>> = BTreeMap::new();
        for (path, scene) in &self.scenes {
            files.insert(path, scene.model_instances());
        }
        for (path, prefab) in &self.prefabs {
            files.insert(path, prefab.model_instances());
        }
        files
            .into_iter()
            .flat_map(|(file, nodes)| nodes.into_iter().map(move |node| (file, node)))
            .collect()
    }
}
