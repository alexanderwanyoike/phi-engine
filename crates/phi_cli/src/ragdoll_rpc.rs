use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_params::{entity_id, json_number, json_object};
use crate::rpc_request_error::RpcRequestError;

const START_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--strength", "strength", json_number),
    RpcFlag::value("--from", "from", bone),
];

const STOP_FLAGS: &[RpcFlag] = &[RpcFlag::value("--blend", "blend", json_number)];

pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags = match command {
        "start-ragdoll" => START_FLAGS,
        "stop-ragdoll" => STOP_FLAGS,
        _ => &[],
    };
    let args = line.read(command, flags)?;
    let (method, fields) = match (command, args.values().as_slice()) {
        ("ragdoll", [id]) => ("ragdoll.state", json!({ "id": entity_id(id)? })),
        ("start-ragdoll", [id]) => ("ragdoll.start", json!({ "id": entity_id(id)? })),
        ("stop-ragdoll", [id]) => ("ragdoll.stop", json!({ "id": entity_id(id)? })),
        ("set-rig", [id, rig]) => (
            "ragdoll.set_rig",
            json!({ "id": entity_id(id)?, "rig": json_object(rig)? }),
        ),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(fields)))
}

fn bone(name: &str) -> Result<Value, RpcRequestError> {
    if name.is_empty() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(name))
}

#[cfg(test)]
mod tests;
