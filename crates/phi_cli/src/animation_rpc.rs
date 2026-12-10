use phi_engine::scene::ModelPath;
use serde_json::{json, Value};

use crate::rpc_request_error::RpcRequestError;

pub(crate) fn request(
    command: &str,
    args: &[&str],
) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    match (command, args) {
        ("clip-state", [id]) => {
            let id: u64 = id.parse().map_err(|_| InvalidArguments)?;
            Ok(("animation.state", json!({ "id": id })))
        }
        ("play-clip", [id, clip, options @ ..]) if !clip.is_empty() => {
            let id: u64 = id.parse().map_err(|_| InvalidArguments)?;
            let mut params = json!({ "id": id, "clip": clip });
            let mut options = options.iter().copied();
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    "--loop" => ("loop", json!(true)),
                    "--from" => {
                        let path = options.next().ok_or(InvalidArguments)?;
                        let model = ModelPath::new(path).map_err(|_| InvalidArguments)?;
                        if model.asset_path().label().is_some() {
                            return Err(InvalidArguments);
                        }
                        ("from", json!(path))
                    }
                    "--time" => ("time", number(options.next())?),
                    "--speed" => ("speed", number(options.next())?),
                    "--crossfade" => ("crossfade", number(options.next())?),
                    _ => return Err(InvalidArguments),
                };
                if params.get(field).is_some() {
                    return Err(InvalidArguments);
                }
                params[field] = value;
            }
            Ok(("animation.play", params))
        }
        _ => Err(InvalidArguments),
    }
}

fn number(value: Option<&str>) -> Result<Value, RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let value: f32 = value
        .ok_or(InvalidArguments)?
        .parse()
        .map_err(|_| InvalidArguments)?;
    if !value.is_finite() || value < 0.0 {
        return Err(InvalidArguments);
    }
    Ok(json!(value))
}

#[cfg(test)]
mod tests;
