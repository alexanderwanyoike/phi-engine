use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_request_error::RpcRequestError;

pub(crate) fn request(args: &[Word]) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let mut params = json!({});
    let mut args = Words::new(args);
    while let Some(word) = args.next() {
        let (field, value) = match word {
            Word::Flag("--render-texture") => {
                let name = args
                    .value()
                    .filter(|name| !name.is_empty())
                    .ok_or(InvalidArguments)?;
                ("render_texture", name)
            }
            Word::Value(name) => ("file_name", name),
            Word::Flag(_) | Word::Attached(_) => return Err(InvalidArguments),
        };
        if params.get(field).is_some() {
            return Err(InvalidArguments);
        }
        params[field] = json!(value);
    }
    Ok(("render.capture", params))
}
