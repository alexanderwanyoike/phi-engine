//! The tools that read and change the physics settings of the running game.

use phi_core::World;
use phi_physics::PhysicsSettings;
use serde_json::Value;

use super::{arguments, SETTINGS, SET_SETTINGS};
use crate::RpcErrorObject;

pub(crate) fn settings(world: &World) -> Result<Value, RpcErrorObject> {
    answer(current(world, SETTINGS)?)
}

pub(crate) fn set_settings(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let mut settings = answer(current(world, SET_SETTINGS)?)?;
    let changes = params.as_object().filter(|changes| !changes.is_empty());
    let Some(changes) = changes else {
        return Err(RpcErrorObject::invalid_params(format!(
            "{SET_SETTINGS} needs gravity, gravity_2d, interpolation or debug_view, such as \
             {{ \"debug_view\": true }}."
        )));
    };
    for (field, value) in changes {
        settings[field] = value.clone();
    }
    // The settings read themselves with the checks of phi.toml, before a value of the game changes.
    let settings: PhysicsSettings = arguments(SET_SETTINGS, settings)?;
    let settings_answer = answer(&settings)?;
    world.insert_resource(settings);
    Ok(settings_answer)
}

fn current<'a>(world: &'a World, method: &str) -> Result<&'a PhysicsSettings, RpcErrorObject> {
    world.get_resource::<PhysicsSettings>().ok_or_else(|| {
        RpcErrorObject::server_error(format!("{method} needs physics, but this game has none."))
    })
}

fn answer(settings: &PhysicsSettings) -> Result<Value, RpcErrorObject> {
    serde_json::to_value(settings).map_err(RpcErrorObject::server_error)
}
