use phi_core::World;
use phi_render::DisplayControl;
use serde::Serialize;
use serde_json::Value;

use super::parse_settings_patch;
use crate::display_answer::DisplayAnswer;
use crate::display_state::DisplayState;
use crate::set_display_params::SetDisplayParams;

pub(super) fn display(world: &mut World) -> Result<Value, String> {
    let display = world.resource_or_default::<DisplayControl>();
    to_value(DisplayState::from(&*display))
}

pub(super) fn set_display(world: &mut World, params: Value) -> Result<Value, String> {
    let params: SetDisplayParams = parse_settings_patch(params, "display")?;
    let confirm = params.confirm()?;
    let display = world.resource_or_default::<DisplayControl>();
    display
        .apply(&params.into(), confirm)
        .map_err(|error| error.to_string())?;
    to_value(DisplayAnswer::from(&*display))
}

pub(super) fn confirm_display(world: &mut World) -> Result<Value, String> {
    let display = world.resource_or_default::<DisplayControl>();
    display.confirm();
    to_value(DisplayAnswer::from(&*display))
}

pub(super) fn revert_display(world: &mut World) -> Result<Value, String> {
    let display = world.resource_or_default::<DisplayControl>();
    display.revert();
    to_value(DisplayAnswer::from(&*display))
}

fn to_value(answer: impl Serialize) -> Result<Value, String> {
    serde_json::to_value(answer).map_err(|error| error.to_string())
}
