use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use phi_asset::ProjectPath;
use phi_core::World;
use phi_scene::{
    check_prefab_file, parse_scene_json, reload_prefab_rigs, reload_scene_rigs, set_rig_file_error,
    MarkerFile, SceneSourcePath,
};

use crate::project::parse_prefab;

/// Gives the live rigs and the prefab library the `physics_rig` fields of a saved prefab or of
/// the saved current scene. The other fields of the file do not reload. A bad file keeps the last
/// good rigs and logs the file, the JSON path of the field and the message.
pub(crate) fn reload_saved_rigs(world: &mut World, project_dir: &Path, saved: &ProjectPath) {
    let path = saved.as_str();
    let file = if check_prefab_file(saved).is_ok() {
        MarkerFile::Prefab(saved.clone())
    } else if world
        .get_resource::<SceneSourcePath>()
        .is_some_and(|scene| scene.0 == path)
    {
        MarkerFile::Scene
    } else {
        return;
    };
    let text = match fs::read_to_string(project_dir.join(path)) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(error) => Err(format!("{path}: {error}")),
    };
    let result = text.and_then(|text| reload(world, &file, path, &text));
    if let Err(error) = &result {
        tracing::error!("{error}");
    }
    set_rig_file_error(world, &file, result.err().as_deref());
}

fn reload(world: &mut World, file: &MarkerFile, path: &str, text: &str) -> Result<(), String> {
    match file {
        MarkerFile::Prefab(saved) => {
            let prefab = parse_prefab(path, text).map_err(|error| error.to_string())?;
            reload_prefab_rigs(world, saved, &prefab)
                .map_err(|error| format!("prefab {path}: {error}"))?;
        }
        MarkerFile::Scene => {
            let scene =
                parse_scene_json(text.as_bytes()).map_err(|error| format!("{path}: {error}"))?;
            reload_scene_rigs(world, &scene).map_err(|error| format!("{path}: {error}"))?;
        }
    }
    Ok(())
}
