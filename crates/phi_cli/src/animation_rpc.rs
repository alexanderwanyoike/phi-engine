use phi_engine::scene::ModelPath;
use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_params::{entity_id, set_once};
use crate::rpc_request_error::RpcRequestError;

pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    match (command, args) {
        ("clip-state", [Word::Value(id)]) => {
            Ok(("animation.state", json!({ "id": entity_id(id)? })))
        }
        ("play-clip", [Word::Value(id), Word::Value(clip), options @ ..]) if !clip.is_empty() => {
            let mut params = json!({ "id": entity_id(id)?, "clip": clip });
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    Word::Flag("--loop") => ("loop", json!(true)),
                    Word::Flag("--from") => ("from", model_file(options.value())?),
                    Word::Flag("--time") => ("time", number(options.value())?),
                    Word::Flag("--speed") => ("speed", number(options.value())?),
                    Word::Flag("--crossfade") => ("crossfade", number(options.value())?),
                    Word::Flag("--layer") => {
                        ("layer", json!(options.value().ok_or(InvalidArguments)?))
                    }
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("animation.play", params))
        }
        ("set-layer", [Word::Value(id), Word::Value(layer), options @ ..]) => {
            let mut params = layer_params(id, layer)?;
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    Word::Flag("--bones") => ("bones", bones(options.value())?),
                    Word::Flag("--weight") => ("weight", number(options.value())?),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("animation.set_layer", params))
        }
        ("stop-layer", [Word::Value(id), Word::Value(layer), options @ ..]) => {
            let mut params = layer_params(id, layer)?;
            match options {
                [] => {}
                [Word::Flag("--crossfade"), Word::Value(seconds) | Word::Attached(seconds)] => {
                    params["crossfade"] = number(Some(seconds))?;
                }
                _ => return Err(InvalidArguments),
            }
            Ok(("animation.stop", params))
        }
        ("markers", [Word::Value(id)]) => {
            Ok(("animation.markers", json!({ "id": entity_id(id)? })))
        }
        (
            "set-markers",
            [Word::Value(id), Word::Value(clip), Word::Value(markers), options @ ..],
        ) if !clip.is_empty() => {
            let markers: Value =
                phi_json::parse(markers.as_bytes()).map_err(RpcRequestError::ArgumentJson)?;
            if !markers.is_object() {
                return Err(InvalidArguments);
            }
            let mut params = json!({ "id": entity_id(id)?, "clip": clip, "markers": markers });
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    Word::Flag("--from") => ("from", model_file(options.value())?),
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
