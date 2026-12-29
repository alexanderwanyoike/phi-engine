use phi_rpc::VibrateParams;
use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_params::finite_number;
use crate::rpc_request_error::RpcRequestError;

const PULSE_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--strength", "strength", number),
    RpcFlag::value("--low", "low", number),
    RpcFlag::value("--high", "high", number),
    RpcFlag::value("--seconds", "seconds", number),
];

/// The commands of the vibration tools. A pulse goes through the check of the game before a
/// connection, so a wrong pulse gives no call.
pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags = if command == "vibrate" {
        PULSE_FLAGS
    } else {
        &[]
    };
    let args = line.read(command, flags)?;
    if !args.values().is_empty() {
        return Err(RpcRequestError::InvalidArguments);
    }
    let params = args.params(json!({}));
    Ok(match command {
        "vibration" => ("input.vibration", params),
        "vibrate" => ("input.vibrate", checked_pulse(params)?),
        "stop-vibration" => ("input.stop_vibration", params),
        _ => return Err(RpcRequestError::InvalidArguments),
    })
}

fn number(text: &str) -> Result<Value, RpcRequestError> {
    Ok(json!(finite_number(text)?))
}

fn checked_pulse(params: Value) -> Result<Value, RpcRequestError> {
    serde_json::from_value::<VibrateParams>(params.clone())
        .ok()
        .and_then(|pulse| pulse.pulse().ok())
        .ok_or(RpcRequestError::InvalidArguments)?;
    Ok(params)
}

#[cfg(test)]
mod tests;
