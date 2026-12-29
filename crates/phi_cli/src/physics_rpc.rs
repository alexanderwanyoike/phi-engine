use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::rpc_params::{comma_names, entity_id, finite_number, json_object, on_off};
use crate::rpc_request_error::RpcRequestError;

const IMPULSE: RpcFlag = RpcFlag::value("--impulse", "impulse", |text| vector("--impulse", text));
const AT: RpcFlag = RpcFlag::value("--at", "at", |text| vector("--at", text));

const SETTINGS_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--gravity", "gravity", finite_numbers),
    RpcFlag::value("--gravity-2d", "gravity_2d", finite_numbers),
    RpcFlag::value("--interpolation", "interpolation", switch),
    RpcFlag::value("--debug-view", "debug_view", switch),
];

const SHAPE: RpcFlag = RpcFlag::value("--shape", "shape", json_object);
const FROM: RpcFlag = RpcFlag::value("--from", "from", finite_numbers);
const DIRECTION: RpcFlag = RpcFlag::value("--direction", "direction", finite_numbers);
const POSITION: RpcFlag = RpcFlag::value("--position", "position", finite_numbers);
const MAX_DISTANCE: RpcFlag = RpcFlag::value("--max-distance", "max_distance", |text| {
    Ok(json!(finite_number(text)?))
});

/// The flags of each query.
const FILTER_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--mask", "mask", comma_names),
    RpcFlag::value("--exclude", "exclude", |text| numbers(text, entity_id)),
    RpcFlag::switch("--include-sensors", "include_sensors", true),
];

/// The physics commands. The game checks the count of the numbers in a vector and the shape,
/// because the rules depend on the dimension.
pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let (required, optional): (&[RpcFlag], &[RpcFlag]) = match command {
        "apply-impulse" => (&[IMPULSE], &[AT]),
        "set-physics" => (&[], SETTINGS_FLAGS),
        "ray-cast" => (&[FROM, DIRECTION, MAX_DISTANCE], FILTER_FLAGS),
        "shape-cast" => (&[SHAPE, FROM, DIRECTION, MAX_DISTANCE], FILTER_FLAGS),
        "overlap" => (&[SHAPE, POSITION], FILTER_FLAGS),
        _ => (&[], &[]),
    };
    let args = line.read(command, &[required, optional].concat())?;
    if !required.iter().all(|&flag| args.field(flag).is_some()) {
        return Err(RpcRequestError::InvalidArguments);
    }
    let (method, fields) = match (command, args.values().as_slice()) {
        ("apply-impulse", [id]) => ("physics.apply_impulse", json!({ "id": entity_id(id)? })),
        ("set-body", [id, body]) => (
            "physics.set_body",
            json!({ "id": entity_id(id)?, "body": component(body)? }),
        ),
        ("set-character-body", [id, character]) => (
            "physics.set_character_body",
            json!({ "id": entity_id(id)?, "character_body": component(character)? }),
        ),
        ("set-collider", [id, dimension @ ("2d" | "3d"), collider]) => (
            "physics.set_collider",
            json!({ "id": entity_id(id)?, "dimension": dimension, "collider": component(collider)? }),
        ),
        ("set-joint", [id, joint]) => (
            "physics.set_joint",
            json!({ "id": entity_id(id)?, "joint": component(joint)? }),
        ),
        ("physics", []) => ("physics.settings", json!({})),
        ("set-physics", []) if args.has_fields() => ("physics.set_settings", json!({})),
        ("ray-cast", [dimension @ ("2d" | "3d")]) => {
            ("physics.ray_cast", json!({ "dimension": dimension }))
        }
        ("shape-cast", [dimension @ ("2d" | "3d")]) => {
            ("physics.shape_cast", json!({ "dimension": dimension }))
        }
        ("overlap", [dimension @ ("2d" | "3d")]) => {
            ("physics.overlap", json!({ "dimension": dimension }))
        }
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(fields)))
}

fn vector(flag: &'static str, text: &str) -> Result<Value, RpcRequestError> {
    finite_numbers(text).map_err(|_| RpcRequestError::Vector {
        flag,
        value: text.to_owned(),
    })
}

fn switch(text: &str) -> Result<Value, RpcRequestError> {
    Ok(json!(on_off(text)?))
}

fn finite_numbers(text: &str) -> Result<Value, RpcRequestError> {
    numbers(text, finite_number)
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

/// The JSON object of a component, or `null` to remove the component.
fn component(text: &str) -> Result<Value, RpcRequestError> {
    if text == "null" {
        return Ok(Value::Null);
    }
    json_object(text)
}

#[cfg(test)]
mod tests;
