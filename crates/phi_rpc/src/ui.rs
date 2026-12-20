use phi_core::World;
use phi_ui::UiFonts;
use serde_json::{json, Value};

use crate::RpcErrorObject;

pub(crate) fn fonts(world: &World) -> Result<Value, RpcErrorObject> {
    let faces = world
        .get_resource::<UiFonts>()
        .map(UiFonts::listed_faces)
        .unwrap_or_default();
    Ok(json!({ "faces": faces }))
}
