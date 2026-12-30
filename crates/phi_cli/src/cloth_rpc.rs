use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_params::{entity_id, json_object};
use crate::rpc_request_error::RpcRequestError;

const SET_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--set", "set", json_object),
    RpcFlag::value("--enabled", "enabled", true_false),
    RpcFlag::switch("--reset", "reset", true),
];

pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags = match command {
        "set-cloth" => SET_FLAGS,
        _ => &[],
    };
    let args = line.read(command, flags)?;
    let (method, fields) = match (command, args.values().as_slice()) {
        ("cloth", [id]) => ("cloth.state", json!({ "id": entity_id(id)? })),
        ("set-cloth", [id, cloth]) if !cloth.is_empty() => {
            ("cloth.set", json!({ "id": entity_id(id)?, "cloth": cloth }))
        }
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(fields)))
}

/// `--enabled` takes the words of the `enabled` field of the call.
fn true_false(text: &str) -> Result<Value, RpcRequestError> {
    match text {
        "true" => Ok(json!(true)),
        "false" => Ok(json!(false)),
        _ => Err(RpcRequestError::InvalidArguments),
    }
}

#[cfg(test)]
mod tests;
