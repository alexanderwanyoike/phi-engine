use phi_engine::scene::EffectPath;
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
        ("particles-set", [Word::Value(id), options @ ..]) => {
            let mut params = json!({ "id": entity_id(id)? });
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    Word::Flag("--effect") => ("effect", effect(options.value())?),
                    Word::Flag("--play") => ("playing", json!(true)),
                    Word::Flag("--stop") => ("playing", json!(false)),
                    Word::Flag("--tint") => ("tint", tint(options.value())?),
                    Word::Flag("--seed") => {
                        let seed: u32 = options
                            .value()
                            .ok_or(InvalidArguments)?
                            .parse()
                            .map_err(|_| InvalidArguments)?;
                        ("seed", json!(seed))
                    }
                    Word::Flag("--despawn-when-done") => ("despawn_when_done", json!(true)),
                    Word::Flag("--reset") => ("reset", json!(true)),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("particles.set", params))
        }
        ("particles-clear", [Word::Value(id)]) => {
            Ok(("particles.clear", json!({ "id": entity_id(id)? })))
        }
        ("particles-emitter", [Word::Value(id), Word::Value(emitter), options @ ..])
            if !emitter.is_empty() =>
        {
            let mut params = json!({ "id": entity_id(id)?, "emitter": emitter });
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    Word::Flag("--set") => {
                        let set: Value =
                            phi_json::parse(options.value().ok_or(InvalidArguments)?.as_bytes())
                                .map_err(RpcRequestError::ArgumentJson)?;
                        if !set.is_object() {
                            return Err(InvalidArguments);
                        }
                        ("set", set)
                    }
                    Word::Flag("--reset") => ("reset", json!(true)),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("particles.set_emitter", params))
        }
        ("particles-burst", [Word::Value(id), Word::Value(emitter), Word::Value(count)])
            if !emitter.is_empty() =>
        {
            let count: u32 = count.parse().map_err(|_| InvalidArguments)?;
            if count == 0 {
                return Err(InvalidArguments);
            }
            Ok((
                "particles.burst",
                json!({ "id": entity_id(id)?, "emitter": emitter, "count": count }),
            ))
        }
        ("particles-state", [Word::Value(id)]) => {
            Ok(("particles.state", json!({ "id": entity_id(id)? })))
        }
        ("effects", []) => Ok(("particles.effects", json!({}))),
        _ => Err(InvalidArguments),
    }
}

fn effect(path: Option<&str>) -> Result<Value, RpcRequestError> {
    let path = path.ok_or(RpcRequestError::InvalidArguments)?;
    EffectPath::new(path).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(path))
}

/// `1,0.5,0.5,1` gives `[1, 0.5, 0.5, 1]`.
fn tint(value: Option<&str>) -> Result<Value, RpcRequestError> {
    let channels: Vec<f32> = value
        .ok_or(RpcRequestError::InvalidArguments)?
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
