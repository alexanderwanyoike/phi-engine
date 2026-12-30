use phi_engine::scene::ModelPath;
use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_params::{comma_names, entity_id, json_object};
use crate::rpc_request_error::RpcRequestError;

const FROM: RpcFlag = RpcFlag::value("--from", "from", model_file);
const CROSSFADE: RpcFlag = RpcFlag::value("--crossfade", "crossfade", number);

const PLAY_FLAGS: &[RpcFlag] = &[
    FROM,
    RpcFlag::value("--time", "time", number),
    RpcFlag::value("--speed", "speed", number),
    CROSSFADE,
    RpcFlag::value("--layer", "layer", |layer| Ok(json!(layer))),
    RpcFlag::switch("--loop", "loop", true),
];

const LAYER_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--bones", "bones", comma_names),
    RpcFlag::value("--weight", "weight", number),
];

pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags = match command {
        "play-clip" => PLAY_FLAGS,
        "set-layer" => LAYER_FLAGS,
        "stop-layer" => &[CROSSFADE],
        "set-markers" => &[FROM],
        _ => &[],
    };
    let args = line.read(command, flags)?;
    let (method, fields) = match (command, args.values().as_slice()) {
        ("clip-state", [id]) => ("animation.state", json!({ "id": entity_id(id)? })),
        ("play-clip", [id, clip]) if !clip.is_empty() => (
            "animation.play",
            json!({ "id": entity_id(id)?, "clip": clip }),
        ),
        ("set-layer", [id, layer]) => (
            "animation.set_layer",
            json!({ "id": entity_id(id)?, "layer": layer }),
        ),
        ("stop-layer", [id, layer]) => (
            "animation.stop",
            json!({ "id": entity_id(id)?, "layer": layer }),
        ),
        ("markers", [id]) => ("animation.markers", json!({ "id": entity_id(id)? })),
        ("set-markers", [id, clip, markers]) if !clip.is_empty() => (
            "animation.set_markers",
            json!({ "id": entity_id(id)?, "clip": clip, "markers": json_object(markers)? }),
        ),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(fields)))
}

/// A model file with no label, for the clips of another file.
fn model_file(path: &str) -> Result<Value, RpcRequestError> {
    let model = ModelPath::new(path).map_err(|_| RpcRequestError::InvalidArguments)?;
    if model.asset_path().label().is_some() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(path))
}

/// The number of a time, a speed or a weight.
fn number(text: &str) -> Result<Value, RpcRequestError> {
    let value: f32 = text
        .parse()
        .map_err(|_| RpcRequestError::InvalidArguments)?;
    if !value.is_finite() || value < 0.0 {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(value))
}

#[cfg(test)]
mod tests;
