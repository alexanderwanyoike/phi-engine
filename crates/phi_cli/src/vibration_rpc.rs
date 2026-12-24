use phi_rpc::VibrateParams;
use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_params::{finite_number, set_once};
use crate::rpc_request_error::RpcRequestError;

/// The commands of the vibration tools. A pulse goes through the check of the game before a
/// connection, so a wrong pulse gives no call.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    Ok(match (command, args) {
        ("vibration", []) => ("input.vibration", json!({})),
        ("vibrate", [_, ..]) => ("input.vibrate", vibrate_params(args)?),
        ("stop-vibration", []) => ("input.stop_vibration", json!({})),
        _ => return Err(RpcRequestError::InvalidArguments),
    })
}

fn vibrate_params(args: &[Word]) -> Result<Value, RpcRequestError> {
    let mut params = json!({});
    let mut options = Words::new(args);
    while let Some(option) = options.next() {
        let value = options.value().ok_or(RpcRequestError::InvalidArguments)?;
        let field = match option {
            Word::Flag("--strength") => "strength",
            Word::Flag("--low") => "low",
            Word::Flag("--high") => "high",
            Word::Flag("--seconds") => "seconds",
            _ => return Err(RpcRequestError::InvalidArguments),
        };
        set_once(&mut params, field, json!(finite_number(value)?))?;
    }
    serde_json::from_value::<VibrateParams>(params.clone())
        .ok()
        .and_then(|pulse| pulse.pulse().ok())
        .ok_or(RpcRequestError::InvalidArguments)?;
    Ok(params)
}

#[cfg(test)]
mod tests;
