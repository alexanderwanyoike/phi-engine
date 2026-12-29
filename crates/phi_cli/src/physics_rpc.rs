use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_params::{comma_names, entity_id, finite_number, on_off, set_once};
use crate::rpc_request_error::RpcRequestError;

/// The physics commands. The game checks the count of the numbers in a vector and the shape,
/// because the rules depend on the dimension.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    Ok(match (command, args) {
        ("apply-impulse", [Word::Value(id), options @ ..]) => {
            ("physics.apply_impulse", impulse(id, options)?)
        }
        ("set-body", [Word::Value(id), Word::Value(body)]) => (
            "physics.set_body",
            json!({ "id": entity_id(id)?, "body": component(body)? }),
        ),
        ("set-character-body", [Word::Value(id), Word::Value(character)]) => (
            "physics.set_character_body",
            json!({ "id": entity_id(id)?, "character_body": component(character)? }),
        ),
        (
            "set-collider",
            [Word::Value(id), Word::Value(dimension @ ("2d" | "3d")), Word::Value(collider)],
        ) => (
            "physics.set_collider",
            json!({ "id": entity_id(id)?, "dimension": dimension, "collider": component(collider)? }),
        ),
        ("set-joint", [Word::Value(id), Word::Value(joint)]) => (
            "physics.set_joint",
            json!({ "id": entity_id(id)?, "joint": component(joint)? }),
        ),
        ("physics", []) => ("physics.settings", json!({})),
        ("set-physics", [_, ..]) => ("physics.set_settings", settings(args)?),
        _ => return query(command, args),
    })
}

fn impulse(id: &str, options: &[Word]) -> Result<Value, RpcRequestError> {
    let mut params = json!({ "id": entity_id(id)? });
    let mut options = Words::new(options);
    while let Some(option) = options.next() {
        let value = options.value().ok_or(RpcRequestError::InvalidArguments)?;
        let (field, value) = match option {
            Word::Flag("--impulse") => ("impulse", vector("--impulse", value)?),
            Word::Flag("--at") => ("at", vector("--at", value)?),
            _ => return Err(RpcRequestError::InvalidArguments),
        };
        set_once(&mut params, field, value)?;
    }
    if params.get("impulse").is_none() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(params)
}

fn vector(flag: &'static str, text: &str) -> Result<Value, RpcRequestError> {
    numbers(text, finite_number).map_err(|_| RpcRequestError::Vector {
        flag,
        value: text.to_owned(),
    })
}

fn settings(args: &[Word]) -> Result<Value, RpcRequestError> {
    let mut params = json!({});
    let mut options = Words::new(args);
    while let Some(option) = options.next() {
        let value = options.value().ok_or(RpcRequestError::InvalidArguments)?;
        let (field, value) = match option {
            Word::Flag("--gravity") => ("gravity", numbers(value, finite_number)?),
            Word::Flag("--gravity-2d") => ("gravity_2d", numbers(value, finite_number)?),
            Word::Flag("--interpolation") => ("interpolation", json!(on_off(value)?)),
            Word::Flag("--debug-view") => ("debug_view", json!(on_off(value)?)),
            _ => return Err(RpcRequestError::InvalidArguments),
        };
        set_once(&mut params, field, value)?;
    }
    Ok(params)
}

fn query(command: &str, args: &[Word]) -> Result<(&'static str, Value), RpcRequestError> {
    let (method, required): (_, &[&str]) = match command {
        "ray-cast" => ("physics.ray_cast", &["from", "direction", "max_distance"]),
        "shape-cast" => (
            "physics.shape_cast",
            &["shape", "from", "direction", "max_distance"],
        ),
        "overlap" => ("physics.overlap", &["shape", "position"]),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    let [Word::Value(dimension @ ("2d" | "3d")), options @ ..] = args else {
        return Err(RpcRequestError::InvalidArguments);
    };
    let mut params = json!({ "dimension": dimension });
    let mut options = Words::new(options);
    while let Some(option) = options.next() {
        let (field, value) = query_option(option, &mut options)?;
        set_once(&mut params, field, value)?;
    }
    if required.iter().any(|&field| params.get(field).is_none()) {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok((method, params))
}

fn query_option(
    option: Word,
    options: &mut Words,
) -> Result<(&'static str, Value), RpcRequestError> {
    if option == Word::Flag("--include-sensors") {
        return Ok(("include_sensors", json!(true)));
    }
    let value = options.value().ok_or(RpcRequestError::InvalidArguments)?;
    Ok(match option {
        Word::Flag("--shape") => ("shape", json_object(value)?),
        Word::Flag("--from") => ("from", numbers(value, finite_number)?),
        Word::Flag("--direction") => ("direction", numbers(value, finite_number)?),
        Word::Flag("--position") => ("position", numbers(value, finite_number)?),
        Word::Flag("--max-distance") => ("max_distance", json!(finite_number(value)?)),
        Word::Flag("--mask") => ("mask", comma_names(value)?),
        Word::Flag("--exclude") => ("exclude", numbers(value, entity_id)?),
        _ => return Err(RpcRequestError::InvalidArguments),
    })
}

/// `0,1` gives the numbers of a vector or the ids of two entities.
fn numbers<T: Into<Value>>(
    text: &str,
    parse: impl Fn(&str) -> Result<T, RpcRequestError>,
) -> Result<Value, RpcRequestError> {
    text.split(',')
        .map(|number| parse(number).map(Into::into))
        .collect()
}

fn json_object(text: &str) -> Result<Value, RpcRequestError> {
    let object: Value = phi_json::parse(text.as_bytes()).map_err(RpcRequestError::ArgumentJson)?;
    if !object.is_object() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(object)
}

/// The JSON object of a component, or `null` to remove the component.
fn component(text: &str) -> Result<Value, RpcRequestError> {
    if text == "null" {
        return Ok(Value::Null);
    }
    json_object(text)
}

#[cfg(test)]
mod tests;
