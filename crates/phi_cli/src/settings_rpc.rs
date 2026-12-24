use serde_json::{json, Value};

use crate::flags::Word;
use crate::rpc_request_error::RpcRequestError;

/// The commands of the settings tools. The game checks the limits of the text scale.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    Ok(match (command, args) {
        ("settings-state", []) => ("settings.state", json!({})),
        (
            "settings-set",
            [Word::Flag("--text-scale"), Word::Value(scale) | Word::Attached(scale)],
        ) => ("settings.set", json!({ "text_scale": number(scale)? })),
        ("settings-save", []) => ("settings.save", json!({})),
        ("settings-reset", []) => ("settings.reset", json!({})),
        _ => return Err(RpcRequestError::InvalidArguments),
    })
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
