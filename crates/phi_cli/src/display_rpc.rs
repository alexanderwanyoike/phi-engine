use phi_engine::render::WindowMode;
use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_request_error::RpcRequestError;

const KEEP: RpcFlag = RpcFlag::switch("--keep", "keep", true);

/// The commands that can give a black screen, so that the game waits for a confirm, and the
/// commands that read the display or end the wait.
pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags: &[RpcFlag] = match command {
        "window-mode" | "display-mode" | "window-size" | "monitor" => &[KEEP],
        _ => &[],
    };
    let args = line.read(command, flags)?;
    let fields = match (command, args.values().as_slice()) {
        ("display", []) => return Ok(("render.display", json!({}))),
        ("confirm-display", []) => return Ok(("render.confirm_display", json!({}))),
        ("revert-display", []) => return Ok(("render.revert_display", json!({}))),
        ("window-mode", [value]) => serde_json::from_value::<WindowMode>(json!(value))
            .ok()
            .map(|window_mode| json!({ "window_mode": window_mode })),
        ("display-mode", [value]) => mode(value).map(|mode| json!({ "mode": mode })),
        ("window-size", [value]) => size(value).map(|size| json!({ "size": size })),
        ("monitor", [value]) => Some(json!({ "monitor": value })),
        _ => None,
    };
    let fields = fields.ok_or(RpcRequestError::InvalidArguments)?;
    Ok(("render.set_display", args.params(fields)))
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
