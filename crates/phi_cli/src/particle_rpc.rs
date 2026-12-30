use std::num::NonZeroU32;

use phi_engine::scene::EffectPath;
use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_params::{entity_id, json_object};
use crate::rpc_request_error::RpcRequestError;

const RESET: RpcFlag = RpcFlag::switch("--reset", "reset", true);

const SET_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--effect", "effect", effect),
    RpcFlag::value("--tint", "tint", tint),
    RpcFlag::value("--seed", "seed", seed),
    RpcFlag::switch("--play", "playing", true),
    RpcFlag::switch("--stop", "playing", false),
    RpcFlag::switch("--despawn-when-done", "despawn_when_done", true),
    RESET,
];

pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags = match command {
        "particles-set" => SET_FLAGS,
        "particles-emitter" => &[RpcFlag::value("--set", "set", json_object), RESET],
        _ => &[],
    };
    let args = line.read(command, flags)?;
    let (method, fields) = match (command, args.values().as_slice()) {
        ("particles-set", [id]) => ("particles.set", json!({ "id": entity_id(id)? })),
        ("particles-clear", [id]) => ("particles.clear", json!({ "id": entity_id(id)? })),
        ("particles-emitter", [id, emitter]) if !emitter.is_empty() => (
            "particles.set_emitter",
            json!({ "id": entity_id(id)?, "emitter": emitter }),
        ),
        ("particles-burst", [id, emitter, count]) if !emitter.is_empty() => (
            "particles.burst",
            json!({ "id": entity_id(id)?, "emitter": emitter, "count": burst_count(count)? }),
        ),
        ("particles-state", [id]) => ("particles.state", json!({ "id": entity_id(id)? })),
        ("effects", []) => ("particles.effects", json!({})),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(fields)))
}

fn effect(path: &str) -> Result<Value, RpcRequestError> {
    EffectPath::new(path).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(path))
}

fn seed(text: &str) -> Result<Value, RpcRequestError> {
    let seed: u32 = text
        .parse()
        .map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(seed))
}

fn burst_count(text: &str) -> Result<NonZeroU32, RpcRequestError> {
    text.parse().map_err(|_| RpcRequestError::InvalidArguments)
}

/// `1,0.5,0.5,1` gives `[1, 0.5, 0.5, 1]`.
fn tint(text: &str) -> Result<Value, RpcRequestError> {
    let channels: Vec<f32> = text
        .split(',')
        .map(|channel| channel.parse::<f32>())
        .collect::<Result<_, _>>()
        .map_err(|_| RpcRequestError::InvalidArguments)?;
    if channels.len() != 4 || !channels.iter().all(|channel| channel.is_finite()) {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(channels))
}

#[cfg(test)]
mod tests;
