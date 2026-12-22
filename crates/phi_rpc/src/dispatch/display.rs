use phi_core::World;
use phi_render::DisplayControl;
use serde_json::Value;

use super::parse_settings_patch;
use crate::display_answer::DisplayAnswer;
use crate::set_display_params::SetDisplayParams;

pub(super) fn set_display(world: &mut World, params: Value) -> Result<Value, String> {
    let params: SetDisplayParams = parse_settings_patch(params, "display")?;
    let confirm = params.confirm()?;
    let display = world.resource_or_default::<DisplayControl>();
    display
        .apply(&params.into(), confirm)
        .map_err(|error| error.to_string())?;
    serde_json::to_value(DisplayAnswer::from(&*display)).map_err(|error| error.to_string())
}
