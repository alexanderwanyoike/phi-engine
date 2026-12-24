use phi_engine::input::VibrationStrength;
use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_params::set_once;
use crate::rpc_request_error::RpcRequestError;

/// The commands of the settings tools. The command checks the vibration strength, and the game
/// checks the limits of the text scale.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    Ok(match (command, args) {
        ("settings-state", []) => ("settings.state", json!({})),
        ("settings-set", [_, ..]) => ("settings.set", set_params(args)?),
        ("settings-save", []) => ("settings.save", json!({})),
        ("settings-reset", []) => ("settings.reset", json!({})),
        _ => return Err(RpcRequestError::InvalidArguments),
    })
}

fn set_params(args: &[Word]) -> Result<Value, RpcRequestError> {
    let mut params = json!({});
    let mut options = Words::new(args);
    while let Some(option) = options.next() {
        let value = options.value().ok_or(RpcRequestError::InvalidArguments)?;
        let (field, value) = match option {
            Word::Flag("--text-scale") => ("text_scale", number(value)?),
            Word::Flag("--vibration") => ("vibration", strength(value)?),
            _ => return Err(RpcRequestError::InvalidArguments),
        };
        set_once(&mut params, field, json!(value))?;
    }
    Ok(params)
}

fn strength(text: &str) -> Result<f64, RpcRequestError> {
    let strength = number(text)?;
    VibrationStrength::new(strength as f32).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(strength)
}

/// JSON has no NaN and no infinity.
fn number(text: &str) -> Result<f64, RpcRequestError> {
    text.parse()
        .ok()
        .filter(|number: &f64| number.is_finite())
        .ok_or(RpcRequestError::InvalidArguments)
}

#[cfg(test)]
mod tests;
