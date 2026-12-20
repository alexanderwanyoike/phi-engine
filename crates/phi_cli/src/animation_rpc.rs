use phi_engine::scene::ModelPath;
use serde_json::{json, Value};

use crate::rpc_params::{entity_id, set_once};
use crate::rpc_request_error::RpcRequestError;

pub(crate) fn request(
    command: &str,
    args: &[&str],
) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    match (command, args) {
        ("clip-state", [id]) => Ok(("animation.state", json!({ "id": entity_id(id)? }))),
        ("play-clip", [id, clip, options @ ..]) if !clip.is_empty() => {
            let mut params = json!({ "id": entity_id(id)?, "clip": clip });
            let mut options = options.iter().copied();
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    "--loop" => ("loop", json!(true)),
                    "--from" => ("from", model_file(options.next())?),
                    "--time" => ("time", number(options.next())?),
                    "--speed" => ("speed", number(options.next())?),
                    "--crossfade" => ("crossfade", number(options.next())?),
                    "--layer" => ("layer", json!(options.next().ok_or(InvalidArguments)?)),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("animation.play", params))
        }
        ("set-layer", [id, layer, options @ ..]) => {
            let mut params = layer_params(id, layer)?;
            let mut options = options.iter().copied();
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    "--bones" => ("bones", bones(options.next())?),
                    "--weight" => ("weight", number(options.next())?),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("animation.set_layer", params))
        }
        ("stop-layer", [id, layer, options @ ..]) => {
            let mut params = layer_params(id, layer)?;
            match options {
                [] => {}
                ["--crossfade", seconds] => params["crossfade"] = number(Some(seconds))?,
                _ => return Err(InvalidArguments),
            }
            Ok(("animation.stop", params))
        }
        ("markers", [id]) => Ok(("animation.markers", json!({ "id": entity_id(id)? }))),
        ("set-markers", [id, clip, markers, options @ ..]) if !clip.is_empty() => {
            let markers: Value = serde_json::from_str(markers).map_err(|_| InvalidArguments)?;
            if !markers.is_object() {
                return Err(InvalidArguments);
            }
            let mut params = json!({ "id": entity_id(id)?, "clip": clip, "markers": markers });
            let mut options = options.iter().copied();
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    "--from" => ("from", model_file(options.next())?),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("animation.set_markers", params))
        }
        _ => Err(InvalidArguments),
    }
}

/// A model file with no label, for the clips of another file.
fn model_file(path: Option<&str>) -> Result<Value, RpcRequestError> {
    let path = path.ok_or(RpcRequestError::InvalidArguments)?;
    let model = ModelPath::new(path).map_err(|_| RpcRequestError::InvalidArguments)?;
    if model.asset_path().label().is_some() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(path))
}

fn layer_params(id: &str, layer: &str) -> Result<Value, RpcRequestError> {
    Ok(json!({ "id": entity_id(id)?, "layer": layer }))
}

/// `Spine01,Neck` gives two bone names. An empty name is a typing error.
fn bones(value: Option<&str>) -> Result<Value, RpcRequestError> {
    let names: Vec<&str> = value
        .ok_or(RpcRequestError::InvalidArguments)?
        .split(',')
        .collect();
    if names.iter().any(|name| name.is_empty()) {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(names))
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
