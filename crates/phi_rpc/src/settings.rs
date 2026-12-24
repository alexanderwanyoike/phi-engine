use phi_core::World;
use phi_input::{Vibration, VibrationStrength};
use phi_render::{DisplayChange, DisplayControl};
use phi_storage::SettingsActions;
use phi_ui::UiViewport;
use serde::Deserialize;
use serde_json::Value;

use crate::current_storage::current_storage;
use crate::display_answer::DisplayAnswer;
use crate::settings_answer::SettingsAnswer;
use crate::RpcErrorObject;

#[derive(Deserialize)]
struct SetParams {
    text_scale: Option<f32>,
    vibration: Option<f32>,
}

pub(crate) fn state(world: &mut World) -> Result<Value, RpcErrorObject> {
    let actions = actions(world)?;
    answer(world, actions)
}

pub(crate) fn set(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let SetParams {
        text_scale,
        vibration,
    } = serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    let actions = actions(world)?;
    if text_scale.is_none() && vibration.is_none() {
        return Err(RpcErrorObject::invalid_params(
            "settings.set (in MCP settings_set) needs text_scale or vibration, such as \
             { \"vibration\": 0.5 }",
        ));
    }
    // Both values are checked before a change, so that a wrong value changes nothing.
    let strength = vibration
        .map(VibrationStrength::new)
        .transpose()
        .map_err(RpcErrorObject::invalid_params)?;
    if let Some(scale) = text_scale {
        world
            .resource_or_default::<UiViewport>()
            .set_text_scale(scale)
            .map_err(RpcErrorObject::invalid_params)?;
    }
    if let Some(strength) = strength {
        world
            .resource_or_default::<Vibration>()
            .set_strength(strength);
    }
    answer(world, actions)
}

pub(crate) fn save(world: &mut World) -> Result<Value, RpcErrorObject> {
    let actions = actions(world)?;
    (actions.save)(world).map_err(RpcErrorObject::server_error)?;
    answer(world, actions)
}

pub(crate) fn reset(world: &mut World) -> Result<Value, RpcErrorObject> {
    let actions = actions(world)?;
    (actions.reset)(world);
    let answer = settings_answer(world, actions);
    let display = world.get_resource::<DisplayControl>();
    to_value(SettingsAnswer {
        display: display
            .filter(|display| is_waiting(display))
            .map(DisplayAnswer::from),
        ..answer
    })
}

fn actions(world: &World) -> Result<SettingsActions, RpcErrorObject> {
    world
        .get_resource::<SettingsActions>()
        .copied()
        .ok_or_else(|| {
            RpcErrorObject::server_error(
                "the tools cannot use the settings, because this app has no SettingsActions",
            )
        })
}

fn is_waiting(display: &DisplayControl) -> bool {
    matches!(display.change(), DisplayChange::Waiting { .. })
}

fn answer(world: &mut World, actions: SettingsActions) -> Result<Value, RpcErrorObject> {
    to_value(settings_answer(world, actions))
}

fn settings_answer(world: &mut World, actions: SettingsActions) -> SettingsAnswer<'static> {
    SettingsAnswer {
        settings: (actions.read)(world),
        save_state: current_storage(world).settings_state(),
        display: None,
    }
}

fn to_value(answer: SettingsAnswer) -> Result<Value, RpcErrorObject> {
    serde_json::to_value(answer).map_err(RpcErrorObject::server_error)
}
