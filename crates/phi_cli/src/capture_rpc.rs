use serde_json::{json, Value};

use crate::rpc_request_error::RpcRequestError;

pub(crate) fn request(args: &[&str]) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let mut params = json!({});
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        let (field, value) = if arg == "--render-texture" {
            let name = args
                .next()
                .filter(|name| !name.is_empty() && !name.starts_with("--"))
                .ok_or(InvalidArguments)?;
            ("render_texture", name)
        } else if let Some(name) = arg.strip_prefix("--render-texture=") {
            if name.is_empty() {
                return Err(InvalidArguments);
            }
            ("render_texture", name)
        } else if !arg.starts_with("--") {
            ("file_name", arg)
        } else {
            return Err(InvalidArguments);
        };
        if params.get(field).is_some() {
            return Err(InvalidArguments);
        }
        params[field] = json!(value);
    }
    Ok(("render.capture", params))
}
