use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_request_error::RpcRequestError;

const RENDER_TEXTURE: RpcFlag =
    RpcFlag::value("--render-texture", "render_texture", |name| Ok(json!(name)));

pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let args = line.read(command, &[RENDER_TEXTURE])?;
    let fields = match args.values()[..] {
        [] => json!({}),
        [file_name] => json!({ "file_name": file_name }),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok(("render.capture", args.params(fields)))
}
