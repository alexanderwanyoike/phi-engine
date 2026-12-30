use serde::Deserialize;
use serde_json::Value;

use crate::RpcErrorObject;

/// The params as `T`. An error names the field, such as `rig.parts[0].mass`, as a scene load does.
pub(crate) fn typed_params<T: for<'de> Deserialize<'de>>(
    params: Value,
) -> Result<T, RpcErrorObject> {
    serde_path_to_error::deserialize(params).map_err(|error| {
        RpcErrorObject::invalid_params(phi_json::error_at(error.path(), error.inner()))
    })
}
