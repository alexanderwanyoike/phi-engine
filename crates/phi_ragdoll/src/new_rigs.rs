use phi_core::{Entity, World};
use phi_scene::NewRig;

use crate::hanging_parts::mark_hanging_parts;
use crate::rest_pairs::except_rest_pairs;

/// Gives each new rig its rest pairs and its hanging parts once, from the rest pose of the model,
/// before the first physics step of the rig.
pub(crate) fn prepare_new_rigs(world: &mut World) {
    let models: Vec<Entity> = world
        .query::<NewRig>()
        .into_iter()
        .map(|(model, _)| model)
        .collect();
    for model in models {
        world.remove_component::<NewRig>(model);
        except_rest_pairs(world, model);
        mark_hanging_parts(world, model);
    }
}
