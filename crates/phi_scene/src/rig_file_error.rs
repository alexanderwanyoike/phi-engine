use std::collections::BTreeMap;

use phi_core::World;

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
