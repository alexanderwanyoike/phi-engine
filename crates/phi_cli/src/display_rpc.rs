use phi_engine::render::WindowMode;
use serde_json::{json, Value};

use crate::flags::Word;
use crate::rpc_request_error::RpcRequestError;

pub(crate) const KEEP: &str = "--keep";

/// The commands that can give a black screen, so that the game waits for a confirm, and the
/// commands that read the display or end the wait.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    match (command, args) {
        ("display", []) => return Ok(("render.display", json!({}))),
        ("confirm-display", []) => return Ok(("render.confirm_display", json!({}))),
        ("revert-display", []) => return Ok(("render.revert_display", json!({}))),
        _ => {}
    }
    let (value, is_kept) = match args {
        [Word::Value(value)] => (*value, false),
        [Word::Value(value), Word::Flag(KEEP)] | [Word::Flag(KEEP), Word::Value(value)] => {
            (*value, true)
        }
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    let params = match command {
        "window-mode" => serde_json::from_value::<WindowMode>(json!(value))
            .ok()
            .map(|window_mode| json!({ "window_mode": window_mode })),
        "display-mode" => mode(value).map(|mode| json!({ "mode": mode })),
        "window-size" => size(value).map(|size| json!({ "size": size })),
        "monitor" => Some(json!({ "monitor": value })),
        _ => None,
    };
    let mut params = params.ok_or(RpcRequestError::InvalidArguments)?;
    if is_kept {
        params["keep"] = json!(true);
    }
    Ok(("render.set_display", params))
}

/// `1920x1080@144`
fn mode(text: &str) -> Option<Value> {
    let (pixels, refresh_rate) = text.split_once('@')?;
    let mut mode = size(pixels)?;
    mode["refresh_rate"] = json!(refresh_rate.parse::<u32>().ok()?);
    Some(mode)
}

/// `1280x720`
fn size(text: &str) -> Option<Value> {
    let (width, height) = text.split_once('x')?;
    let width: u32 = width.parse().ok()?;
    let height: u32 = height.parse().ok()?;
    Some(json!({ "width": width, "height": height }))
}
