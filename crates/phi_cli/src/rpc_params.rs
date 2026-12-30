use serde_json::{json, Value};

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

/// The JSON of [`finite_number`].
pub(crate) fn json_number(text: &str) -> Result<Value, RpcRequestError> {
    Ok(json!(finite_number(text)?))
}

pub(crate) fn on_off(text: &str) -> Result<bool, RpcRequestError> {
    match text {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(RpcRequestError::InvalidArguments),
    }
}

/// A flag of a JSON boolean field takes the words of JSON.
pub(crate) fn true_false(text: &str) -> Result<Value, RpcRequestError> {
    match text {
        "true" => Ok(json!(true)),
        "false" => Ok(json!(false)),
        _ => Err(RpcRequestError::InvalidArguments),
    }
}

pub(crate) fn json_object(text: &str) -> Result<Value, RpcRequestError> {
    let object: Value = phi_json::parse(text.as_bytes()).map_err(RpcRequestError::ArgumentJson)?;
    if !object.is_object() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(object)
}

/// `Spine01,Neck` gives two names. An empty name is a typing error.
pub(crate) fn comma_names(text: &str) -> Result<Value, RpcRequestError> {
    let names: Vec<&str> = text.split(',').collect();
    if names.iter().any(|name| name.is_empty()) {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(names))
}
