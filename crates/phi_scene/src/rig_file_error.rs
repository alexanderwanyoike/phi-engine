use phi_core::{Entity, World};

use crate::{MarkerFile, PhysicsRig};

/// The last error of a reload of the file of a live rig. A good save of the file removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RigFileError(pub String);

/// Puts `error` on each live rig of `file`, or with `None` removes their error.
pub fn set_rig_file_error(world: &mut World, file: &MarkerFile, error: Option<&str>) {
    let models: Vec<Entity> = world
        .query::<PhysicsRig>()
        .into_iter()
        .filter(|(_, rig)| {
            rig.source
                .as_ref()
                .is_some_and(|source| source.file == *file)
        })
        .map(|(model, _)| model)
        .collect();
    for model in models {
        if let Some(error) = error {
            world.insert_component(model, RigFileError(error.to_owned()));
        } else {
            world.remove_component::<RigFileError>(model);
        }
    }
}
