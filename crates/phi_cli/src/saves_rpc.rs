use std::num::NonZeroU32;

use phi_engine::storage::SaveName;
use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_request_error::RpcRequestError;

const SLOT: RpcFlag = RpcFlag::value("--slot", "slot", name);
const VERSION: RpcFlag = RpcFlag::value("--version", "version", version);
const DATA: RpcFlag = RpcFlag::value("--data", "data", data);

/// The commands of the save tools, with the checks of the names and the JSON before a connection.
pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags: &[RpcFlag] = match command {
        "saves-read" | "saves-delete" => &[SLOT],
        "saves-write" => &[SLOT, VERSION, DATA],
        _ => &[],
    };
    let args = line.read(command, flags)?;
    let (method, fields) = match (command, args.values().as_slice()) {
        ("saves-list", []) => ("saves.list", json!({})),
        ("saves-read", [file]) => ("saves.read", json!({ "file": name(file)? })),
        ("saves-write", [file]) if args.field(VERSION).is_some() && args.field(DATA).is_some() => {
            ("saves.write", json!({ "file": name(file)? }))
        }
        ("saves-delete", [file]) => ("saves.delete", json!({ "file": name(file)? })),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(fields)))
}

fn name(name: &str) -> Result<Value, RpcRequestError> {
    let name: SaveName = name.parse()?;
    Ok(json!(name.as_str()))
}

fn version(version: &str) -> Result<Value, RpcRequestError> {
    let version: NonZeroU32 = version
        .parse()
        .map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(version))
}

fn data(json: &str) -> Result<Value, RpcRequestError> {
    phi_json::parse(json.as_bytes()).map_err(RpcRequestError::ArgumentJson)
}
