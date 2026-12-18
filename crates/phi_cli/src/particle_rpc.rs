use phi_engine::scene::EffectPath;
use serde_json::{json, Value};

use crate::rpc_request_error::RpcRequestError;

pub(crate) fn request(
    command: &str,
    args: &[&str],
) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    match (command, args) {
        ("particles-set", [id, options @ ..]) => {
            let mut params = json!({ "id": entity_id(id)? });
            let mut options = options.iter().copied();
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    "--effect" => ("effect", effect(options.next())?),
                    "--play" => ("playing", json!(true)),
                    "--stop" => ("playing", json!(false)),
                    "--tint" => ("tint", tint(options.next())?),
                    "--seed" => {
                        let seed: u32 = options
                            .next()
                            .ok_or(InvalidArguments)?
                            .parse()
                            .map_err(|_| InvalidArguments)?;
                        ("seed", json!(seed))
                    }
                    "--despawn-when-done" => ("despawn_when_done", json!(true)),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("particles.set", params))
        }
        ("particles-clear", [id]) => Ok(("particles.clear", json!({ "id": entity_id(id)? }))),
        ("particles-emitter", [id, emitter, options @ ..]) => {
            let mut params = json!({ "id": entity_id(id)?, "emitter": emitter });
            let mut options = options.iter().copied();
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    "--set" => {
                        let set: Value =
                            serde_json::from_str(options.next().ok_or(InvalidArguments)?)
                                .map_err(|_| InvalidArguments)?;
                        if !set.is_object() {
                            return Err(InvalidArguments);
                        }
                        ("set", set)
                    }
                    "--reset" => ("reset", json!(true)),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("particles.set_emitter", params))
        }
        ("particles-burst", [id, emitter, count]) => {
            let count: u32 = count.parse().map_err(|_| InvalidArguments)?;
            if count == 0 {
                return Err(InvalidArguments);
            }
            Ok((
                "particles.burst",
                json!({ "id": entity_id(id)?, "emitter": emitter, "count": count }),
            ))
        }
        ("particles-state", [id]) => Ok(("particles.state", json!({ "id": entity_id(id)? }))),
        ("effects", []) => Ok(("particles.effects", json!({}))),
        _ => Err(InvalidArguments),
    }
}

fn entity_id(id: &str) -> Result<u64, RpcRequestError> {
    id.parse().map_err(|_| RpcRequestError::InvalidArguments)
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

fn set_once(params: &mut Value, field: &str, value: Value) -> Result<(), RpcRequestError> {
    if params.get(field).is_some() {
        return Err(RpcRequestError::InvalidArguments);
    }
    params[field] = value;
    Ok(())
}

#[cfg(test)]
mod tests;
