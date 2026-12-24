use serde_json::Value;

use crate::rpc_request_error::RpcRequestError;

pub(crate) fn entity_id(id: &str) -> Result<u64, RpcRequestError> {
    id.parse().map_err(|_| RpcRequestError::InvalidArguments)
}

/// A number of a flag. JSON has no NaN and no infinity.
pub(crate) fn finite_number(text: &str) -> Result<f64, RpcRequestError> {
    text.parse()
        .ok()
        .filter(|number: &f64| number.is_finite())
        .ok_or(RpcRequestError::InvalidArguments)
}

/// Sets `field`, and refuses an option that the command gives twice.
pub(crate) fn set_once(
    params: &mut Value,
    field: &str,
    value: Value,
) -> Result<(), RpcRequestError> {
    if params.get(field).is_some() {
        return Err(RpcRequestError::InvalidArguments);
    }
    params[field] = value;
    Ok(())
}
