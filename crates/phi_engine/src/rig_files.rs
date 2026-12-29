use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use phi_asset::ProjectPath;
use phi_core::World;
use phi_scene::{
    check_prefab_file, parse_scene_json, reload_prefab_rigs, reload_scene_rigs, PrefabLibrary,
    SceneSourcePath,
};

use crate::project::parse_prefab;

/// Gives the live rigs and the prefab library the `physics_rig` fields of a saved prefab or of
/// the saved current scene. The other fields of the file do not reload. A bad file keeps the last
/// good rigs and logs the file, the JSON path of the field and the message.
pub(crate) fn reload_saved_rigs(world: &mut World, project_dir: &Path, saved: &ProjectPath) {
    if let Err(error) = reload(world, project_dir, saved) {
        tracing::error!("{error}");
    }
}

fn reload(world: &mut World, project_dir: &Path, saved: &ProjectPath) -> Result<(), String> {
    let path = saved.as_str();
    let is_prefab = check_prefab_file(saved).is_ok();
    let is_scene = world
        .get_resource::<SceneSourcePath>()
        .is_some_and(|scene| scene.0 == path);
    if !is_prefab && !is_scene {
        return Ok(());
    }
    let text = match fs::read_to_string(project_dir.join(path)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{path}: {error}")),
    };
    if is_prefab {
        let prefab = parse_prefab(path, &text).map_err(|error| error.to_string())?;
        reload_prefab_rigs(world, saved, &prefab)
            .map_err(|error| format!("prefab {path}: {error}"))?;
        let library = world
            .get_resource::<PrefabLibrary>()
            .and_then(|library| library.with_rigs_of(saved, &prefab));
        if let Some(library) = library {
            world.insert_resource(library);
        }
    } else {
        let scene =
            parse_scene_json(text.as_bytes()).map_err(|error| format!("{path}: {error}"))?;
        reload_scene_rigs(world, &scene).map_err(|error| format!("{path}: {error}"))?;
    }
    Ok(())
}
