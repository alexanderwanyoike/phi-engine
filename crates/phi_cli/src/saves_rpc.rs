use std::num::NonZeroU32;

use phi_engine::storage::SaveName;
use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_params::set_once;
use crate::rpc_request_error::RpcRequestError;

/// The commands of the save tools, with the checks of the names and the JSON before a connection.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let (method, file, options) = match (command, args) {
        ("saves-list", []) => return Ok(("saves.list", json!({}))),
        ("saves-read", [Word::Value(file), options @ ..]) => ("saves.read", file, options),
        ("saves-write", [Word::Value(file), options @ ..]) => ("saves.write", file, options),
        ("saves-delete", [Word::Value(file), options @ ..]) => ("saves.delete", file, options),
        _ => return Err(InvalidArguments),
    };
    let writes = method == "saves.write";
    let mut params = json!({ "file": name(file)? });
    let mut options = Words::new(options);
    while let Some(option) = options.next() {
        let value = options.value().ok_or(InvalidArguments)?;
        let (field, value) = match option {
            Word::Flag("--slot") => ("slot", name(value)?),
            Word::Flag("--version") if writes => ("version", version(value)?),
            Word::Flag("--data") if writes => ("data", data(value)?),
            _ => return Err(InvalidArguments),
        };
        set_once(&mut params, field, value)?;
    }
    if writes && (params.get("version").is_none() || params.get("data").is_none()) {
        return Err(InvalidArguments);
    }
    Ok((method, params))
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
