use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_params::{comma_names, entity_id, finite_number, set_once};
use crate::rpc_request_error::RpcRequestError;

/// The commands of the physics queries. The game checks the count of the numbers in a vector and
/// the shape, because the rules depend on the dimension.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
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
        Word::Flag("--shape") => ("shape", shape(value)?),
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

fn shape(text: &str) -> Result<Value, RpcRequestError> {
    let shape: Value = phi_json::parse(text.as_bytes()).map_err(RpcRequestError::ArgumentJson)?;
    if !shape.is_object() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(shape)
}

#[cfg(test)]
mod tests;
