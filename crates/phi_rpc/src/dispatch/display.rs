use phi_core::World;
use phi_render::{Confirm, DisplayControl, DisplaySettingsPatch};
use serde_json::Value;

use super::parse_settings_patch;

pub(super) fn set_display(world: &mut World, params: Value) -> Result<Value, String> {
    let patch: DisplaySettingsPatch = parse_settings_patch(params, "display")?;
    let display = world.resource_or_default::<DisplayControl>();
    display
        .apply(&patch.into(), Confirm::NotNeeded)
        .map_err(|error| error.to_string())?;
    serde_json::to_value(display.current().settings).map_err(|error| error.to_string())
}
