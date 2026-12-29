use phi_engine::input::VibrationStrength;
use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_params::finite_number;
use crate::rpc_request_error::RpcRequestError;

const SET_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--text-scale", "text_scale", |text| {
        Ok(json!(finite_number(text)?))
    }),
    RpcFlag::value("--vibration", "vibration", strength),
];

/// The commands of the settings tools. The command checks the vibration strength, and the game
/// checks the limits of the text scale.
pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags = if command == "settings-set" {
        SET_FLAGS
    } else {
        &[]
    };
    let args = line.read(command, flags)?;
    let method = match (command, args.values().as_slice()) {
        ("settings-state", []) => "settings.state",
        ("settings-set", []) if args.has_fields() => "settings.set",
        ("settings-save", []) => "settings.save",
        ("settings-reset", []) => "settings.reset",
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(json!({}))))
}

fn strength(text: &str) -> Result<Value, RpcRequestError> {
    let strength = finite_number(text)?;
    VibrationStrength::new(strength as f32).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(strength))
}

#[cfg(test)]
mod tests;
