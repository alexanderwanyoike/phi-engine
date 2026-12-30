use std::collections::BTreeMap;

use phi_core::World;

use crate::{MarkerSourceState, PhysicsRig};

/// The last error of a reload of each scene or prefab file, by project path, until a good save of
/// the file. A file holds it and not each rig, so a rig that spawns after the error has it too.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RigFileErrors(BTreeMap<String, String>);

impl RigFileErrors {
    pub fn get(&self, path: &str) -> Option<&str> {
        self.0.get(path).map(String::as_str)
    }
}

/// Keeps `error` as the last reload error of the file `path`, or with `None` removes it.
pub fn set_rig_file_error(world: &mut World, path: &str, error: Option<&str>) {
    let errors = &mut world.resource_or_default::<RigFileErrors>().0;
    match error {
        Some(error) => {
            errors.insert(path.to_owned(), error.to_owned());
        }
        None => {
            errors.remove(path);
        }
    }
}

/// The file and the JSON path of the placement of `rig`, and the last reload error of that file.
/// Both are `None` for a model that no file placed.
pub fn rig_source_state(
    world: &World,
    rig: &PhysicsRig,
) -> (Option<MarkerSourceState>, Option<String>) {
    let source = rig
        .source
        .as_ref()
        .map(|source| MarkerSourceState::of(world, source));
    let file_error = source
        .as_ref()
        .and_then(|source| source.file.as_deref())
        .and_then(|file| world.get_resource::<RigFileErrors>()?.get(file))
        .map(str::to_owned);
    (source, file_error)
}
